use super::*;

#[test]
fn cli_parses_verify_subcommand_flags_and_executes_ui_suite() {
    let parsed: Cli = Cli::try_parse_from([
        "euv",
        "verify",
        "--suite",
        "3d",
        "--viewports",
        "--fail-fast",
        "--json",
    ])
    .unwrap();
    match parsed.get_command() {
        Commands::Verify {
            suite,
            viewports,
            fail_fast,
            json,
            ..
        } => {
            assert_eq!(*suite, VerifySuiteArg::ThreeD);
            assert!(*viewports);
            assert!(*fail_fast);
            assert!(*json);
        }
        other => panic!("expected Commands::Verify, got {other:?}"),
    }
    let prev_path: PathBuf = env::temp_dir().join("euv-cli-verify-prev-unit-test.json");
    let out_path: PathBuf = env::temp_dir().join("euv-cli-verify-unit-test.json");
    let mut prev_opts: VerifyCliOptions = VerifyCliOptions::default();
    prev_opts
        .set_suite(VerifySuiteFilter::Ui)
        .set_json_out(Some(prev_path.clone()));
    let prev_summary: String = execute_verify_command(&prev_opts).unwrap();
    assert!(prev_summary.contains("EuvVerifyProtocol v1 [PASS]"));
    let mut opts: VerifyCliOptions = VerifyCliOptions::default();
    opts.set_suite(VerifySuiteFilter::Ui)
        .set_json_out(Some(out_path.clone()))
        .set_compare(Some(prev_path.clone()))
        .set_viewports(true);
    let summary: String = execute_verify_command(&opts).unwrap();
    assert!(summary.contains("EuvVerifyProtocol v1 [PASS]"));
    assert!(summary.contains("ui_consistency"));
    assert!(summary.contains("observable_diff (prev -> curr):"));
    let written: String = fs::read_to_string(&out_path).unwrap();
    let parsed_json: Value = from_str(&written).unwrap();
    assert_eq!(parsed_json["schema_version"], "euv-verify-protocol/v1");
    assert_eq!(parsed_json["verdict"], "pass");
    assert_eq!(
        parsed_json["suites"]["ui_consistency"]["anomaly_warning_count"]["value"],
        0
    );
    let _: io::Result<()> = fs::remove_file(&prev_path);
    let _: io::Result<()> = fs::remove_file(&out_path);
}

fn ui_report_fixture() -> (VerifyProtocolReportV1, String) {
    let mut config: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = config.set_suite_filter(VerifySuiteFilter::Ui);
    let report: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&config);
    let report_json: String = to_string_pretty(&report).unwrap();
    (report, report_json)
}

fn serve_report_once(report_json: &str, base_path: &str) -> (String, JoinHandle<String>) {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address: SocketAddr = listener.local_addr().unwrap();
    let response_body: String = format!("{{\"ok\":true,\"data\":{report_json}}}");
    let response: String = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
        response_body.len()
    );
    let server: JoinHandle<String> = thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        let deadline: Instant = Instant::now() + Duration::from_secs(10);
        let (mut stream, _): (TcpStream, SocketAddr) = loop {
            match listener.accept() {
                Ok(accepted) => break accepted,
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    if Instant::now() >= deadline {
                        panic!("timed out waiting for live verify request");
                    }
                    thread::sleep(Duration::from_millis(5));
                }
                Err(err) => panic!("failed to accept live verify request: {err}"),
            }
        };
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut reader: BufReader<TcpStream> = BufReader::new(stream.try_clone().unwrap());
        let mut request_line: String = String::new();
        reader.read_line(&mut request_line).unwrap();
        loop {
            let mut header: String = String::new();
            let read: usize = reader.read_line(&mut header).unwrap();
            if read == 0 || header == "\r\n" {
                break;
            }
        }
        stream.write_all(response.as_bytes()).unwrap();
        stream.flush().unwrap();
        request_line
    });
    let url: String = format!("http://{address}{base_path}");
    (url, server)
}

