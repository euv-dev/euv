use super::*;

/// Optional snapshot accessor for `AiObservationFrame`.
impl AiObservationFrame {
    /// Returns a reference to the coalesced `AiRuntimeSnapshot` when included.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Observation frame reference.
    ///
    /// # Returns
    ///
    /// - `Option<&AiRuntimeSnapshot>` - Coalesced snapshot reference.
    #[must_use]
    pub fn snapshot_value(&self) -> Option<&AiRuntimeSnapshot> {
        let Self { snapshot, .. } = self;
        snapshot.as_ref()
    }
}

/// Session capability and expiration helpers for `DevBridgeSession`.
impl DevBridgeSession {
    /// Returns `true` when this session permits mutating UI actions at `now_ms`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Session reference.
    /// - `u64` - Current epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff active, unexpired, and holding `DevBridgeCapability::ReadAndAct`.
    #[must_use]
    pub fn permits_action(&self, now_ms: u64) -> bool {
        !self.get_revoked()
            && self.get_capability() == DevBridgeCapability::ReadAndAct
            && !self.is_expired(now_ms)
    }

    /// Returns `true` when this session has passed its `expires_at_ms` deadline.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Session reference.
    /// - `u64` - Current epoch timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `expires_at_ms > 0 && now_ms >= expires_at_ms`.
    #[must_use]
    pub fn is_expired(&self, now_ms: u64) -> bool {
        let exp: u64 = self.get_expires_at_ms();
        exp > 0 && now_ms >= exp
    }
}

/// Security state helpers evaluated off-thread by the HTTP worker.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`DevBridgeSecurityState`].
impl DevBridgeSecurityState {
    /// Creates default security state for `read_only_default`.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether mutating actions require an explicit `ReadAndAct` session token.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized security state.
    #[must_use]
    fn with_policy(read_only_default: bool) -> Self {
        Self {
            read_only_default,
            app_scope: DEFAULT_APP_SCOPE.to_string(),
            sessions: Vec::new(),
            clock_ms: None,
        }
    }

    /// Reads the current timestamp in milliseconds from the injectable test clock or system clock.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Security state reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Current epoch milliseconds.
    #[must_use]
    fn current_ms(&self) -> u64 {
        let Self { clock_ms, .. } = self;
        if let Some(clk) = clock_ms.as_ref() {
            return clk.load(Ordering::Acquire);
        }
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|delta_val: Duration| delta_val.as_millis() as u64)
            .unwrap_or(0)
    }

    /// Verifies whether a request requiring `requires_action` is authorized with optional `token`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Security state reference.
    /// - `bool` - True when the request mutates UI or runs scripts/E2E flows.
    /// - `Option<&str>` - Optional bearer/session token extracted from HTTP headers.
    ///
    /// # Returns
    ///
    /// - `Result<(), (&'static str, &'static str, &'static str)>` - `Ok(())` or `(http_status, err_code, err_message)`.
    fn authorize(
        &self,
        requires_action: bool,
        token: Option<&str>,
    ) -> Result<(), (&'static str, &'static str, &'static str)> {
        let Self {
            read_only_default,
            app_scope,
            sessions,
            ..
        } = self;
        let enforced: bool = *read_only_default || !sessions.is_empty();
        if !enforced {
            return Ok(());
        }
        let now_ms: u64 = self.current_ms();
        let Some(raw_tok) = token
            .map(str::trim)
            .filter(|source_val: &&str| !source_val.is_empty())
        else {
            if requires_action {
                return Err((
                    HTTP_STATUS_UNAUTHORIZED,
                    DEV_BRIDGE_ERR_UNAUTHORIZED,
                    ERR_SESSION_UNAUTHORIZED,
                ));
            }
            return Ok(());
        };
        let Some(session) = sessions.iter().find(|scale_val: &&DevBridgeSession| {
            scale_val.get_token() == raw_tok && scale_val.get_app_scope() == app_scope
        }) else {
            return Err((
                HTTP_STATUS_UNAUTHORIZED,
                DEV_BRIDGE_ERR_UNAUTHORIZED,
                ERR_SESSION_UNAUTHORIZED,
            ));
        };
        if session.get_revoked() || session.is_expired(now_ms) {
            return Err((
                HTTP_STATUS_UNAUTHORIZED,
                DEV_BRIDGE_ERR_SESSION_EXPIRED,
                ERR_SESSION_EXPIRED,
            ));
        }
        if requires_action && session.get_capability() != DevBridgeCapability::ReadAndAct {
            return Err((
                HTTP_STATUS_FORBIDDEN,
                DEV_BRIDGE_ERR_ACTION_FORBIDDEN,
                ERR_ACTION_FORBIDDEN,
            ));
        }
        Ok(())
    }
}

/// Coalesced latest-frame observation mailbox implementation.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`DevBridgeObservationSlot`].
impl DevBridgeObservationSlot {
    /// Publishes a new observation frame, coalescing unread intermediate frames and tracking dropped count.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable observation slot.
    /// - `AiObservationFrame` - Latest captured observation frame.
    ///
    /// # Returns
    ///
    /// - `u64` - Assigned monotonic observation sequence number.
    fn publish(&mut self, mut frame: AiObservationFrame) -> u64 {
        let Self {
            latest,
            published_seq,
            last_read_seq,
            dropped_total,
            compact_tracker,
        } = self;
        if *published_seq > *last_read_seq {
            *dropped_total = dropped_total.saturating_add(1);
        }
        let next_seq: u64 = published_seq.saturating_add(1);
        *published_seq = next_seq;
        frame.set_observation_seq(next_seq);
        if let Some(snap) = frame.snapshot_value() {
            compact_tracker.record_snapshot(snap, next_seq);
        }
        *latest = Some(frame);
        next_seq
    }

    /// Reads the latest coalesced observation frame, stamping exact dropped/gap markers since the last read.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable observation slot.
    ///
    /// # Returns
    ///
    /// - `Option<AiObservationFrame>` - Latest observation frame with gap metadata, if any has been published.
    fn consume_latest(&mut self) -> Option<AiObservationFrame> {
        let Self {
            latest,
            published_seq,
            last_read_seq,
            ..
        } = self;
        let mut frame: AiObservationFrame = latest.clone()?;
        let dropped_since: u64 = if *last_read_seq == 0 {
            published_seq.saturating_sub(1)
        } else {
            published_seq
                .saturating_sub(*last_read_seq)
                .saturating_sub(1)
        };
        frame.set_dropped_since_last_read(dropped_since);
        frame.set_gap_detected(dropped_since > 0);
        *last_read_seq = *published_seq;
        Some(frame)
    }

    /// Reads the latest coalesced observation as a compact single-line snapshot or `~/+/-` semantic diff.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable observation slot.
    /// - `Option<u64>` - Optional baseline `observation_seq` to diff against.
    /// - `usize` - Maximum emitted lines (`0` = unbounded).
    /// - `bool` - Whether to include structured `nodes` ref mappings.
    ///
    /// # Returns
    ///
    /// - `Option<AiCompactSnapshot>` - Compact observation payload with dropped/gap metadata when published.
    fn consume_compact(
        &mut self,
        diff_since_seq: Option<u64>,
        max_nodes: usize,
        include_refs: bool,
    ) -> Option<AiCompactSnapshot> {
        let frame: AiObservationFrame = self.consume_latest()?;
        let snap: &AiRuntimeSnapshot = frame.snapshot_value()?;
        let seq: u64 = frame.get_observation_seq();
        let Self {
            compact_tracker, ..
        } = self;
        let mut compact: AiCompactSnapshot =
            compact_tracker.render_recorded(snap, seq, (diff_since_seq, max_nodes, include_refs));
        let _: &mut AiCompactSnapshot = compact
            .set_dropped_since_last_read(frame.get_dropped_since_last_read())
            .set_gap_detected(frame.get_gap_detected())
            .set_redacted_field_count(frame.get_redacted_field_count());
        Some(compact)
    }
}

