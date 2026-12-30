pub(crate) const COMPLETION_SUBCOMMANDS: &str =
    "run dev update docs build check fmt doctor new targets clean completions inspect";
pub(crate) const COMPLETION_UPDATE_ACTIONS: &str =
    "serve stage publish rollback status push watch init keygen build dev verify diff gc";
pub(crate) const COMPLETION_DOCS_ACTIONS: &str = "build dev";
pub(crate) const COMPLETION_TEMPLATES: &str = "app web dynamic-widget docs";
pub(crate) const COMPLETION_SHELLS: &str = "bash zsh fish powershell";
pub(crate) const COMPLETION_RENDER_MODES: &str = "auto software hardware hybrid";
pub(crate) const COMPLETION_TARGETS: &str = "web android ios ios-sim ipad ipad-sim macos windows linux tui cli wearos watchos harmony-wearable vela vivo-watch oppo-watch garmin zeppos wearable harmony harmony-pc wechat alipay douyin baidu qq kuaishou jd xhs dingtalk feishu taobao meituan harmony-atomic quickapp quickapp-alliance quickapp-huawei desktop mobile apple terminal harmony-all wearables miniapps quickapps native all";
pub(crate) const COMPLETION_BUILD_FLAGS: &str = "--target --all --list-targets --package --out-dir --out-file --archive --base --skip-unavailable --parallel --jobs --manifest --verify --raw-wasm --skip-wasm-opt --theme-variants --no-launch --install --smoke --include-cli --version --abi --features --device --icon --form-factor --render --release --plan --json";
pub(crate) const COMPLETION_DEV_FLAGS: &str = "--target --render --release --path --out --title --base --wasm --static-html --locale --package --host --port --poll-ms --once --ota --hot-ota --watch-ota --coop-coep --project --channel --signing-key --debounce-ms --plan --json";
pub(crate) const COMPLETION_CHECK_FLAGS: &str =
    "--all-targets --target --deny-warnings --package --plan --json";
pub(crate) const COMPLETION_DOCTOR_FLAGS: &str = "--fix --targets --json";
pub(crate) const COMPLETION_NEW_FLAGS: &str = "--path --template --bundle-id --json";
pub(crate) const COMPLETION_CLEAN_FLAGS: &str = "--all --path --dry-run --json";
pub(crate) const COMPLETION_INSPECT_FLAGS: &str = "--url --dist --anomalies --json";
