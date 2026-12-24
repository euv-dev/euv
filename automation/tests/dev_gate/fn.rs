use super::*;

fn loopback_host(addr: &str) -> String {
    let port: &str = addr
        .rsplit_once(':')
        .map(|(_, value): (&str, &str)| value)
        .unwrap_or(addr);
    format!("localhost:{port}")
}

fn http_request(addr: &str, method: &str, path: &str, origin: Option<&str>, body: &str) -> Vec<u8> {
    http_request_for_host(&loopback_host(addr), method, path, origin, body)
}

fn http_request_for_host(
    host: &str,
    method: &str,
    path: &str,
    origin: Option<&str>,
    body: &str,
) -> Vec<u8> {
    let origin_line: String =
        origin.map_or_else(String::new, |value: &str| format!("Origin: {value}\r\n"));
    format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\n{origin_line}Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len(),
    )
    .into_bytes()
}

fn response_header<'a>(response: &'a str, name: &str) -> Option<&'a str> {
    response.split("\r\n").skip(1).find_map(|line: &str| {
        line.split_once(':').and_then(|(key, value): (&str, &str)| {
            key.eq_ignore_ascii_case(name).then_some(value.trim())
        })
    })
}

fn send_http_and_poll(
    addr: &str,
    request_bytes: Vec<u8>,
    bridge: &mut DevAutomationBridge,
    app: &mut App,
) -> String {
    let target: String = addr.to_string();
    let done: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let done_bg: Arc<AtomicBool> = Arc::clone(&done);
    let client_handle: JoinHandle<String> = thread::spawn(move || {
        let mut client: TcpStream = TcpStream::connect(&target).unwrap();
        client
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        client.write_all(&request_bytes).unwrap();
        let mut response: String = String::new();
        let _: usize = client.read_to_string(&mut response).unwrap();
        done_bg.store(true, Ordering::Release);
        response
    });
    let deadline: Instant = Instant::now() + Duration::from_secs(3);
    while !done.load(Ordering::Acquire) && Instant::now() < deadline {
        let _: usize = bridge.poll_budgeted(app, 2_000);
        sleep(Duration::from_micros(200));
    }
    client_handle.join().unwrap()
}

#[test]
fn verify_http_options_parse_query_and_body_with_query_precedence() {
    let query_request: AiSchemaRequest = crate::dev_gate::parse_verify_protocol_http_request(
        "suite=ui&viewports=true&fail_fast=true",
        "",
    );
    match query_request {
        AiSchemaRequest::VerifyProtocol {
            suite,
            fail_fast,
            multi_viewport,
        } => {
            assert_eq!(suite, VerifySuiteFilter::Ui);
            assert!(fail_fast);
            assert!(multi_viewport);
        }
        other => panic!("expected VerifyProtocol, got {other:?}"),
    }
    let body_request: AiSchemaRequest = crate::dev_gate::parse_verify_protocol_http_request(
        "suite=visual&viewports=false&fail_fast=false",
        r#"{"suite":"perf","viewports":true,"fail_fast":true}"#,
    );
    match body_request {
        AiSchemaRequest::VerifyProtocol {
            suite,
            fail_fast,
            multi_viewport,
        } => {
            assert_eq!(suite, VerifySuiteFilter::Visual);
            assert!(!fail_fast);
            assert!(!multi_viewport);
        }
        other => panic!("expected VerifyProtocol, got {other:?}"),
    }
}

#[test]
fn dev_bridge_rejects_evil_origin_for_read_action_and_preflight() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    let action_body: &str = r#"{"kind":"SetFpsLimit","fps":60}"#;
    let requests: Vec<(Vec<u8>, &str)> = vec![
        (
            http_request(&addr, "GET", "/schema", Some("https://evil.example"), ""),
            "GET /schema",
        ),
        (
            http_request(
                &addr,
                "POST",
                "/ai/action",
                Some("https://evil.example"),
                action_body,
            ),
            "POST /ai/action",
        ),
        (
            http_request(
                &addr,
                "OPTIONS",
                "/ai/action",
                Some("https://evil.example"),
                "",
            ),
            "OPTIONS /ai/action",
        ),
    ];
    for (request_bytes, endpoint) in requests {
        let response: String = send_http_and_poll(&addr, request_bytes, &mut bridge, &mut app);
        assert!(
            response.starts_with("HTTP/1.1 403 Forbidden"),
            "{endpoint}: {response}"
        );
        assert!(
            response.contains("ORIGIN_FORBIDDEN"),
            "{endpoint}: {response}"
        );
        assert_eq!(
            response_header(&response, "Access-Control-Allow-Origin"),
            None
        );
    }
    assert_eq!(app.fps_limit(), None);
}