/// Background non-blocking HTTP/JSON worker implementation isolating all network I/O, auth checks, observation reads, and serialization off the UI thread.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`BridgeWorkerState`].
impl BridgeWorkerState {
    /// Parses optional compact/diff query flags (`compact`, `diff_since_seq`, `max_nodes`, `include_refs`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw URL query string without the leading `?`.
    ///
    /// # Returns
    ///
    /// - `(bool, Option<u64>, usize, bool)` - `(enabled, diff_since_seq, max_nodes, include_refs)`.
    #[must_use]
    fn parse_compact_query(query: &str) -> (bool, Option<u64>, usize, bool) {
        let compact_flag: bool = query
            .split('&')
            .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_COMPACT_PREFIX))
            .is_some_and(|val: &str| val == HTTP_QUERY_TRUE);
        let diff_since_seq: Option<u64> = query
            .split('&')
            .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_DIFF_SINCE_SEQ_PREFIX))
            .and_then(|val: &str| val.parse::<u64>().ok());
        let max_nodes: usize = query
            .split('&')
            .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_MAX_NODES_PREFIX))
            .and_then(|val: &str| val.parse::<usize>().ok())
            .unwrap_or(0);
        let include_refs: bool = query
            .split('&')
            .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_INCLUDE_REFS_PREFIX))
            .is_some_and(|val: &str| val == HTTP_QUERY_TRUE);
        (
            compact_flag || diff_since_seq.is_some(),
            diff_since_seq,
            max_nodes,
            include_refs,
        )
    }

    /// Returns `true` when `addr` strictly targets a loopback interface (`127.*`, `[::1]`, or `localhost`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Candidate bind address (`host:port`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff loopback.
    #[must_use]
    fn is_loopback_address(addr: &str) -> bool {
        let trimmed: &str = addr.trim();
        if trimmed.starts_with(LOOPBACK_IPV6_BRACKET) {
            return true;
        }
        let host: &str = trimmed
            .rsplit_once(':')
            .map(|(height_val, _): (&str, &str)| height_val)
            .unwrap_or(trimmed);
        host.starts_with(LOOPBACK_IPV4_PREFIX) || host.eq_ignore_ascii_case(LOOPBACK_LOCALHOST)
    }

    /// Runs the cooperative non-blocking accept, read, dispatch, and response-write loop until `shutdown` is raised.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable worker state.
    fn run_loop(&mut self) {
        let shutdown: Arc<AtomicBool> = {
            let Self { shutdown, .. } = self;
            Arc::clone(shutdown)
        };
        while !shutdown.load(Ordering::Acquire) {
            let mut progressed: bool = false;
            if self.accept_pending() {
                progressed = true;
            }
            if self.poll_reading_clients() {
                progressed = true;
            }
            if self.poll_waiting_replies() {
                progressed = true;
            }
            if !progressed {
                sleep(Duration::from_micros(BRIDGE_IDLE_SLEEP_US));
            }
        }
        self.drain_on_shutdown();
    }

    /// Accepts all queued non-blocking TCP client connections, rejecting excess sockets with HTTP `429` backpressure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable worker state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one connection was accepted.
    fn accept_pending(&mut self) -> bool {
        let mut accepted: bool = false;
        let Self {
            listener,
            reading,
            waiting,
            backpressure_rejected,
            ..
        } = self;
        loop {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    accepted = true;
                    if reading.len().saturating_add(waiting.len()) >= HTTP_MAX_CONCURRENT_SOCKETS {
                        let _: u64 = backpressure_rejected.fetch_add(1, Ordering::AcqRel);
                        let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                            DEV_BRIDGE_ERR_BACKPRESSURE,
                            ERR_QUEUE_SATURATED.to_string(),
                        );
                        Self::write_json_response(
                            &mut stream,
                            HTTP_STATUS_TOO_MANY_REQUESTS,
                            &resp,
                            None,
                        );
                        continue;
                    }
                    let _: io::Result<()> = stream.set_nonblocking(true);
                    reading.push(PendingClientRead {
                        stream,
                        raw_bytes: Vec::with_capacity(4096),
                        header_end: None,
                        content_length: 0,
                        deadline: Instant::now() + Duration::from_millis(HTTP_READ_TIMEOUT_MS),
                    });
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        accepted
    }

    /// Polls all non-blocking reading sockets, dispatching complete HTTP requests off-thread or into the bounded UI channel.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable worker state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any socket read bytes or transitioned to waiting/completed.
    fn poll_reading_clients(&mut self) -> bool {
        let mut progressed: bool = false;
        let now: Instant = Instant::now();
        let mut remaining: Vec<PendingClientRead> = Vec::new();
        let Self {
            reading,
            waiting,
            ui_tx,
            requests_served,
            backpressure_rejected,
            auth_rejected,
            pending_count,
            security,
            observation_slot,
            ..
        } = self;
        let active_reads: Vec<PendingClientRead> = take(reading);
        for mut client in active_reads.into_iter() {
            let mut chunk: [u8; 4096] = [0; 4096];
            let mut eof: bool = false;
            let mut fatal: bool = false;
            loop {
                match client.stream.read(&mut chunk) {
                    Ok(0) => {
                        eof = true;
                        break;
                    }
                    Ok(item_count) => {
                        progressed = true;
                        client.raw_bytes.extend_from_slice(&chunk[..item_count]);
                        if client.header_end.is_none()
                            && let Some(pos) = client
                                .raw_bytes
                                .windows(HTTP_HEADER_SEP_BYTES.len())
                                .position(|width_val: &[u8]| width_val == HTTP_HEADER_SEP_BYTES)
                        {
                            let body_start: usize = pos + HTTP_HEADER_SEP_BYTES.len();
                            client.header_end = Some(body_start);
                            let head_str: String =
                                String::from_utf8_lossy(&client.raw_bytes[..pos]).into_owned();
                            for line in head_str.lines().skip(1) {
                                if let Some((entry_index, item_val)) = line.split_once(':')
                                    && entry_index
                                        .trim()
                                        .eq_ignore_ascii_case(HTTP_HEADER_CONTENT_LENGTH)
                                {
                                    client.content_length = item_val
                                        .trim()
                                        .parse::<usize>()
                                        .unwrap_or(0)
                                        .min(HTTP_MAX_BODY_BYTES);
                                }
                            }
                        }
                        if let Some(body_start) = client.header_end
                            && client.raw_bytes.len() >= body_start + client.content_length
                        {
                            break;
                        }
                        if client.raw_bytes.len() >= HTTP_MAX_BODY_BYTES + 16_384 {
                            break;
                        }
                    }
                    Err(err) if err.kind() == ErrorKind::WouldBlock => break,
                    Err(_) => {
                        fatal = true;
                        break;
                    }
                }
            }
            if fatal {
                continue;
            }
            let ready: bool = client.header_end.is_some_and(|body_start: usize| {
                client.raw_bytes.len() >= body_start + client.content_length
            }) || client.raw_bytes.len() >= HTTP_MAX_BODY_BYTES + 16_384
                || eof
                || now >= client.deadline;
            if !ready {
                remaining.push(client);
                continue;
            }
            progressed = true;
            let request: BridgeParsedRequest = match Self::parse_http_buffer(
                &client.raw_bytes,
                client.header_end,
                client.content_length,
            ) {
                Some(request) => request,
                None => continue,
            };
            let allowed_origin: Option<String> =
                if Self::is_allowed_origin(request.origin.as_deref()) {
                    request.origin.clone()
                } else {
                    None
                };
            let served_now: u64 = requests_served.load(Ordering::Acquire);
            let rejected_now: u64 = backpressure_rejected.load(Ordering::Acquire);
            let auth_rej_now: u64 = auth_rejected.load(Ordering::Acquire);
            let depth_now: usize = pending_count.load(Ordering::Acquire);
            let route: BridgeWorkerRoute = Self::route_http_request(
                &request,
                (served_now, rejected_now, auth_rej_now, depth_now),
                security,
                observation_slot,
                auth_rejected,
            );
            match route {
                BridgeWorkerRoute::Immediate {
                    raw_http,
                    count_served,
                } => {
                    Self::write_raw_http(&mut client.stream, &raw_http);
                    if count_served {
                        let _: u64 = requests_served.fetch_add(1, Ordering::AcqRel);
                    }
                }
                BridgeWorkerRoute::UiRequest(request) => {
                    let (reply_tx, reply_rx): (
                        SyncSender<AiSchemaResponse>,
                        Receiver<AiSchemaResponse>,
                    ) = sync_channel(1);
                    let cmd: BridgeUiCommand = BridgeUiCommand {
                        request: *request,
                        reply_tx,
                    };
                    match ui_tx.try_send(cmd) {
                        Ok(()) => {
                            let _: usize = pending_count.fetch_add(1, Ordering::AcqRel);
                            waiting.push(WaitingClientReply {
                                stream: client.stream,
                                reply_rx,
                                allowed_origin,
                                deadline: Instant::now()
                                    + Duration::from_millis(HTTP_UI_REPLY_TIMEOUT_MS),
                            });
                        }
                        Err(TrySendError::Full(_)) => {
                            let _: u64 = backpressure_rejected.fetch_add(1, Ordering::AcqRel);
                            let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                                DEV_BRIDGE_ERR_BACKPRESSURE,
                                ERR_QUEUE_SATURATED.to_string(),
                            );
                            Self::write_json_response(
                                &mut client.stream,
                                HTTP_STATUS_TOO_MANY_REQUESTS,
                                &resp,
                                allowed_origin.as_deref(),
                            );
                        }
                        Err(TrySendError::Disconnected(_)) => {
                            let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                                ERR_CODE_BRIDGE_SHUTDOWN,
                                ERR_BRIDGE_SHUTDOWN.to_string(),
                            );
                            Self::write_json_response(
                                &mut client.stream,
                                HTTP_STATUS_SERVICE_UNAVAILABLE,
                                &resp,
                                allowed_origin.as_deref(),
                            );
                        }
                    }
                }
            }
        }
        *reading = remaining;
        progressed
    }

    /// Polls all sockets awaiting UI-thread results, serializes JSON responses off-thread, and writes HTTP replies.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable worker state.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when at least one waiting client completed or timed out.
    fn poll_waiting_replies(&mut self) -> bool {
        let mut progressed: bool = false;
        let now: Instant = Instant::now();
        let mut remaining: Vec<WaitingClientReply> = Vec::new();
        let Self {
            waiting,
            requests_served,
            ..
        } = self;
        let active_waiters: Vec<WaitingClientReply> = take(waiting);
        for mut waiter in active_waiters.into_iter() {
            match waiter.reply_rx.try_recv() {
                Ok(resp) => {
                    progressed = true;
                    Self::write_json_response(
                        &mut waiter.stream,
                        HTTP_STATUS_OK,
                        &resp,
                        waiter.allowed_origin.as_deref(),
                    );
                    let _: u64 = requests_served.fetch_add(1, Ordering::AcqRel);
                }
                Err(TryRecvError::Disconnected) => {
                    progressed = true;
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        ERR_CODE_BRIDGE_SHUTDOWN,
                        ERR_BRIDGE_SHUTDOWN.to_string(),
                    );
                    Self::write_json_response(
                        &mut waiter.stream,
                        HTTP_STATUS_SERVICE_UNAVAILABLE,
                        &resp,
                        waiter.allowed_origin.as_deref(),
                    );
                }
                Err(TryRecvError::Empty) => {
                    if now >= waiter.deadline {
                        progressed = true;
                        let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                            ERR_CODE_UI_TIMEOUT,
                            ERR_UI_TIMEOUT.to_string(),
                        );
                        Self::write_json_response(
                            &mut waiter.stream,
                            HTTP_STATUS_GATEWAY_TIMEOUT,
                            &resp,
                            waiter.allowed_origin.as_deref(),
                        );
                    } else {
                        remaining.push(waiter);
                    }
                }
            }
        }
        *waiting = remaining;
        progressed
    }

    /// Responds cleanly with `503 Service Unavailable` to any sockets still waiting when the bridge shuts down.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable worker state.
    fn drain_on_shutdown(&mut self) {
        let Self {
            waiting, reading, ..
        } = self;
        let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
            ERR_CODE_BRIDGE_SHUTDOWN,
            ERR_BRIDGE_SHUTDOWN.to_string(),
        );
        for mut waiter in waiting.drain(..) {
            Self::write_json_response(
                &mut waiter.stream,
                HTTP_STATUS_SERVICE_UNAVAILABLE,
                &resp,
                waiter.allowed_origin.as_deref(),
            );
        }
        reading.clear();
    }

    /// Returns `true` when `host` is a loopback IP literal or the case-insensitive localhost name.
    ///
    /// # Arguments
    ///
    /// - `&str` - Host name or unbracketed IP literal.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the host is restricted to loopback.
    #[must_use]
    fn is_loopback_host(host: &str) -> bool {
        if host.eq_ignore_ascii_case(LOOPBACK_LOCALHOST) || host == LOOPBACK_IPV6 {
            return true;
        }
        if !host.starts_with(LOOPBACK_IPV4_PREFIX) {
            return false;
        }
        let octets: Vec<&str> = host.split('.').collect();
        octets.len() == 4
            && octets
                .iter()
                .all(|octet: &&str| octet.parse::<u8>().is_ok())
    }

    /// Parses a Host or Origin authority and returns its host only for a valid loopback endpoint.
    ///
    /// # Arguments
    ///
    /// - `&str` - HTTP authority optionally containing a numeric port.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Loopback host when the authority has no user info, path, or invalid port.
    #[must_use]
    fn loopback_authority_host(authority: &str) -> Option<&str> {
        let authority: &str = authority.trim();
        let has_forbidden_character: bool = authority.chars().any(|character: char| {
            if character.is_whitespace() {
                return true;
            }
            matches!(character, '@' | '/' | '?' | '#' | '\\' | ',')
        });
        if authority.is_empty() || has_forbidden_character {
            return None;
        }
        let (host, port): (&str, Option<&str>) = if let Some(rest) = authority.strip_prefix('[') {
            let (host, suffix): (&str, &str) = rest.split_once(']')?;
            if suffix.is_empty() {
                (host, None)
            } else {
                (host, Some(suffix.strip_prefix(':')?))
            }
        } else if let Some((host, port)) = authority.split_once(':') {
            (host, Some(port))
        } else {
            (authority, None)
        };
        let invalid_port: bool = port.is_some_and(|value: &str| {
            if value.is_empty() {
                return true;
            }
            if !value.bytes().all(|byte: u8| byte.is_ascii_digit()) {
                return true;
            }
            value.parse::<u16>().is_err()
        });
        if invalid_port {
            return None;
        }
        Self::is_loopback_host(host).then_some(host)
    }

    /// Returns `true` when an optional Origin is absent or exactly matches the loopback CORS allowlist.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional Origin header value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for no Origin or an HTTP(S) localhost, `127.0.0.1`, or `::1` origin.
    #[must_use]
    fn is_allowed_origin(origin: Option<&str>) -> bool {
        let origin: &str = match origin {
            Some(origin) => origin,
            None => return true,
        };
        let (scheme, authority): (&str, &str) =
            match origin.trim().split_once(HTTP_ORIGIN_SCHEME_SEPARATOR) {
                Some(authority) => authority,
                None => return false,
            };
        if (!scheme.eq_ignore_ascii_case(HTTP_ORIGIN_SCHEME_HTTP)
            && !scheme.eq_ignore_ascii_case(HTTP_ORIGIN_SCHEME_HTTPS))
            || authority.contains(HTTP_ORIGIN_SCHEME_SEPARATOR)
        {
            return false;
        }
        let host: &str = match Self::loopback_authority_host(authority) {
            Some(host) => host,
            None => return false,
        };
        host.eq_ignore_ascii_case(LOOPBACK_LOCALHOST)
            || host == LOOPBACK_IPV4
            || host == LOOPBACK_IPV6
    }

    /// Returns `true` when the required Host header is a valid loopback authority.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Optional Host header value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when Host is present and restricted to loopback.
    #[must_use]
    fn is_allowed_host(host: Option<&str>) -> bool {
        host.is_some_and(|authority: &str| Self::loopback_authority_host(authority).is_some())
    }

    /// Extracts request metadata, security headers, and body from a buffered HTTP/1.1 payload.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw accumulated request bytes.
    /// - `Option<usize>` - Parsed start offset of the HTTP body.
    /// - `usize` - Parsed `Content-Length`.
    ///
    /// # Returns
    ///
    /// - `Option<BridgeParsedRequest>` - Parsed request when the buffer is non-empty.
    #[must_use]
    fn parse_http_buffer(
        raw_bytes: &[u8],
        header_end: Option<usize>,
        content_length: usize,
    ) -> Option<BridgeParsedRequest> {
        if raw_bytes.is_empty() {
            return None;
        }
        let body_start: usize = header_end.unwrap_or(raw_bytes.len());
        let header_slice: &[u8] = &raw_bytes[..body_start.min(raw_bytes.len())];
        let head_text: String = String::from_utf8_lossy(header_slice).into_owned();
        let mut lines: Lines<'_> = head_text.lines();
        let first_line: &str = lines.next().unwrap_or("");
        let mut parts: SplitWhitespace<'_> = first_line.split_whitespace();
        let method: String = parts.next().unwrap_or("GET").to_string();
        let raw_path: &str = parts.next().unwrap_or("/");
        let (path_slice, query_slice): (&str, &str) =
            raw_path.split_once('?').unwrap_or((raw_path, ""));
        let path: String = path_slice.to_string();
        let query: String = query_slice.to_string();
        let mut token: Option<String> = None;
        let mut origin: Option<String> = None;
        let mut host: Option<String> = None;
        let mut duplicate_host: bool = false;
        let mut duplicate_origin: bool = false;
        for line in lines {
            if let Some((entry_index, item_val)) = line.split_once(':') {
                let key_t: &str = entry_index.trim();
                let val_t: &str = item_val.trim();
                if key_t.eq_ignore_ascii_case(HTTP_HEADER_HOST) {
                    duplicate_host |= host.is_some();
                    host = Some(val_t.to_string());
                }
                if key_t.eq_ignore_ascii_case(HTTP_HEADER_ORIGIN) {
                    duplicate_origin |= origin.is_some();
                    origin = Some(val_t.to_string());
                }
                if key_t.eq_ignore_ascii_case(DEV_BRIDGE_HEADER_SESSION_TOKEN) && !val_t.is_empty()
                {
                    token = Some(val_t.to_string());
                } else if token.is_none()
                    && key_t.eq_ignore_ascii_case(HTTP_HEADER_AUTHORIZATION)
                    && let Some(rest) = val_t.strip_prefix(HTTP_BEARER_PREFIX)
                {
                    let clean: &str = rest.trim();
                    if !clean.is_empty() {
                        token = Some(clean.to_string());
                    }
                }
            }
        }
        let body_end: usize = (body_start + content_length).min(raw_bytes.len());
        let body: String = if body_start < raw_bytes.len() {
            let slice: &[u8] = if content_length > 0 {
                &raw_bytes[body_start..body_end]
            } else {
                &raw_bytes[body_start..]
            };
            String::from_utf8_lossy(slice).trim().to_string()
        } else {
            String::new()
        };
        Some(BridgeParsedRequest {
            method,
            path,
            query,
            body,
            token,
            origin,
            host,
            duplicate_host,
            duplicate_origin,
        })
    }

    /// Returns `true` when `req` mutates runtime state or runs actions/scripts/flows.
    ///
    /// # Arguments
    ///
    /// - `&AiSchemaRequest` - Candidate decoded AI schema request.
    ///
    /// # Returns
    ///
    /// - `bool` - True when `DevBridgeCapability::ReadAndAct` is required.
    #[must_use]
    fn request_requires_action(req: &AiSchemaRequest) -> bool {
        matches!(
            req,
            AiSchemaRequest::ExecuteAction { .. }
                | AiSchemaRequest::ExecuteBatch { .. }
                | AiSchemaRequest::RunTestScript { .. }
                | AiSchemaRequest::RunE2eFlow { .. }
                | AiSchemaRequest::CaptureScreenshot { .. }
        )
    }

    /// Evaluates session capability authorization off-thread and returns an immediate `401`/`403` route on denial.
    ///
    /// # Arguments
    ///
    /// - `bool` - True when the route mutates UI state.
    /// - `Option<&str>` - Optional session token.
    /// - `Option<&str>` - Validated loopback Origin to reflect in CORS response headers.
    /// - `&Arc<RwLock<DevBridgeSecurityState>>` - Shared security state.
    /// - `&Arc<AtomicU64>` - Auth rejection atomic counter.
    ///
    /// # Returns
    ///
    /// - `Option<BridgeWorkerRoute>` - Immediate error route when denied, or `None` when permitted.
    #[must_use]
    fn check_auth_route(
        requires_action: bool,
        token: Option<&str>,
        origin: Option<&str>,
        security: &Arc<RwLock<DevBridgeSecurityState>>,
        auth_rejected: &Arc<AtomicU64>,
    ) -> Option<BridgeWorkerRoute> {
        let auth_res: Result<(), (&'static str, &'static str, &'static str)> =
            match SafeSync::rwlock_read(security) {
                Some(guard) => guard.authorize(requires_action, token),
                None => Err((
                    HTTP_STATUS_SERVICE_UNAVAILABLE,
                    DEV_BRIDGE_ERR_BACKPRESSURE,
                    ERR_SESSION_UNAUTHORIZED,
                )),
            };
        match auth_res {
            Ok(()) => None,
            Err((status, code, msg)) => {
                let _: u64 = auth_rejected.fetch_add(1, Ordering::AcqRel);
                let resp: AiSchemaResponse =
                    AiSchemaResponse::failure_with_code(code, msg.to_string());
                Some(BridgeWorkerRoute::Immediate {
                    raw_http: Self::format_json_http(status, &resp, origin),
                    count_served: false,
                })
            }
        }
    }

    /// Routes a parsed HTTP request either directly on the worker thread or into a decoded `AiSchemaRequest` for the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&BridgeParsedRequest` - Parsed request metadata including Host and Origin security headers.
    /// - `(u64, u64, u64, usize)` - `(served_now, rejected_now, auth_rejected_now, depth_now)`.
    /// - `&Arc<RwLock<DevBridgeSecurityState>>` - Shared security policy state.
    /// - `&Arc<RwLock<DevBridgeObservationSlot>>` - Shared coalesced observation mailbox.
    /// - `&Arc<AtomicU64>` - Auth rejection atomic counter.
    ///
    /// # Returns
    ///
    /// - `BridgeWorkerRoute` - Immediate off-thread HTTP reply or decoded UI-thread request.
    #[must_use]
    fn route_http_request(
        request: &BridgeParsedRequest,
        counters: (u64, u64, u64, usize),
        security: &Arc<RwLock<DevBridgeSecurityState>>,
        observation_slot: &Arc<RwLock<DevBridgeObservationSlot>>,
        auth_rejected: &Arc<AtomicU64>,
    ) -> BridgeWorkerRoute {
        let method: &str = &request.method;
        let path: &str = &request.path;
        let query: &str = &request.query;
        let body: &str = &request.body;
        let token: Option<&str> = request.token.as_deref();
        let (served_now, rejected_now, auth_rej_now, depth_now): (u64, u64, u64, usize) = counters;
        let origin_allowed: bool = Self::is_allowed_origin(request.origin.as_deref());
        let host_allowed: bool = Self::is_allowed_host(request.host.as_deref());
        let duplicate_security_header: bool = if request.duplicate_host {
            true
        } else {
            request.duplicate_origin
        };
        let origin_rejected: bool = if !origin_allowed {
            true
        } else {
            request.duplicate_origin
        };
        let security_headers_rejected: bool = if duplicate_security_header {
            true
        } else {
            let origin_or_host_rejected: bool = if origin_rejected { true } else { !host_allowed };
            origin_or_host_rejected
        };
        if security_headers_rejected {
            let (code, message): (&str, &str) = if origin_rejected {
                (DEV_BRIDGE_ERR_ORIGIN_FORBIDDEN, ERR_ORIGIN_FORBIDDEN)
            } else {
                (DEV_BRIDGE_ERR_HOST_FORBIDDEN, ERR_HOST_FORBIDDEN)
            };
            let resp: AiSchemaResponse =
                AiSchemaResponse::failure_with_code(code, message.to_string());
            let cors_origin: Option<&str> =
                if origin_allowed && !request.duplicate_host && !request.duplicate_origin {
                    request.origin.as_deref()
                } else {
                    None
                };
            return BridgeWorkerRoute::Immediate {
                raw_http: Self::format_json_http(HTTP_STATUS_FORBIDDEN, &resp, cors_origin),
                count_served: false,
            };
        }
        let allowed_origin: Option<&str> = request.origin.as_deref();
        if method.eq_ignore_ascii_case(HTTP_METHOD_OPTIONS) {
            return BridgeWorkerRoute::Immediate {
                raw_http: Self::format_options_http(allowed_origin),
                count_served: true,
            };
        }
        if path == HTTP_PATH_AI_HEALTH {
            let (dropped_obs, obs_seq): (u64, u64) =
                match SafeSync::try_rwlock_read(observation_slot) {
                    Some(guard) => (guard.dropped_total, guard.published_seq),
                    None => (0, 0),
                };
            let read_only_default: bool = match SafeSync::try_rwlock_read(security) {
                Some(guard) => guard.read_only_default,
                None => false,
            };
            let payload: DevBridgeHealthPayload = DevBridgeHealthPayload {
                status: HEALTH_STATUS_OK.to_string(),
                requests_served: served_now,
                backpressure_rejected: rejected_now,
                auth_rejected: auth_rej_now,
                dropped_observations: dropped_obs,
                observation_seq: obs_seq,
                read_only_default,
                queue_depth: depth_now,
                protocol: AI_SCHEMA_PROTOCOL_VERSION.to_string(),
                supported_protocols: vec![
                    AI_SCHEMA_PROTOCOL_VERSION.to_string(),
                    AI_SCHEMA_V2_PROTOCOL_VERSION.to_string(),
                ],
            };
            let data: Value = to_value(payload).unwrap_or(Value::Null);
            let resp: AiSchemaResponse = AiSchemaResponse::success(data);
            return BridgeWorkerRoute::Immediate {
                raw_http: Self::format_json_http(HTTP_STATUS_OK, &resp, allowed_origin),
                count_served: true,
            };
        }
        if path == HTTP_PATH_AI_OBSERVATION {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let (compact_mode, diff_since_seq, max_nodes, include_refs): (
                bool,
                Option<u64>,
                usize,
                bool,
            ) = Self::parse_compact_query(query);
            let payload_opt: Option<Value> = match SafeSync::rwlock_write(observation_slot) {
                Some(mut guard) if compact_mode => guard
                    .consume_compact(diff_since_seq, max_nodes, include_refs)
                    .map(|obs: AiCompactSnapshot| to_value(obs).unwrap_or(Value::Null)),
                Some(mut guard) => guard
                    .consume_latest()
                    .map(|obs: AiObservationFrame| to_value(obs).unwrap_or(Value::Null)),
                None => None,
            };
            let resp: AiSchemaResponse = match payload_opt {
                Some(val) => AiSchemaResponse::success_v2(val),
                None => AiSchemaResponse::failure_with_code(
                    ERR_CODE_NO_OBSERVATION,
                    ERR_NO_OBSERVATION.to_string(),
                ),
            };
            return BridgeWorkerRoute::Immediate {
                raw_http: Self::format_json_http(HTTP_STATUS_OK, &resp, allowed_origin),
                count_served: true,
            };
        }
        if path == HTTP_PATH_SCHEMA || path == HTTP_PATH_AI_SCHEMA {
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::DescribeSchema));
        }
        if path == HTTP_PATH_SNAPSHOT || path == HTTP_PATH_AI_SNAPSHOT {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let (compact_mode, diff_since_seq, max_nodes, include_refs): (
                bool,
                Option<u64>,
                usize,
                bool,
            ) = Self::parse_compact_query(query);
            if compact_mode {
                return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::CompactSnapshot {
                    diff_since_seq,
                    max_nodes,
                    include_refs,
                }));
            }
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::Snapshot {
                include_layout_tree: true,
            }));
        }
        if path == HTTP_PATH_AI_SNAPSHOT_V2 {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let (compact_mode, diff_since_seq, max_nodes, include_refs): (
                bool,
                Option<u64>,
                usize,
                bool,
            ) = Self::parse_compact_query(query);
            if compact_mode {
                return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::CompactSnapshot {
                    diff_since_seq,
                    max_nodes,
                    include_refs,
                }));
            }
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::SnapshotV2 {
                include_layout_tree: true,
                include_rgba_hash: true,
            }));
        }
        if path == HTTP_PATH_AI_A11Y {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::AccessibilityTree));
        }
        if path == HTTP_PATH_AI_DIAGNOSTICS {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let include_layout: bool = query
                .split('&')
                .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_LAYOUT_PREFIX))
                .is_some_and(|val: &str| val == HTTP_QUERY_TRUE);
            let hit_x: Option<f32> = query
                .split('&')
                .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_X_PREFIX))
                .and_then(|val: &str| val.parse::<f32>().ok());
            let hit_y: Option<f32> = query
                .split('&')
                .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_Y_PREFIX))
                .and_then(|val: &str| val.parse::<f32>().ok());
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::InspectDiagnostics {
                include_layout_tree: include_layout,
                hit_test_x: hit_x,
                hit_test_y: hit_y,
                max_events: 0,
            }));
        }
        if path == HTTP_PATH_AI_HIT_TEST {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let body_val: Option<Value> = if body.is_empty() {
                None
            } else {
                from_str::<Value>(body).ok()
            };
            let pos_x: f32 = query
                .split('&')
                .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_X_PREFIX))
                .and_then(|val: &str| val.parse::<f32>().ok())
                .or_else(|| {
                    body_val
                        .as_ref()
                        .and_then(|obj: &Value| obj.get("x"))
                        .and_then(Value::as_f64)
                        .map(|num: f64| num as f32)
                })
                .unwrap_or(0.0);
            let pos_y: f32 = query
                .split('&')
                .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_Y_PREFIX))
                .and_then(|val: &str| val.parse::<f32>().ok())
                .or_else(|| {
                    body_val
                        .as_ref()
                        .and_then(|obj: &Value| obj.get("y"))
                        .and_then(Value::as_f64)
                        .map(|num: f64| num as f32)
                })
                .unwrap_or(0.0);
            let selector: Option<UiSelector> = body_val
                .as_ref()
                .and_then(|obj: &Value| obj.get(HTTP_FIELD_SELECTOR))
                .and_then(|sel_val: &Value| from_value::<UiSelector>(sel_val.clone()).ok());
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::ExplainHitTest {
                x: pos_x,
                y: pos_y,
                selector,
            }));
        }
        if path == HTTP_PATH_AI_ANOMALIES {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let strict: bool = query
                .split('&')
                .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_STRICT_PREFIX))
                .is_some_and(|val: &str| val == HTTP_QUERY_TRUE);
            let include_ghost: bool = query
                .split('&')
                .find_map(|pair: &str| pair.strip_prefix(HTTP_QUERY_GHOST_PREFIX))
                .is_some_and(|val: &str| val == HTTP_QUERY_TRUE);
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::AuditAnomalies {
                strict,
                include_ghost_diff: include_ghost,
                channel_tolerance: ANOMALY_DEFAULT_GHOST_CHANNEL_TOLERANCE,
            }));
        }
        if path == HTTP_PATH_VERIFY_PROTOCOL {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let request: AiSchemaRequest = parse_verify_protocol_http_request(query, body);
            return BridgeWorkerRoute::UiRequest(Box::new(request));
        }
        if path == HTTP_PATH_DISPLAY_SNAPSHOT {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::DisplaySnapshot));
        }
        if path == HTTP_PATH_EVENT_TRACE {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::EventTrace));
        }
        if path == HTTP_PATH_RUNTIME_TELEMETRY {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::RuntimeTelemetry));
        }
        if path == HTTP_PATH_PANIC_FORENSICS {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let feed: VerifyPanicForensicsReportV1 = capture_panic_forensics_report();
            let data: Value = to_value(feed).unwrap_or(Value::Null);
            let resp: AiSchemaResponse = AiSchemaResponse::success_v2(data);
            return BridgeWorkerRoute::Immediate {
                raw_http: Self::format_json_http(HTTP_STATUS_OK, &resp, allowed_origin),
                count_served: true,
            };
        }
        if path == HTTP_PATH_DYNAMIC_UI_TELEMETRY {
            if let Some(denied) =
                Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let snap: AiDynamicTelemetrySnapshot = AiDynamicSpec::telemetry_snapshot();
            let data: Value = to_value(snap).unwrap_or(Value::Null);
            let resp: AiSchemaResponse = AiSchemaResponse::success_v2(data);
            return BridgeWorkerRoute::Immediate {
                raw_http: Self::format_json_http(HTTP_STATUS_OK, &resp, allowed_origin),
                count_served: true,
            };
        }
        if (path == HTTP_PATH_QUERY || path == HTTP_PATH_AI_QUERY) && !body.is_empty() {
            return match from_str::<AiSchemaRequest>(body) {
                Ok(req) => {
                    let needs_act: bool = Self::request_requires_action(&req);
                    if let Some(denied) = Self::check_auth_route(
                        needs_act,
                        token,
                        allowed_origin,
                        security,
                        auth_rejected,
                    ) {
                        return denied;
                    }
                    BridgeWorkerRoute::UiRequest(Box::new(req))
                }
                Err(err) => {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        ERR_CODE_INVALID_JSON,
                        format!("{ERR_INVALID_REQUEST_JSON}: {err}"),
                    );
                    BridgeWorkerRoute::Immediate {
                        raw_http: Self::format_json_http(
                            HTTP_STATUS_BAD_REQUEST,
                            &resp,
                            allowed_origin,
                        ),
                        count_served: false,
                    }
                }
            };
        }
        if path == HTTP_PATH_AI_CONFIG {
            if method.eq_ignore_ascii_case("GET") || body.is_empty() {
                if let Some(denied) =
                    Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
                {
                    return denied;
                }
                return BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::GetConfig {
                    keys: Vec::new(),
                }));
            }
            if let Some(denied) =
                Self::check_auth_route(true, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let parsed_action: Result<AiAction, String> = match from_str::<Value>(body) {
                Ok(Value::Object(mut obj)) => {
                    if let (Some(Value::String(entry_index)), Some(item_val)) =
                        (obj.remove("key"), obj.remove("value"))
                    {
                        Ok(AiAction::SetConfig {
                            key: entry_index,
                            value: item_val,
                        })
                    } else if let Some(Value::Object(entries_obj)) = obj.remove("entries") {
                        let mut entries: BTreeMap<String, Value> = BTreeMap::new();
                        for (axis_index, tex_v) in entries_obj.into_iter() {
                            let _: Option<Value> = entries.insert(axis_index, tex_v);
                        }
                        Ok(AiAction::ApplyConfig { entries })
                    } else {
                        let mut entries: BTreeMap<String, Value> = BTreeMap::new();
                        for (key_val, bary_v) in obj.into_iter() {
                            let _: Option<Value> = entries.insert(key_val, bary_v);
                        }
                        Ok(AiAction::ApplyConfig { entries })
                    }
                }
                Ok(_) => Err("Expected JSON object for /ai/config".to_string()),
                Err(err) => Err(err.to_string()),
            };
            return match parsed_action {
                Ok(action) => {
                    BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::ExecuteAction {
                        action,
                    }))
                }
                Err(err) => {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        ERR_CODE_INVALID_JSON,
                        format!("{ERR_INVALID_CONFIG_JSON}: {err}"),
                    );
                    BridgeWorkerRoute::Immediate {
                        raw_http: Self::format_json_http(
                            HTTP_STATUS_BAD_REQUEST,
                            &resp,
                            allowed_origin,
                        ),
                        count_served: false,
                    }
                }
            };
        }
        if path == HTTP_PATH_AI_BATCH && !body.is_empty() {
            if let Some(denied) =
                Self::check_auth_route(true, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            let parsed_batch: Result<AiSchemaRequest, String> = match from_str::<Value>(body) {
                Ok(Value::Object(mut obj)) => {
                    let _: &mut Value = obj
                        .entry("op".to_string())
                        .or_insert_with(|| Value::String("ExecuteBatch".to_string()));
                    from_value::<AiSchemaRequest>(Value::Object(obj))
                        .map_err(|event_ref: Error| event_ref.to_string())
                }
                Ok(Value::Array(arr)) => from_value::<Vec<AiAction>>(Value::Array(arr))
                    .map(|actions: Vec<AiAction>| AiSchemaRequest::ExecuteBatch {
                        actions,
                        step_after_each: false,
                        include_snapshot: false,
                    })
                    .map_err(|error_val: Error| error_val.to_string()),
                Ok(_) => Err("Expected JSON object or action array for /ai/batch".to_string()),
                Err(err) => Err(err.to_string()),
            };
            return match parsed_batch {
                Ok(req) => BridgeWorkerRoute::UiRequest(Box::new(req)),
                Err(err) => {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        ERR_CODE_INVALID_JSON,
                        format!("{ERR_INVALID_BATCH_JSON}: {err}"),
                    );
                    BridgeWorkerRoute::Immediate {
                        raw_http: Self::format_json_http(
                            HTTP_STATUS_BAD_REQUEST,
                            &resp,
                            allowed_origin,
                        ),
                        count_served: false,
                    }
                }
            };
        }
        if path == HTTP_PATH_AI_ACTION && !body.is_empty() {
            if let Some(denied) =
                Self::check_auth_route(true, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            return match from_str::<AiAction>(body) {
                Ok(action) => {
                    BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::ExecuteAction {
                        action,
                    }))
                }
                Err(err) => {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        ERR_CODE_INVALID_JSON,
                        format!("{ERR_INVALID_ACTION_JSON}: {err}"),
                    );
                    BridgeWorkerRoute::Immediate {
                        raw_http: Self::format_json_http(
                            HTTP_STATUS_BAD_REQUEST,
                            &resp,
                            allowed_origin,
                        ),
                        count_served: false,
                    }
                }
            };
        }
        if path == HTTP_PATH_AI_SCRIPT && !body.is_empty() {
            if let Some(denied) =
                Self::check_auth_route(true, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            return match from_str::<UiTestScript>(body) {
                Ok(script) => {
                    BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::RunTestScript {
                        script,
                    }))
                }
                Err(err) => {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        ERR_CODE_INVALID_JSON,
                        format!("{ERR_INVALID_SCRIPT_JSON}: {err}"),
                    );
                    BridgeWorkerRoute::Immediate {
                        raw_http: Self::format_json_http(
                            HTTP_STATUS_BAD_REQUEST,
                            &resp,
                            allowed_origin,
                        ),
                        count_served: false,
                    }
                }
            };
        }
        if path == HTTP_PATH_AI_E2E && !body.is_empty() {
            if let Some(denied) =
                Self::check_auth_route(true, token, allowed_origin, security, auth_rejected)
            {
                return denied;
            }
            return match from_str::<UiE2eFlowV1>(body) {
                Ok(flow) => BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::RunE2eFlow {
                    flow: Box::new(flow),
                    run_id: String::new(),
                    app_build: String::new(),
                })),
                Err(err) => {
                    let resp: AiSchemaResponse = AiSchemaResponse::failure_with_code(
                        ERR_CODE_INVALID_JSON,
                        format!("{ERR_INVALID_E2E_JSON}: {err}"),
                    );
                    BridgeWorkerRoute::Immediate {
                        raw_http: Self::format_json_http(
                            HTTP_STATUS_BAD_REQUEST,
                            &resp,
                            allowed_origin,
                        ),
                        count_served: false,
                    }
                }
            };
        }
        if let Some(denied) =
            Self::check_auth_route(false, token, allowed_origin, security, auth_rejected)
        {
            return denied;
        }
        BridgeWorkerRoute::UiRequest(Box::new(AiSchemaRequest::Snapshot {
            include_layout_tree: true,
        }))
    }

    /// Formats CORS headers that reflect only a validated loopback Origin.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Validated loopback Origin, or `None` for non-browser clients.
    ///
    /// # Returns
    ///
    /// - `String` - CORS headers without a wildcard allow-origin value.
    #[must_use]
    fn format_cors_headers(origin: Option<&str>) -> String {
        let mut headers: String = String::new();
        headers.push_str(HTTP_CORS_VARY_ORIGIN);
        if let Some(origin) = origin {
            headers.push_str(HTTP_CORS_ALLOW_ORIGIN_PREFIX);
            headers.push_str(origin);
            headers.push_str(HTTP_LINE_END);
        }
        headers.push_str(HTTP_CORS_ALLOW_METHODS);
        headers.push_str(HTTP_CORS_ALLOW_HEADERS);
        headers
    }

    /// Formats a JSON `AiSchemaResponse` into a complete HTTP/1.1 response string.
    ///
    /// # Arguments
    ///
    /// - `&str` - HTTP status line suffix (e.g. `"200 OK"`, `"429 Too Many Requests"`).
    /// - `&AiSchemaResponse` - Structured protocol response to encode off-thread.
    /// - `Option<&str>` - Validated loopback Origin to reflect in CORS response headers.
    ///
    /// # Returns
    ///
    /// - `String` - Complete HTTP/1.1 response payload.
    #[must_use]
    fn format_json_http(status: &str, resp: &AiSchemaResponse, origin: Option<&str>) -> String {
        let json_body: String = to_string(resp).unwrap_or_default();
        let cors_headers: String = Self::format_cors_headers(origin);
        let mut reply: String = String::from(HTTP_RESPONSE_PREFIX);
        reply.push_str(status);
        reply.push_str(HTTP_LINE_END);
        reply.push_str(HTTP_JSON_CONTENT_TYPE);
        reply.push_str(&cors_headers);
        reply.push_str(HTTP_CONTENT_LENGTH_PREFIX);
        reply.push_str(&json_body.len().to_string());
        reply.push_str(HTTP_LINE_END);
        reply.push_str(HTTP_CONNECTION_CLOSE);
        reply.push_str(HTTP_LINE_END);
        reply.push_str(&json_body);
        reply
    }

    /// Formats an empty HTTP `204` preflight response with restricted CORS headers.
    ///
    /// # Arguments
    ///
    /// - `Option<&str>` - Validated loopback Origin to reflect in CORS response headers.
    ///
    /// # Returns
    ///
    /// - `String` - Complete HTTP/1.1 preflight response payload.
    #[must_use]
    fn format_options_http(origin: Option<&str>) -> String {
        let cors_headers: String = Self::format_cors_headers(origin);
        let mut reply: String = String::from(HTTP_RESPONSE_PREFIX);
        reply.push_str(HTTP_STATUS_NO_CONTENT);
        reply.push_str(HTTP_LINE_END);
        reply.push_str(&cors_headers);
        reply.push_str(HTTP_CONTENT_LENGTH_ZERO);
        reply.push_str(HTTP_CONNECTION_CLOSE);
        reply.push_str(HTTP_LINE_END);
        reply
    }

    /// Encodes `resp` as JSON and writes the HTTP/1.1 reply on the background worker thread.
    ///
    /// # Arguments
    ///
    /// - `&mut TcpStream` - Connected client socket.
    /// - `&str` - HTTP status string.
    /// - `&AiSchemaResponse` - Response payload to serialize.
    /// - `Option<&str>` - Validated loopback Origin to reflect in CORS response headers.
    fn write_json_response(
        stream: &mut TcpStream,
        status: &str,
        resp: &AiSchemaResponse,
        origin: Option<&str>,
    ) {
        let reply: String = Self::format_json_http(status, resp, origin);
        Self::write_raw_http(stream, &reply);
    }

    /// Writes a pre-formatted HTTP/1.1 response payload with a bounded write timeout and flushes cleanly.
    ///
    /// # Arguments
    ///
    /// - `&mut TcpStream` - Connected client socket.
    /// - `&str` - Raw HTTP/1.1 response bytes.
    fn write_raw_http(stream: &mut TcpStream, raw_http: &str) {
        let _: io::Result<()> = stream.set_nonblocking(false);
        let _: io::Result<()> =
            stream.set_write_timeout(Some(Duration::from_millis(HTTP_WRITE_TIMEOUT_MS)));
        let _: io::Result<()> = stream.write_all(raw_http.as_bytes());
        let _: io::Result<()> = stream.flush();
    }
}