#[test]
fn live_report_server_waits_for_fragmented_request_headers() {
    let (url, server): (String, JoinHandle<String>) = serve_report_once("{}", "");
    let mut client: TcpStream = TcpStream::connect(url.strip_prefix("http://").unwrap()).unwrap();
    client
        .set_read_timeout(Some(Duration::from_millis(50)))
        .unwrap();
    let line: &str = "GET /euv/verify-protocol HTTP/1.1\r\n";
    client.write_all(line.as_bytes()).unwrap();
    client.write_all(b"Host: local").unwrap();
    let mut probe: [u8; 1] = [0];
    let pending: io::Error = client.peek(&mut probe).unwrap_err();
    assert!(matches!(
        pending.kind(),
        ErrorKind::WouldBlock | ErrorKind::TimedOut
    ));
    client
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    client.write_all(b"host\r\n\r\n").unwrap();
    let mut reader: BufReader<TcpStream> = BufReader::new(client);
    let mut status: String = String::new();
    reader.read_line(&mut status).unwrap();
    assert_eq!(status, "HTTP/1.1 200 OK\r\n");
    assert_eq!(server.join().unwrap(), line);
}

#[test]
fn live_fetch_forwards_viewports_and_fail_fast_flag_combinations() {
    let (report, report_json): (VerifyProtocolReportV1, String) = ui_report_fixture();
    let cases: [(bool, bool, &str, &str); 4] = [
        (false, false, "false", "false"),
        (false, true, "false", "true"),
        (true, false, "true", "false"),
        (true, true, "true", "true"),
    ];
    for (viewports, fail_fast, expected_viewports, expected_fail_fast) in cases {
        let (url, server): (String, JoinHandle<String>) = serve_report_once(&report_json, "");
        let fetched: VerifyProtocolReportV1 =
            fetch_live_verify_report_with_flags(&url, VerifySuiteFilter::Ui, viewports, fail_fast)
                .unwrap();
        let request_line: String = server.join().unwrap();
        assert_eq!(
            request_line,
            format!(
                "GET /euv/verify-protocol?suite=ui&viewports={expected_viewports}&fail_fast={expected_fail_fast} HTTP/1.1\r\n"
            )
        );
        assert_eq!(fetched, report);
    }
}

#[test]
fn live_fetch_wrapper_defaults_viewports_and_fail_fast_to_false() {
    let (report, report_json): (VerifyProtocolReportV1, String) = ui_report_fixture();
    let (url, server): (String, JoinHandle<String>) = serve_report_once(&report_json, "");
    let fetched: VerifyProtocolReportV1 =
        Cli::fetch_live_verify_report(&url, VerifySuiteFilter::Ui).unwrap();
    let request_line: String = server.join().unwrap();
    assert_eq!(
        request_line,
        "GET /euv/verify-protocol?suite=ui&viewports=false&fail_fast=false HTTP/1.1\r\n"
    );
    assert_eq!(fetched, report);
}

#[test]
fn live_execute_verify_command_forwards_viewports_and_fail_fast() {
    let (_report, report_json): (VerifyProtocolReportV1, String) = ui_report_fixture();
    let (url, server): (String, JoinHandle<String>) = serve_report_once(&report_json, "/bridge");
    let mut options: VerifyCliOptions = VerifyCliOptions::default();
    let _: &mut VerifyCliOptions = options
        .set_suite(VerifySuiteFilter::Ui)
        .set_live_url(Some(url))
        .set_viewports(true)
        .set_fail_fast(true)
        .set_json(true);
    let output: String = execute_verify_command(&options).unwrap();
    let request_line: String = server.join().unwrap();
    assert_eq!(
        request_line,
        "GET /bridge/euv/verify-protocol?suite=ui&viewports=true&fail_fast=true HTTP/1.1\r\n"
    );
    let parsed: Value = from_str(&output).unwrap();
    let expected: Value = from_str(&report_json).unwrap();
    assert_eq!(parsed, expected);
}
