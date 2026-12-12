/// Page title for the `/ai-studio` showcase route.
pub(crate) const AI_STUDIO_TITLE: &str = "Streaming Markdown & AI Studio";
/// Page subtitle for `/ai-studio`.
pub(crate) const AI_STUDIO_SUBTITLE: &str = "O(Delta) incremental streaming Markdown with live syntax healing, LaTeX math, Mermaid diagrams, AI chat, diff viewer, JSON tree, and 10,000-row virtual logs.";
/// Page eyebrow label for `/ai-studio`.
pub(crate) const AI_STUDIO_EYEBROW: &str = "AI & DEVELOPER SUITE";
/// Page badge text for `/ai-studio`.
pub(crate) const AI_STUDIO_BADGE: &str = "O(Delta) Stream";
/// Section title for live streaming Markdown.
pub(crate) const AI_SEC_STREAM_TITLE: &str = "Live Streaming Markdown Engine";
/// Section subtitle for live streaming Markdown.
pub(crate) const AI_SEC_STREAM_SUB: &str = "Heals unclosed <think> blocks, code fences, GFM pipe tables, LaTeX math, and Mermaid diagrams with immutable prefix block IDs and interactive [1] citations.";
/// Button label advancing the streaming demo by 24 tokens.
pub(crate) const AI_BTN_STEP_STREAM: &str = "Stream +24 Tokens";
/// Button label completing the full streaming document immediately.
pub(crate) const AI_BTN_COMPLETE_STREAM: &str = "Complete Stream";
/// Button label resetting the streaming demo back to partial healed state.
pub(crate) const AI_BTN_RESET_STREAM: &str = "Partial Healed Preview";
/// Badge label displayed on the streaming toolbar.
pub(crate) const AI_STREAM_BADGE_READY: &str = "Zero-Flicker Prefix Freeze";
/// Section title for AI Chat studio.
pub(crate) const AI_SEC_CHAT_TITLE: &str = "AI Chat Thread, Message & Composer";
/// Section subtitle for AI Chat studio.
pub(crate) const AI_SEC_CHAT_SUB: &str = "Multi-turn thread with tool-call pills, file attachments, citation popovers, standalone message spotlight, and model-switching composer.";
/// Chat composer placeholder hint.
pub(crate) const AI_CHAT_PLACEHOLDER: &str =
    "Ask about euv v0.58.0 streaming Markdown, ray tracing, or fluid kits...";
/// Empty thread headline text.
pub(crate) const AI_CHAT_EMPTY_TITLE: &str = "Start a conversation";
/// Empty thread subtitle text.
pub(crate) const AI_CHAT_EMPTY_SUB: &str = "Send a message below to append a live turn.";
/// Section title for Developer Tools (Toolbar, Diff, JSON Tree, Log Viewer).
pub(crate) const AI_SEC_DEV_TITLE: &str = "Developer Productivity Suite";
/// Section subtitle for Developer Tools.
pub(crate) const AI_SEC_DEV_SUB: &str = "Rich-text formatting toolbar, word-level unified/side-by-side diff viewer, collapsible JSON inspector, and 10,000-row windowed log console.";
/// Diff viewer old revision title.
pub(crate) const AI_DIFF_OLD_TITLE: &str = "v0.55.0 · settings/fn.rs";
/// Diff viewer new revision title.
pub(crate) const AI_DIFF_NEW_TITLE: &str = "v0.58.0 · settings/fn.rs";
/// JSON tree inspector title.
pub(crate) const AI_JSON_TITLE: &str = "Runtime Telemetry Snapshot";
/// Virtual log viewer title.
pub(crate) const AI_LOG_TITLE: &str = "10,000-Row Virtualized Engine Log Console";
/// Initial partial character offset showing live healing of unclosed `<think>`, fence, and table.
pub(crate) const AI_STREAM_PARTIAL_CHARS: usize = 310;
/// Number of characters streamed per interactive step click.
pub(crate) const AI_STREAM_STEP_CHARS: usize = 160;
/// Total synthetic structured log entries backing the virtualized `EuvLogViewer`.
pub(crate) const AI_LOG_ENTRY_COUNT: usize = 10_000;
/// Initial rich-text toolbar action readout text.
pub(crate) const AI_TOOLBAR_STATUS_INIT: &str =
    "Active formats: Bold, Code · Click any toolbar action";