#[test]
fn dev_bridge_rejects_non_loopback_and_malformed_host_headers() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    let hosts: [&str; 6] = [
        "evil.example",
        "localhost.evil.example",
        "127.0.0.1.evil.example",
        "[::2]",
        "localhost:notaport",
        "evil.example:4174",
    ];
    for host in hosts {
        let response: String = send_http_and_poll(
            &addr,
            http_request_for_host(host, "GET", "/ai/health", None, ""),
            &mut bridge,
            &mut app,
        );
        assert!(
            response.starts_with("HTTP/1.1 403 Forbidden"),
            "{host}: {response}"
        );
        assert!(response.contains("HOST_FORBIDDEN"), "{host}: {response}");
        assert_eq!(
            response_header(&response, "Access-Control-Allow-Origin"),
            None
        );
    }
    let action_body: &str = r#"{"kind":"SetFpsLimit","fps":60}"#;
    let action_response: String = send_http_and_poll(
        &addr,
        http_request_for_host("evil.example", "POST", "/ai/action", None, action_body),
        &mut bridge,
        &mut app,
    );
    assert!(action_response.starts_with("HTTP/1.1 403 Forbidden"));
    assert!(action_response.contains("HOST_FORBIDDEN"));
    let missing_host: String = send_http_and_poll(
        &addr,
        b"GET /ai/health HTTP/1.1\r\n\r\n".to_vec(),
        &mut bridge,
        &mut app,
    );
    assert!(missing_host.starts_with("HTTP/1.1 403 Forbidden"));
    assert!(missing_host.contains("HOST_FORBIDDEN"));
    assert_eq!(app.fps_limit(), None);
}

#[test]
fn dev_bridge_preserves_no_origin_loopback_read_action_and_preflight() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    let read_response: String = send_http_and_poll(
        &addr,
        http_request_for_host(&addr, "GET", "/ai/health", None, ""),
        &mut bridge,
        &mut app,
    );
    assert!(read_response.starts_with("HTTP/1.1 200 OK"));
    assert_eq!(
        response_header(&read_response, "Access-Control-Allow-Origin"),
        None
    );
    assert_eq!(response_header(&read_response, "Vary"), Some("Origin"));
    let action_body: &str = r#"{"kind":"SetFpsLimit","fps":60}"#;
    let action_response: String = send_http_and_poll(
        &addr,
        http_request_for_host(&addr, "POST", "/ai/action", None, action_body),
        &mut bridge,
        &mut app,
    );
    assert!(action_response.starts_with("HTTP/1.1 200 OK"));
    assert!(action_response.contains(r#""ok":true"#));
    assert_eq!(
        response_header(&action_response, "Access-Control-Allow-Origin"),
        None
    );
    assert_eq!(app.fps_limit(), Some(60));
    let options_response: String = send_http_and_poll(
        &addr,
        http_request_for_host(&addr, "OPTIONS", "/ai/action", None, ""),
        &mut bridge,
        &mut app,
    );
    assert!(options_response.starts_with("HTTP/1.1 204 No Content"));
    assert_eq!(
        response_header(&options_response, "Access-Control-Allow-Origin"),
        None
    );
}

#[test]
fn dev_bridge_reflects_only_allowlisted_loopback_origins() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    let port: &str = addr
        .rsplit_once(':')
        .map(|(_, value): (&str, &str)| value)
        .unwrap_or(&addr);
    let origins: [String; 3] = [
        format!("http://localhost:{port}"),
        format!("http://127.0.0.1:{port}"),
        format!("http://[::1]:{port}"),
    ];
    for origin in &origins {
        let read_response: String = send_http_and_poll(
            &addr,
            http_request(&addr, "GET", "/schema", Some(origin), ""),
            &mut bridge,
            &mut app,
        );
        assert!(read_response.starts_with("HTTP/1.1 200 OK"));
        assert_eq!(
            response_header(&read_response, "Access-Control-Allow-Origin"),
            Some(origin.as_str())
        );
        assert_eq!(response_header(&read_response, "Vary"), Some("Origin"));
        let options_response: String = send_http_and_poll(
            &addr,
            http_request(&addr, "OPTIONS", "/ai/action", Some(origin), ""),
            &mut bridge,
            &mut app,
        );
        assert!(options_response.starts_with("HTTP/1.1 204 No Content"));
        assert_eq!(
            response_header(&options_response, "Access-Control-Allow-Origin"),
            Some(origin.as_str())
        );
    }
    let action_origin: String = format!("https://127.0.0.1:{port}");
    let action_body: &str = r#"{"kind":"SetFpsLimit","fps":30}"#;
    let action_response: String = send_http_and_poll(
        &addr,
        http_request(
            &addr,
            "POST",
            "/ai/action",
            Some(&action_origin),
            action_body,
        ),
        &mut bridge,
        &mut app,
    );
    assert!(action_response.starts_with("HTTP/1.1 200 OK"));
    assert_eq!(
        response_header(&action_response, "Access-Control-Allow-Origin"),
        Some(action_origin.as_str())
    );
    assert_eq!(app.fps_limit(), Some(30));
}