#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
/// Inherent implementation of [`DevAutomationBridge`].
impl DevAutomationBridge {
    /// Returns `true` when the `devtools` feature is enabled on native targets and `false` otherwise.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `true` when `devtools` is enabled on native targets.
    #[must_use]
    pub const fn is_enabled() -> bool {
        true
    }

    /// Builds an inactive bridge instance (used when bind fails or a non-loopback address is rejected).
    ///
    /// # Arguments
    ///
    /// - `usize` - Configured queue capacity.
    /// - `bool` - Whether read-only default mode is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Inactive bridge stub.
    #[must_use]
    fn inactive(queue_capacity: usize, read_only_default: bool) -> Self {
        Self {
            bound_addr: String::new(),
            queue_capacity,
            active: false,
            requests_served: Arc::new(AtomicU64::new(0)),
            backpressure_rejected: Arc::new(AtomicU64::new(0)),
            auth_rejected: Arc::new(AtomicU64::new(0)),
            pending_count: Arc::new(AtomicUsize::new(0)),
            security: Arc::new(RwLock::new(DevBridgeSecurityState::with_policy(
                read_only_default,
            ))),
            observation_slot: Arc::new(RwLock::new(DevBridgeObservationSlot::default())),
            delta_tracker: AiDeltaTracker::default(),
            shutdown: Arc::new(AtomicBool::new(false)),
            ui_rx: None,
            worker: None,
            hooks: None,
        }
    }