/// Model option 1 for `EuvChatComposer`.
pub(crate) const AI_MODEL_REASONER: &str = "Euv-Reasoner-v3";
/// Model option 2 for `EuvChatComposer`.
pub(crate) const AI_MODEL_CODER: &str = "Euv-Code-v2";
/// Model option 3 for `EuvChatComposer`.
pub(crate) const AI_MODEL_FAST: &str = "Euv-Fast-Lite";
/// Chat message 1 ID.
pub(crate) const AI_MSG_ID_1: &str = "msg-user-1";
/// Chat message 2 ID.
pub(crate) const AI_MSG_ID_2: &str = "msg-asst-1";
/// Standalone spotlight message ID.
pub(crate) const AI_MSG_ID_SPOTLIGHT: &str = "msg-spotlight-1";
/// User display name in chat thread.
pub(crate) const AI_AUTHOR_USER: &str = "Engineer";
/// Assistant display name in chat thread.
pub(crate) const AI_AUTHOR_ASSISTANT: &str = "Euv Architect";
/// Timestamp for turn 1.
pub(crate) const AI_TS_1: &str = "14:20";
/// Timestamp for turn 2.
pub(crate) const AI_TS_2: &str = "14:21";
/// User prompt text for initial thread turn.
pub(crate) const AI_MSG_USER_TEXT: &str =
    "Summarize how `euv-ui` streams Markdown with zero layout jitter and list key v0.58.0 metrics.";
/// Assistant response text for initial thread turn.
pub(crate) const AI_MSG_ASST_TEXT: &str = "The incremental engine freezes committed block IDs and heals only the live tail [1].\n\n- **Parser**: O(Delta) chunk state machine\n- **Math**: Native vector `EuvMathCanvas` boxes\n- **Logs**: 10,000 virtualized rows at O(viewport) cost [2]";
/// Standalone `EuvChatMessage` spotlight content.
pub(crate) const AI_MSG_SPOTLIGHT_TEXT: &str = "**Standalone `EuvChatMessage` Card** — embeds `EuvStreamingMarkdown`, tool-call status pills, attachment chips, and citation badges in a single composable widget [1].";
/// Tool call 1 ID.
pub(crate) const AI_TOOL_ID_1: &str = "tool-audit-1";
/// Tool call 1 name.
pub(crate) const AI_TOOL_NAME_1: &str = "ui_anomaly_auditor";
/// Tool call 1 summary.
pub(crate) const AI_TOOL_SUMMARY_1: &str = "108/108 routes · 0 errors · WCAG AA >= 4.5:1";
/// Attachment filename.
pub(crate) const AI_ATTACH_NAME: &str = "v056_streaming_plan.rs";
/// Attachment MIME type.
pub(crate) const AI_ATTACH_MIME: &str = "text/rust";
/// Attachment size label.
pub(crate) const AI_ATTACH_SIZE: &str = "18 KB";
/// Citation 1 title.
pub(crate) const AI_CITE_1_TITLE: &str = "Euv Streaming Markdown Engine";
/// Citation 1 URL.
pub(crate) const AI_CITE_1_URL: &str =
    "https://github.com/euv-dev/euv/tree/master/ui/src/component/streaming_md";
/// Citation 1 snippet.
pub(crate) const AI_CITE_1_SNIPPET: &str = "Freezes monotonic block IDs for committed paragraphs, tables, math, and diagrams while healing incomplete tails.";
/// Citation 2 title.
pub(crate) const AI_CITE_2_TITLE: &str = "Euv Virtualized AI/Dev Widgets";
/// Citation 2 URL.
pub(crate) const AI_CITE_2_URL: &str =
    "https://github.com/euv-dev/euv/tree/master/ui/src/component/ai_dev";