#[test]
fn dev_bridge_rejects_origin_allowlist_bypass_attempts() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    let origins: [&str; 10] = [
        "https://localhost.evil.example",
        "https://evil.example/localhost",
        "https://evil@localhost",
        "https://localhost:443/path",
        "null",
        "",
        "https://127.0.0.1.evil.example",
        "https://[::2]",
        "https://localhost:99999",
        "https://localhost:443, https://evil.example",
    ];
    for origin in origins {
        let response: String = send_http_and_poll(
            &addr,
            http_request(&addr, "GET", "/ai/health", Some(origin), ""),
            &mut bridge,
            &mut app,
        );
        assert!(
            response.starts_with("HTTP/1.1 403 Forbidden"),
            "{origin}: {response}"
        );
        assert!(
            response.contains("ORIGIN_FORBIDDEN"),
            "{origin}: {response}"
        );
        assert_eq!(
            response_header(&response, "Access-Control-Allow-Origin"),
            None
        );
    }
}

#[test]
fn dev_bridge_rejects_duplicate_host_and_origin_headers() {
    ReactiveRuntime::reset();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    let duplicate_host: String = send_http_and_poll(
        &addr,
        b"GET /ai/health HTTP/1.1\r\nHost: localhost\r\nHost: localhost\r\n\r\n".to_vec(),
        &mut bridge,
        &mut app,
    );
    assert!(duplicate_host.starts_with("HTTP/1.1 403 Forbidden"));
    assert!(duplicate_host.contains("HOST_FORBIDDEN"));
    let duplicate_origin: String = send_http_and_poll(
        &addr,
        b"GET /ai/health HTTP/1.1\r\nHost: localhost\r\nOrigin: http://localhost\r\nOrigin: http://localhost\r\n\r\n".to_vec(),
        &mut bridge,
        &mut app,
    );
    assert!(duplicate_origin.starts_with("HTTP/1.1 403 Forbidden"));
    assert!(duplicate_origin.contains("ORIGIN_FORBIDDEN"));
    assert_eq!(
        response_header(&duplicate_origin, "Access-Control-Allow-Origin"),
        None
    );
}

#[test]
fn dev_bridge_dynamic_ui_telemetry_endpoint() {
    ReactiveRuntime::reset();
    AiDynamicSpec::reset_telemetry();
    let mut app: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let mut bridge: DevAutomationBridge = DevAutomationBridge::start("127.0.0.1:0");
    let addr: String = bridge.bound_address().unwrap().to_string();
    let ok_resp: String = send_http_and_poll(
        &addr,
        b"GET /euv/dynamic-ui-telemetry HTTP/1.1\r\nHost: localhost\r\n\r\n".to_vec(),
        &mut bridge,
        &mut app,
    );
    assert!(ok_resp.starts_with("HTTP/1.1 200 OK"));
    assert!(ok_resp.contains("total_executions"));
    assert!(ok_resp.contains("policy_denials"));
    assert!(ok_resp.contains("peak_heap_bytes"));
    let denied_resp: String = send_http_and_poll(
        &addr,
        b"GET /euv/dynamic-ui-telemetry HTTP/1.1\r\nHost: evil.example\r\n\r\n".to_vec(),
        &mut bridge,
        &mut app,
    );
    assert!(denied_resp.starts_with("HTTP/1.1 403 Forbidden"));
}