    /// Starts an async non-blocking localhost HTTP/JSON AI Schema inspector bound to `addr` with the default bounded queue capacity (`16`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Loopback bind address (e.g. `"127.0.0.1:4174"` or `"127.0.0.1:0"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Bound dev bridge (gracefully disabled if non-loopback or port is occupied).
    #[must_use]
    pub fn start(addr: &str) -> Self {
        Self::start_with_capacity(addr, DEV_BRIDGE_QUEUE_CAPACITY)
    }

    /// Starts an async non-blocking localhost AI Schema inspector with read-only default capability policy enforced off-thread.
    ///
    /// # Arguments
    ///
    /// - `&str` - Loopback bind address (e.g. `"127.0.0.1:0"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Bound dev bridge rejecting mutating actions until a `ReadAndAct` session token is issued.
    #[must_use]
    pub fn start_read_only(addr: &str) -> Self {
        Self::start_internal(addr, DEV_BRIDGE_QUEUE_CAPACITY, true)
    }

    /// Starts an async non-blocking localhost HTTP/JSON AI Schema inspector bound to `addr` with an explicit bounded control queue capacity.
    ///
    /// # Arguments
    ///
    /// - `&str` - Loopback bind address.
    /// - `usize` - Fixed bounded channel capacity (clamped to `>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Bound dev bridge with a resident background I/O worker thread.
    #[must_use]
    pub fn start_with_capacity(addr: &str, capacity: usize) -> Self {
        Self::start_internal(addr, capacity, false)
    }