/// Citation 2 snippet.
pub(crate) const AI_CITE_2_SNIPPET: &str = "Windowed 10k-row EuvLogViewer, word-level EuvDiffViewer, EuvJsonTree, and EuvChatThread across 34 themes.";
/// Full rich streaming Markdown demo payload covering `<think>`, GFM table, code fence, LaTeX math, Mermaid, `<details>`, inline HTML/highlights, live HTML preview, and citations.
pub(crate) const AI_STREAM_FULL_MARKDOWN: &str = "<think>\nAnalyzing incremental parser invariants: freeze committed block IDs, heal unclosed code fences, pipe tables, LaTeX display math, <details> blocks, and Mermaid/HTML previews without reflowing prior nodes.\n</think>\n\n### Zero-Flicker ==Streaming== Architecture [1]\n\nEuv streams tokens with **O(Delta) in-place tail patching**, <kbd>Cmd</kbd>+<kbd>K</kbd> shortcuts, H<sub>2</sub>O / x<sup>2</sup> typography, and native vector math:\n\n$$\\int_0^\\infty e^{-x^2}\\,dx = \\frac{\\sqrt{\\pi}}{2}$$\n\n| Subsystem | Complexity | Allocation |\n| :--- | :--- | :--- |\n| Syntax Healer | O(tail) | Bounded |\n| Prefix Mount | O(1) append | Frozen IDs |\n| Log Viewer | O(viewport) | 10,000 rows [2] |\n\n<details open>\n<summary>Streaming Engine Fast Paths</summary>\nCommitted blocks never re-layout on tail token arrival, and plain-text tails mutate in-place with zero node churn.\n</details>\n\n```rust\nlet delta: StreamingParseDelta = parser.push_chunk(token_chunk);\nassert_eq!(delta.get_committed_total(), prev_total + delta.get_newly_committed_count());\n```\n\n```html\n<div style=\"padding: 8px; border: 1px solid #3b82f6; border-radius: 6px;\"><strong>Native Zero-WebView HTML Preview</strong><p>Renders <em>styled HTML5</em> with <mark>theme-safe contrast</mark> and live progress:</p><progress value=\"92\" max=\"100\"></progress></div>\n```\n\n```mermaid\nflowchart LR\n  TokenStream --> SyntaxHealer --> IncrementalParser --> FrozenPrefix\n```\n\n> [!TIP]\n> Click any `[1]` or `[2]` badge above to inspect its source citation popover.\n";
/// Original Rust snippet for `EuvDiffViewer`.
pub(crate) const AI_DIFF_OLD_SNIPPET: &str = "fn mount_theme_picker(scheme: Signal<DesignScheme>, tokens: ThemeTokens) -> NodeId {\n    let open: Signal<bool> = Signal::new(false);\n    let mut rows: Vec<NodeId> = Vec::with_capacity(17);\n    for item in DesignScheme::all() {\n        rows.push(build_manual_option_row(item, scheme, open, tokens));\n    }\n    mount_hand_rolled_dropdown(rows, open, tokens)\n}";
/// Updated Rust snippet for `EuvDiffViewer`.
pub(crate) const AI_DIFF_NEW_SNIPPET: &str = "fn mount_theme_picker(scheme: Signal<DesignScheme>, tokens: ThemeTokens) -> NodeId {\n    let open: Signal<bool> = Signal::new(false);\n    let selected: Signal<String> = sync_scheme_signal(scheme);\n    let options: Vec<EuvRichSelectOption> = build_scheme_rich_options();\n    EuvRichSelect::new(options, selected, open, tokens)\n        .max_menu_height(260.0)\n        .mount()\n}";
/// Structured JSON payload displayed in `EuvJsonTree`.
pub(crate) const AI_JSON_SAMPLE: &str = r#"{"release":"0.58.0","architecture":{"webView":false,"vdom":false,"themes":34},"engines":{"raytrace":{"integrators":["PathTrace","Whitted","RTAO","Hybrid"],"denoiser":"SVGF"},"fluid":{"solvers":["Ocean3D","SPH","MAC2D","MAC3D"]},"algorithms":["AStar","JPS","FlowField","ORCA","WFC","Boids","IK","GJK_EPA","VerletCloth"]},"qa":{"anomalyErrors":0,"wcagAaMin":4.5}}"#;
/// Log source 1.
pub(crate) const AI_LOG_SRC_RT: &str = "euv::raytrace";
/// Log source 2.
pub(crate) const AI_LOG_SRC_FLUID: &str = "euv::fluid_kit";
/// Log source 3.
pub(crate) const AI_LOG_SRC_UI: &str = "euv::streaming_md";
/// Log source 4.
pub(crate) const AI_LOG_SRC_ALGO: &str = "euv::algorithms";
/// Auto-reply assistant prefix when sending a new chat message.
pub(crate) const AI_AUTO_REPLY_PREFIX: &str = "Received prompt in zero-WebView native Rust UI: ";
/// Description label for toolbar telemetry.
pub(crate) const AI_DESC_TOOLBAR_KEY: &str = "Toolbar Status";
/// Description label for stream telemetry.
pub(crate) const AI_DESC_STREAM_KEY: &str = "Stream Progress";
/// Description label for citation telemetry.
pub(crate) const AI_DESC_CITE_KEY: &str = "Last Citation";
/// Initial last citation value.
pub(crate) const AI_DESC_CITE_INIT: &str = "Click [1] or [2] inside Markdown";
