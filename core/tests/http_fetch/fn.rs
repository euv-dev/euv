use super::*;

#[cfg(not(target_arch = "wasm32"))]
fn spawn_single_http_response(
    raw_response: &'static [u8],
) -> (SocketAddr, thread::JoinHandle<String>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind http test server");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let handle: thread::JoinHandle<String> = thread::spawn(move || {
        let mut raw_req: Vec<u8> = Vec::new();
        if let Ok((mut stream, _)) = listener.accept() {
            let _: Result<(), io::Error> = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut buf: [u8; 4096] = [0u8; 4096];
            loop {
                match stream.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        raw_req.extend_from_slice(&buf[..n]);
                        if let Some(pos) = raw_req.windows(4).position(|w: &[u8]| w == b"\r\n\r\n")
                        {
                            let head: String =
                                String::from_utf8_lossy(&raw_req[..pos]).to_ascii_lowercase();
                            let expected_body: usize = head
                                .lines()
                                .find_map(|line: &str| {
                                    line.strip_prefix("content-length:")
                                        .and_then(|v: &str| v.trim().parse::<usize>().ok())
                                })
                                .unwrap_or(0);
                            if raw_req.len() >= pos + 4 + expected_body {
                                break;
                            }
                        }
                    }
                    Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
            let _: Result<(), io::Error> = stream.write_all(raw_response);
            let _: Result<(), io::Error> = stream.flush();
            let _: Result<(), io::Error> = stream.shutdown(Shutdown::Write);
        }
        String::from_utf8_lossy(&raw_req).into_owned()
    });
    (addr, handle)
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn http_fetch_url_method_header_chunked_and_curl_helpers_cover_boundaries() {
    assert!(HttpFetchClient::is_supported_method(""));
    assert!(HttpFetchClient::is_supported_method("get"));
    assert!(HttpFetchClient::is_supported_method("POST"));
    assert!(HttpFetchClient::is_supported_method("put"));
    assert!(HttpFetchClient::is_supported_method("PATCH"));
    assert!(HttpFetchClient::is_supported_method("DELETE"));
    assert!(HttpFetchClient::is_supported_method("HEAD"));
    assert!(!HttpFetchClient::is_supported_method("TRACE"));
    assert_eq!(normalize_http_fetch_method("  ").as_deref(), Ok("GET"));
    assert_eq!(normalize_http_fetch_method("post").as_deref(), Ok("POST"));
    assert!(normalize_http_fetch_method("CONNECT").is_err());
    assert!(parse_http_fetch_url("http://example.com\n/bad").is_err());
    assert!(parse_http_fetch_url("http://example.com\x7f/bad").is_err());
    assert!(parse_http_fetch_url("ftp://example.com/file").is_err());
    assert!(parse_http_fetch_url("http:///no-host").is_err());
    assert!(parse_http_fetch_url("http://user@example.com/x").is_err());
    assert!(parse_http_fetch_url("http://bad host/x").is_err());
    assert_eq!(
        parse_http_fetch_url("http://example.com"),
        Ok((false, "example.com".to_string(), "/".to_string()))
    );
    assert_eq!(
        parse_http_fetch_url("https://api.example.com?q=1#frag"),
        Ok((true, "api.example.com".to_string(), "/?q=1".to_string()))
    );
    assert_eq!(
        parse_http_fetch_url("http://127.0.0.1:8080/v1/items?a=2#top"),
        Ok((
            false,
            "127.0.0.1:8080".to_string(),
            "/v1/items?a=2".to_string()
        ))
    );
    assert_eq!(
        sanitize_http_header_token("X-Test\r\n\0Value"),
        "X-TestValue"
    );
    assert_eq!(authority_with_default_http_port("[::1]"), "[::1]:80");
    assert_eq!(authority_with_default_http_port("[::1]:8080"), "[::1]:8080");
    assert_eq!(
        authority_with_default_http_port("localhost"),
        "localhost:80"
    );
    assert_eq!(
        authority_with_default_http_port("127.0.0.1:9000"),
        "127.0.0.1:9000"
    );
    let chunked_ok: Vec<u8> =
        decode_http_fetch_chunked_body(b"5;ext=1\r\nHello\r\n6\r\n World\r\n0\r\n\r\n")
            .expect("chunked decode");
    assert_eq!(chunked_ok, b"Hello World");
    assert!(decode_http_fetch_chunked_body(b"no-crlf").is_err());
    assert!(decode_http_fetch_chunked_body(&[0xff, b'\r', b'\n']).is_err());
    assert!(decode_http_fetch_chunked_body(b"ZZ\r\nabc\r\n").is_err());
    assert!(decode_http_fetch_chunked_body(b"10\r\nshort").is_err());
    let over_hex: String = format!("{:x}\r\na\r\n", HTTP_FETCH_MAX_BODY_BYTES + 1);
    assert!(decode_http_fetch_chunked_body(over_hex.as_bytes()).is_err());
    let mut hdrs: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = hdrs.insert("X-Token\r\n".to_string(), "abc\n123".to_string());
    let _: Option<String> = hdrs.insert("\r\n".to_string(), "skip".to_string());
    let args: Vec<String> = build_curl_https_args(
        "https://example.com/data",
        "POST",
        Some("{\"k\":1}"),
        &hdrs,
        2500,
    );
    assert!(args.contains(&"X-Token: abc123".to_string()));
    assert!(args.contains(&"{\"k\":1}".to_string()));
    assert!(args.contains(&"3".to_string()));
    let parsed: HttpFetchResponse =
        parse_curl_https_output(b"{\"ok\":true}\n201").expect("parse curl ok");
    assert_eq!(parsed.get_status(), 201);
    assert_eq!(parsed.get_body(), "{\"ok\":true}");
    assert!(parse_curl_https_output(b"no-newline-status").is_err());
    assert!(parse_curl_https_output(b"body\n\xff\xfe").is_err());
    assert!(parse_curl_https_output(b"body\nnotanumber").is_err());
    let huge: Vec<u8> = vec![b'x'; HTTP_FETCH_MAX_BODY_BYTES + 32];
    assert!(parse_curl_https_output(&huge).is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn http_fetch_sync_and_async_cover_headers_chunked_head_eof_errors_and_context_poll() {
    let (addr_get, srv_get): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\n\r\nhello world");
    let mut hdrs: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = hdrs.insert("X-Custom".to_string(), "val\r\n1".to_string());
    let _: Option<String> = hdrs.insert("Host".to_string(), "ignored".to_string());
    let _: Option<String> = hdrs.insert("Connection".to_string(), "keep-alive".to_string());
    let _: Option<String> = hdrs.insert("Content-Length".to_string(), "999".to_string());
    let mut req_get: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{addr_get}/items?ok=1"), "GET".to_string());
    let _: &mut HttpFetchRequest = req_get.set_headers(hdrs).set_timeout_ms(2000);
    let resp_get: HttpFetchResponse = HttpFetchClient::execute_sync(&req_get).expect("sync get");
    assert_eq!(resp_get.get_status(), 200);
    assert_eq!(resp_get.get_body(), "hello world");
    let captured_get: String = srv_get.join().expect("join get");
    assert!(captured_get.contains("X-Custom: val1\r\n"));
    let (addr_head, srv_head): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(b"HTTP/1.1 204 No Content\r\nContent-Length: 5\r\n\r\n12345");
    let req_head: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{addr_head}/ping"), "HEAD".to_string());
    let resp_head: HttpFetchResponse = HttpFetchClient::execute_sync(&req_head).expect("sync head");
    assert_eq!(resp_head.get_status(), 204);
    assert!(resp_head.get_body().is_empty());
    let _: String = srv_head.join().expect("join head");
    let (addr_chunk, srv_chunk): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nrust\r\n0\r\n\r\n",
        );
    let req_chunk: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{addr_chunk}/chunk"), "GET".to_string());
    let resp_chunk: HttpFetchResponse =
        HttpFetchClient::execute_sync(&req_chunk).expect("sync chunked");
    assert_eq!(resp_chunk.get_body(), "rust");
    let _: String = srv_chunk.join().expect("join chunk");
    let (addr_eof, srv_eof): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(b"HTTP/1.1 200 OK\r\nX-Mode: eof\r\n\r\neof-body");
    let mut req_post: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{addr_eof}/post"), "POST".to_string());
    let _: &mut HttpFetchRequest = req_post.set_body(Some("payload".to_string()));
    let resp_eof: HttpFetchResponse = HttpFetchClient::execute_sync(&req_post).expect("sync eof");
    assert_eq!(resp_eof.get_body(), "eof-body");
    let captured_post: String = srv_eof.join().expect("join post");
    assert!(captured_post.contains("Content-Length: 7\r\n"));
    let (addr_bad, srv_bad): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(b"NOT_HTTP_RESPONSE");
    let req_bad: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{addr_bad}/bad"), "GET".to_string());
    assert!(HttpFetchClient::execute_sync(&req_bad).is_err());
    let _: String = srv_bad.join().expect("join bad");
    let (addr_bad_st, srv_bad_st): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(b"HTTP/1.1 BAD\r\n\r\n");
    let req_bad_st: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{addr_bad_st}/badst"), "GET".to_string());
    assert!(HttpFetchClient::execute_sync(&req_bad_st).is_err());
    let _: String = srv_bad_st.join().expect("join badst");
    let (addr_big_cl, srv_big_cl): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(b"HTTP/1.1 200 OK\r\nContent-Length: 99999999\r\n\r\nhi");
    let req_big_cl: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{addr_big_cl}/big"), "GET".to_string());
    assert!(HttpFetchClient::execute_sync(&req_big_cl).is_err());
    let _: String = srv_big_cl.join().expect("join big");
    let closed_listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind closed port");
    let closed_addr: SocketAddr = closed_listener.local_addr().expect("closed addr");
    drop(closed_listener);
    let refused_req: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{closed_addr}/refused"), "GET".to_string());
    assert!(HttpFetchClient::execute_sync(&refused_req).is_err());
    let bad_dns_req: HttpFetchRequest = HttpFetchRequest::new(
        "http://invalid.host.local.euv.test:80/x".to_string(),
        "GET".to_string(),
    );
    assert!(HttpFetchClient::execute_sync(&bad_dns_req).is_err());
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
    {
        let mut https_req: HttpFetchRequest =
            HttpFetchRequest::new(format!("https://{closed_addr}/offline"), "GET".to_string());
        let _: &mut HttpFetchRequest = https_req.set_timeout_ms(1000);
        assert!(HttpFetchClient::execute_sync(&https_req).is_err());
    }
    let (addr_async, srv_async): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nasync");
    let async_res: Rc<RefCell<Option<Result<HttpFetchResponse, String>>>> =
        Rc::new(RefCell::new(None));
    let async_res_cap: Rc<RefCell<Option<Result<HttpFetchResponse, String>>>> =
        Rc::clone(&async_res);
    let req_async: HttpFetchRequest =
        HttpFetchRequest::new(format!("http://{addr_async}/a"), "GET".to_string());
    HttpFetchClient::fetch_async(req_async, move |res: Result<HttpFetchResponse, String>| {
        *async_res_cap.borrow_mut() = Some(res);
    });
    assert_eq!(
        async_res
            .borrow()
            .as_ref()
            .and_then(|r: &Result<HttpFetchResponse, String>| r.as_ref().ok())
            .map(|r: &HttpFetchResponse| r.get_body().as_str()),
        Some("async")
    );
    let _: String = srv_async.join().expect("join async");
    let (addr_ctx, srv_ctx): (SocketAddr, thread::JoinHandle<String>) =
        spawn_single_http_response(b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nctx");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("create headless app");
    let ctx_ok: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let ctx_ok_c: Rc<RefCell<Option<String>>> = Rc::clone(&ctx_ok);
    let ctx_disc: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let ctx_disc_c: Rc<RefCell<Option<String>>> = Rc::clone(&ctx_disc);
    let ctx_to: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let ctx_to_c: Rc<RefCell<Option<String>>> = Rc::clone(&ctx_to);
    let (_keep_tx, keep_rx): (Sender<HttpFetchResult>, Receiver<HttpFetchResult>) = channel();
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let mut req: HttpFetchRequest =
            HttpFetchRequest::new(format!("http://{addr_ctx}/ctx"), "GET".to_string());
        let _: &mut HttpFetchRequest = req.set_timeout_ms(1500);
        HttpFetchClient::fetch_async(req, move |res: HttpFetchResult| {
            *ctx_ok_c.borrow_mut() = res.ok().map(|r: HttpFetchResponse| r.get_body().clone());
        });
        let (disc_tx, disc_rx): (Sender<HttpFetchResult>, Receiver<HttpFetchResult>) = channel();
        drop(disc_tx);
        schedule_native_http_fetch_poll(
            ctx.clone(),
            disc_rx,
            Instant::now() + Duration::from_secs(1),
            move |res: HttpFetchResult| {
                *ctx_disc_c.borrow_mut() = res.err();
            },
        );
        schedule_native_http_fetch_poll(
            ctx.clone(),
            keep_rx,
            Instant::now(),
            move |res: HttpFetchResult| {
                *ctx_to_c.borrow_mut() = res.err();
            },
        );
        ctx.view(Style::default())
    });
    for _ in 0..40 {
        let _: FrameStats = app.step_frame().expect("step http poll frame");
        if ctx_ok.borrow().is_some() && ctx_disc.borrow().is_some() && ctx_to.borrow().is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(12));
    }
    assert_eq!(ctx_ok.borrow().as_deref(), Some("ctx"));
    assert!(ctx_disc.borrow().is_some());
    assert!(ctx_to.borrow().is_some());
    let _: String = srv_ctx.join().expect("join ctx");
}