    /// Internal constructor enforcing loopback binding and initializing bounded control + observation channels.
    ///
    /// # Arguments
    ///
    /// - `&str` - Loopback bind address.
    /// - `usize` - Bounded control channel capacity.
    /// - `bool` - Whether mutating actions require an explicit `ReadAndAct` session token.
    ///
    /// # Returns
    ///
    /// - `Self` - Active dev bridge or inactive instance if bind failed or address was non-loopback.
    #[must_use]
    fn start_internal(addr: &str, capacity: usize, read_only_default: bool) -> Self {
        let queue_capacity: usize = capacity.max(1);
        if !BridgeWorkerState::is_loopback_address(addr) {
            return Self::inactive(queue_capacity, read_only_default);
        }
        let requests_served: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
        let backpressure_rejected: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
        let auth_rejected: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
        let pending_count: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let security: Arc<RwLock<DevBridgeSecurityState>> = Arc::new(RwLock::new(
            DevBridgeSecurityState::with_policy(read_only_default),
        ));
        let observation_slot: Arc<RwLock<DevBridgeObservationSlot>> =
            Arc::new(RwLock::new(DevBridgeObservationSlot::default()));
        let shutdown: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        match TcpListener::bind(addr) {
            Ok(listener) => {
                let _: io::Result<()> = listener.set_nonblocking(true);
                let bound_addr: String = listener
                    .local_addr()
                    .map(|sa: SocketAddr| sa.to_string())
                    .unwrap_or_else(|_: io::Error| addr.to_string());
                let (ui_tx, ui_rx): (SyncSender<BridgeUiCommand>, Receiver<BridgeUiCommand>) =
                    sync_channel(queue_capacity);
                let mut worker_state: BridgeWorkerState = BridgeWorkerState {
                    listener,
                    ui_tx,
                    shutdown: Arc::clone(&shutdown),
                    requests_served: Arc::clone(&requests_served),
                    backpressure_rejected: Arc::clone(&backpressure_rejected),
                    auth_rejected: Arc::clone(&auth_rejected),
                    pending_count: Arc::clone(&pending_count),
                    security: Arc::clone(&security),
                    observation_slot: Arc::clone(&observation_slot),
                    reading: Vec::new(),
                    waiting: Vec::new(),
                };
                let spawn_res: io::Result<JoinHandle<()>> = Builder::new()
                    .name(BRIDGE_WORKER_NAME.to_string())
                    .spawn(move || {
                        worker_state.run_loop();
                    });
                match spawn_res {
                    Ok(handle) => Self {
                        bound_addr,
                        queue_capacity,
                        active: true,
                        requests_served,
                        backpressure_rejected,
                        auth_rejected,
                        pending_count,
                        security,
                        observation_slot,
                        delta_tracker: AiDeltaTracker::default(),
                        shutdown,
                        ui_rx: Some(ui_rx),
                        worker: Some(handle),
                        hooks: None,
                    },
                    Err(_) => Self::inactive(queue_capacity, read_only_default),
                }
            }
            Err(_) => Self::inactive(queue_capacity, read_only_default),
        }
    }

    /// Attaches host-application telemetry and interactive control hooks fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source dev bridge.
    /// - `AiAppHooks` - Host route/theme/game callbacks.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated dev bridge.
    #[must_use]
    pub fn with_hooks(mut self, hooks: AiAppHooks) -> Self {
        let Self { hooks: slot, .. } = &mut self;
        *slot = Some(hooks);
        self
    }

    /// Lazily constructs and attaches host-application hooks only when `devtools` is enabled (zero-cost no-op in default production builds).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source dev bridge.
    /// - `F` - Lazy hook builder closure evaluated only under `devtools`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated dev bridge.
    #[must_use]
    pub fn with_hooks_builder<F>(self, build: F) -> Self
    where
        F: FnOnce() -> AiAppHooks,
    {
        self.with_hooks(build())
    }

    /// Enables or disables read-only default enforcement for mutating action endpoints.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source dev bridge.
    /// - `bool` - When `true`, mutating actions require a valid `ReadAndAct` session token.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated dev bridge.
    #[must_use]
    pub fn with_read_only_default(self, read_only: bool) -> Self {
        let Self { security, .. } = &self;
        if let Some(mut guard) = SafeSync::rwlock_write(security) {
            guard.read_only_default = read_only;
        }
        self
    }

    /// Configures the application scope bound to issued capability sessions.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source dev bridge.
    /// - `&str` - Target application scope identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated dev bridge.
    #[must_use]
    pub fn with_app_scope(self, scope: &str) -> Self {
        let Self { security, .. } = &self;
        if let Some(mut guard) = SafeSync::rwlock_write(security) {
            guard.app_scope = scope.to_string();
        }
        self
    }

    /// Injects a deterministic millisecond clock for testing short-lived session expiration.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source dev bridge.
    /// - `Arc<AtomicU64>` - Injectable millisecond clock.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated dev bridge.
    #[must_use]
    pub fn with_session_clock(self, clock_ms: Arc<AtomicU64>) -> Self {
        let Self { security, .. } = &self;
        if let Some(mut guard) = SafeSync::rwlock_write(security) {
            guard.clock_ms = Some(clock_ms);
        }
        self
    }

    /// Issues a short-lived capability session scoped to this bridge's application.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    /// - `&str` - Unique session identifier.
    /// - `&str` - Secret token string.
    /// - `DevBridgeCapability` - Granted capability tier (`ReadOnly` or `ReadAndAct`).
    /// - `u64` - Session TTL in milliseconds (`0` = non-expiring).
    ///
    /// # Returns
    ///
    /// - `DevBridgeSession` - Registered session descriptor.
    #[must_use]
    pub fn issue_session(
        &self,
        session_id: &str,
        token: &str,
        capability: DevBridgeCapability,
        ttl_ms: u64,
    ) -> DevBridgeSession {
        let Self { security, .. } = self;
        let Some(mut guard) = SafeSync::rwlock_write(security) else {
            return DevBridgeSession::new(
                session_id.to_string(),
                token.to_string(),
                capability,
                String::new(),
                0,
                false,
            );
        };
        let now_ms: u64 = guard.current_ms();
        let expires_at: u64 = if ttl_ms == 0 {
            0
        } else {
            now_ms.saturating_add(ttl_ms)
        };
        let sess: DevBridgeSession = DevBridgeSession::new(
            session_id.to_string(),
            token.to_string(),
            capability,
            guard.app_scope.clone(),
            expires_at,
            false,
        );
        guard.sessions.push(sess.clone());
        sess
    }

    /// Revokes an active capability session by token immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    /// - `&str` - Token string to revoke.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching session was found and revoked.
    pub fn revoke_session(&self, token: &str) -> bool {
        let Self { security, .. } = self;
        let Some(mut guard) = SafeSync::rwlock_write(security) else {
            return false;
        };
        guard
            .sessions
            .iter_mut()
            .any(|sess: &mut DevBridgeSession| {
                if sess.get_token() == token {
                    let _: &mut DevBridgeSession = sess.set_revoked(true);
                    return true;
                }
                false
            })
    }

    /// Publishes the latest frame state into the bounded latest-frame coalescing observation mailbox.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    /// - `&App` - Active application runtime at frame boundary.
    /// - `bool` - Whether to include the full recursive layout tree in the published observation.
    ///
    /// # Returns
    ///
    /// - `u64` - Assigned monotonic observation sequence number.
    pub fn publish_observation(&self, app: &App, include_layout_tree: bool) -> u64 {
        let Self {
            observation_slot,
            hooks,
            ..
        } = self;
        let capture: AiSameFrameCapture =
            AiSchemaProtocol::capture_same_frame(app, include_layout_tree, false, hooks.as_ref());
        let frame: AiObservationFrame = AiObservationFrame {
            observation_seq: 0,
            frame_id: capture.get_frame_id(),
            scene_revision: capture.get_scene_revision(),
            synced: capture.get_synced(),
            dropped_since_last_read: 0,
            gap_detected: false,
            redacted_field_count: capture.get_snapshot().get_redacted_field_count(),
            capture_source: capture.get_capture_source_kind(),
            snapshot: Some(capture.get_snapshot().clone()),
        };
        let Some(mut guard) = SafeSync::rwlock_write(observation_slot) else {
            return 0;
        };
        guard.publish(frame)
    }

    /// Consumes the latest coalesced observation frame locally with dropped/gap counters updated.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `Option<AiObservationFrame>` - Latest published observation frame if available.
    #[must_use]
    pub fn consume_observation(&self) -> Option<AiObservationFrame> {
        let Self {
            observation_slot, ..
        } = self;
        let mut guard: RwLockWriteGuard<'_, DevBridgeObservationSlot> =
            SafeSync::rwlock_write(observation_slot)?;
        guard.consume_latest()
    }

    /// Consumes the latest coalesced observation locally in compact single-line or `~/+/-` semantic-diff mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    /// - `Option<u64>` - Optional baseline `observation_seq` to diff against.
    /// - `usize` - Maximum emitted lines (`0` = unbounded).
    /// - `bool` - Whether to include structured `nodes` ref mappings.
    ///
    /// # Returns
    ///
    /// - `Option<AiCompactSnapshot>` - Latest compact observation payload when published.
    #[must_use]
    pub fn consume_compact_observation(
        &self,
        diff_since_seq: Option<u64>,
        max_nodes: usize,
        include_refs: bool,
    ) -> Option<AiCompactSnapshot> {
        let Self {
            observation_slot, ..
        } = self;
        let mut guard: RwLockWriteGuard<'_, DevBridgeObservationSlot> =
            SafeSync::rwlock_write(observation_slot)?;
        guard.consume_compact(diff_since_seq, max_nodes, include_refs)
    }

    /// Returns the actual bound loopback address if the dev inspector listener is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Bound address string.
    #[must_use]
    pub fn bound_address(&self) -> Option<&str> {
        let Self {
            active, bound_addr, ..
        } = self;
        if *active {
            Some(bound_addr.as_str())
        } else {
            None
        }
    }

    /// Returns total requests completed by the dev automation bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Completed request count.
    #[must_use]
    pub fn requests_served(&self) -> u64 {
        let Self {
            requests_served, ..
        } = self;
        requests_served.load(Ordering::Acquire)
    }

    /// Returns total requests rejected with HTTP `429` / `BACKPRESSURE` due to bounded queue saturation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Backpressure rejection count.
    #[must_use]
    pub fn backpressure_rejected(&self) -> u64 {
        let Self {
            backpressure_rejected,
            ..
        } = self;
        backpressure_rejected.load(Ordering::Acquire)
    }

    /// Returns total requests rejected due to read-only capability or expired/unauthorized session tokens.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Auth/capability rejection count.
    #[must_use]
    pub fn auth_rejected(&self) -> u64 {
        let Self { auth_rejected, .. } = self;
        auth_rejected.load(Ordering::Acquire)
    }

    /// Returns cumulative count of intermediate observation frames dropped by latest-frame coalescing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Dropped observation frame count.
    #[must_use]
    pub fn dropped_observations(&self) -> u64 {
        let Self {
            observation_slot, ..
        } = self;
        match SafeSync::try_rwlock_read(observation_slot) {
            Some(guard) => guard.dropped_total,
            None => 0,
        }
    }

    /// Returns the highest published observation sequence number.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Latest published observation sequence number.
    #[must_use]
    pub fn observation_seq(&self) -> u64 {
        let Self {
            observation_slot, ..
        } = self;
        match SafeSync::try_rwlock_read(observation_slot) {
            Some(guard) => guard.published_seq,
            None => 0,
        }
    }

    /// Returns the fixed bounded control queue capacity configured for this bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Bounded control channel capacity.
    #[must_use]
    pub fn queue_capacity(&self) -> usize {
        let Self { queue_capacity, .. } = self;
        *queue_capacity
    }

    /// Non-blockingly drains pending decoded UI commands strictly within `budget_us` microseconds without ever performing network or disk I/O on the UI thread.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable dev bridge.
    /// - `&mut App` - Active application runtime.
    /// - `u64` - Maximum UI-thread execution budget in microseconds.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of UI commands processed during this frame slice.
    pub fn poll_budgeted(&mut self, app: &mut App, budget_us: u64) -> usize {
        let Self {
            active,
            ui_rx,
            hooks,
            pending_count,
            delta_tracker,
            ..
        } = self;
        if !*active {
            return 0;
        }
        let Some(rx) = ui_rx.as_ref() else {
            return 0;
        };
        let started: Instant = Instant::now();
        let budget_limit: u128 = budget_us as u128;
        let mut served: usize = 0;
        while served < 8 {
            if served > 0 && started.elapsed().as_micros() >= budget_limit {
                break;
            }
            match rx.try_recv() {
                Ok(cmd) => {
                    let _: usize = pending_count.fetch_sub(1, Ordering::AcqRel);
                    let resp: AiSchemaResponse = AiSchemaProtocol::handle_with_hooks_and_delta(
                        app,
                        cmd.request,
                        hooks.as_ref(),
                        Some(delta_tracker),
                    );
                    let _: Result<(), TrySendError<AiSchemaResponse>> = cmd.reply_tx.try_send(resp);
                    served += 1;
                    if budget_limit == 0 || started.elapsed().as_micros() >= budget_limit {
                        break;
                    }
                }
                Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => break,
            }
        }
        served
    }

    /// Non-blockingly drains pending AI Schema UI commands against `app` within the default frame budget (`2000us`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable dev bridge.
    /// - `&mut App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of UI commands processed on this tick.
    pub fn poll(&mut self, app: &mut App) -> usize {
        self.poll_budgeted(app, DEV_BRIDGE_DEFAULT_BUDGET_US)
    }
}

/// Clean shutdown of the resident background worker thread when `DevAutomationBridge` is dropped.
#[cfg(any(debug_assertions, feature = "devtools"))]
#[cfg(not(target_arch = "wasm32"))]
/// Implements [`Drop`] for [`DevAutomationBridge`].
impl Drop for DevAutomationBridge {
    /// Signals the background HTTP worker to exit and joins its thread cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable dev bridge being dropped.
    fn drop(&mut self) {
        let Self {
            shutdown,
            ui_rx,
            worker,
            ..
        } = self;
        shutdown.store(true, Ordering::Release);
        *ui_rx = None;
        if let Some(handle) = worker.take() {
            let _: thread::Result<()> = handle.join();
        }
    }
}

/// Zero-cost release/WASM no-op implementation of `DevAutomationBridge`.
#[cfg(any(
    target_arch = "wasm32",
    not(any(debug_assertions, feature = "devtools"))
))]
/// Inherent implementation of [`DevAutomationBridge`].
impl DevAutomationBridge {
    /// Returns `true` when `devtools` is enabled on native targets (`false` in default/WASM builds).
    ///
    /// # Returns
    ///
    /// - `bool` - Whether dev automation is active.
    #[must_use]
    pub const fn is_enabled() -> bool {
        false
    }

    /// Zero-cost no-op constructor in release builds.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored address string.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-sized bridge stub.
    #[must_use]
    pub const fn start(_addr: &str) -> Self {
        Self
    }

    /// Zero-cost no-op read-only constructor in release builds.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored address string.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-sized bridge stub.
    #[must_use]
    pub const fn start_read_only(_addr: &str) -> Self {
        Self
    }

    /// Zero-cost no-op bounded constructor in release builds.
    ///
    /// # Arguments
    ///
    /// - `&str` - Ignored address string.
    /// - `usize` - Ignored queue capacity.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-sized bridge stub.
    #[must_use]
    pub const fn start_with_capacity(_addr: &str, _capacity: usize) -> Self {
        Self
    }

    /// Zero-cost no-op hook attachment in release builds.
    ///
    /// # Arguments
    ///
    /// - `Self` - Bridge stub.
    /// - `AiAppHooks` - Ignored hooks.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-sized bridge stub.
    #[must_use]
    pub fn with_hooks(self, _hooks: AiAppHooks) -> Self {
        self
    }

    /// Zero-cost no-op lazy hook builder in default production and WebAssembly builds (never evaluates `build`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Bridge stub.
    /// - `F` - Ignored lazy hook builder closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-sized bridge stub.
    #[must_use]
    pub fn with_hooks_builder<F>(self, _build: F) -> Self
    where
        F: FnOnce() -> AiAppHooks,
    {
        self
    }

    /// Zero-cost no-op read-only default setter in release builds.
    ///
    /// # Arguments
    ///
    /// - `Self` - Bridge stub.
    /// - `bool` - Ignored flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-sized bridge stub.
    #[must_use]
    pub const fn with_read_only_default(self, _read_only: bool) -> Self {
        self
    }

    /// Zero-cost no-op app scope setter in release builds.
    ///
    /// # Arguments
    ///
    /// - `Self` - Bridge stub.
    /// - `&str` - Ignored scope.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-sized bridge stub.
    #[must_use]
    pub const fn with_app_scope(self, _scope: &str) -> Self {
        self
    }

    /// Zero-cost no-op clock setter in release builds.
    ///
    /// # Arguments
    ///
    /// - `Self` - Bridge stub.
    /// - `Arc<AtomicU64>` - Ignored clock.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero-sized bridge stub.
    #[must_use]
    pub fn with_session_clock(self, _clock_ms: Arc<AtomicU64>) -> Self {
        self
    }

    /// Zero-cost no-op session issuer in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub.
    /// - `&str` - Session ID.
    /// - `&str` - Token.
    /// - `DevBridgeCapability` - Capability tier.
    /// - `u64` - TTL in milliseconds.
    ///
    /// # Returns
    ///
    /// - `DevBridgeSession` - Revoked stub session.
    #[must_use]
    pub fn issue_session(
        &self,
        session_id: &str,
        token: &str,
        capability: DevBridgeCapability,
        _ttl_ms: u64,
    ) -> DevBridgeSession {
        DevBridgeSession::new(
            session_id.to_string(),
            token.to_string(),
            capability,
            String::new(),
            0,
            true,
        )
    }

    /// Zero-cost no-op session revoker in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub.
    /// - `&str` - Ignored token.
    ///
    /// # Returns
    ///
    /// - `bool` - Always `false`.
    #[must_use]
    pub const fn revoke_session(&self, _token: &str) -> bool {
        false
    }

    /// Zero-cost no-op observation publisher in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub.
    /// - `&App` - Ignored application.
    /// - `bool` - Ignored layout flag.
    ///
    /// # Returns
    ///
    /// - `u64` - Always `0`.
    #[must_use]
    pub const fn publish_observation(&self, _app: &App, _include_layout_tree: bool) -> u64 {
        0
    }

    /// Zero-cost no-op observation reader in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub.
    ///
    /// # Returns
    ///
    /// - `Option<AiObservationFrame>` - Always `None`.
    #[must_use]
    pub const fn consume_observation(&self) -> Option<AiObservationFrame> {
        None
    }

    /// Zero-cost no-op compact observation reader in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub.
    /// - `Option<u64>` - Ignored baseline sequence.
    /// - `usize` - Ignored max node limit.
    /// - `bool` - Ignored ref-inclusion flag.
    ///
    /// # Returns
    ///
    /// - `Option<AiCompactSnapshot>` - Always `None`.
    #[must_use]
    pub const fn consume_compact_observation(
        &self,
        _diff_since_seq: Option<u64>,
        _max_nodes: usize,
        _include_refs: bool,
    ) -> Option<AiCompactSnapshot> {
        None
    }

    /// Always returns `None` in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Always `None`.
    #[must_use]
    pub const fn bound_address(&self) -> Option<&str> {
        None
    }

    /// Always returns `0` in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Always `0`.
    #[must_use]
    pub const fn requests_served(&self) -> u64 {
        0
    }

    /// Always returns `0` in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Always `0`.
    #[must_use]
    pub const fn backpressure_rejected(&self) -> u64 {
        0
    }

    /// Always returns `0` in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Always `0`.
    #[must_use]
    pub const fn auth_rejected(&self) -> u64 {
        0
    }

    /// Always returns `0` in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Always `0`.
    #[must_use]
    pub const fn dropped_observations(&self) -> u64 {
        0
    }

    /// Always returns `0` in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Always `0`.
    #[must_use]
    pub const fn observation_seq(&self) -> u64 {
        0
    }

    /// Always returns `0` in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bridge stub reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0`.
    #[must_use]
    pub const fn queue_capacity(&self) -> usize {
        0
    }

    /// Zero-cost no-op budgeted poll in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge stub.
    /// - `&mut App` - Ignored application reference.
    /// - `u64` - Ignored microsecond budget.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0`.
    pub fn poll_budgeted(&mut self, _app: &mut App, _budget_us: u64) -> usize {
        0
    }

    /// Zero-cost no-op poll in release builds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bridge stub.
    /// - `&mut App` - Ignored application reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Always `0`.
    pub fn poll(&mut self, _app: &mut App) -> usize {
        0
    }
}
