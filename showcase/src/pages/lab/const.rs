pub(crate) const LAB_TITLE: &str = "Architecture & Cases";
pub(crate) const LAB_SUBTITLE: &str = "Persistent navigation tabs, frame telemetry, scroll and event isolation, RTL layout, and real-world composition recipes.";
pub(crate) const LAB_ARCH_TITLE: &str = "Architecture Case Study";
pub(crate) const LAB_ARCH_SUB: &str = "Reactive EuvNavigationMenu tabs persisted across frozen route switches with uniform SPACE_MD spacing.";
pub(crate) const LAB_NAV_ARCH_LABEL: &str = "Architecture";
pub(crate) const LAB_NAV_ARCH_DESC: &str =
    "Arena signals + deterministic Flexbox/Grid + retained scene graph.";
pub(crate) const LAB_NAV_3D_LABEL: &str = "3D Engine";
pub(crate) const LAB_NAV_3D_DESC: &str =
    "PBR metallic-roughness + BVH ray-traced shadows/reflections + FXAA.";
pub(crate) const LAB_NAV_MEDIA_LABEL: &str = "Media Suite";
pub(crate) const LAB_NAV_MEDIA_DESC: &str =
    "Pure-Rust Image, SVG, GIF, LIVE Photo, Video, WAV Audio, PDF, HTML.";
pub(crate) const LAB_CHART_TITLE: &str = "Frame Rate Telemetry (Bar)";
pub(crate) const LAB_TRACE_TITLE: &str = "Frame Pipeline Trace (1.42ms Total)";
pub(crate) const LAB_TRACE_LAYOUT: &str = "layout.compute";
pub(crate) const LAB_TRACE_BVH: &str = "bvh.raytrace_gi";
pub(crate) const LAB_TRACE_TONEMAP: &str = "fxaa.tonemap";
pub(crate) const LAB_TRACE_BLIT: &str = "present.blit";
pub(crate) const LAB_MARKER_ZERO: &str = "Zero WebView";
pub(crate) const LAB_MARKER_FPS: &str = "120+ FPS";
pub(crate) const LAB_MARKER_FREEZE: &str = "Freeze Router";
pub(crate) const LAB_SCROLL_TITLE: &str = "Scroll Chaining & Click Bubbling";
pub(crate) const LAB_SCROLL_SUB: &str =
    "Toggle nested scroll lock and pointer event propagation isolation live.";
pub(crate) const LAB_SWITCH_SCROLL_LOCK: &str = "Lock Scroll Penetration";
pub(crate) const LAB_SWITCH_STOP_BUBBLE: &str = "Stop Click Bubbling";
pub(crate) const LAB_BTN_INNER_TARGET: &str = "Click Inner Target";
pub(crate) const LAB_RTL_TITLE: &str = "RTL Direction & Resize State";
pub(crate) const LAB_RTL_SUB: &str = "Verify bidirectional alignment and zero-rebuild state preservation across live viewport resizes.";
pub(crate) const LAB_SWITCH_RTL: &str = "RTL Direction";
pub(crate) const LAB_BTN_PRESERVE: &str = "Increment Preserved Counter";
pub(crate) const LAB_SETTINGS_TITLE: &str = "Settings Split Panel Recipe";
pub(crate) const LAB_SETTINGS_SUB: &str =
    "Draggable EuvResizable workspace combining preference toggles with a live detail pane.";
pub(crate) const LAB_SPLIT_LEFT_HEAD: &str = "Workspace Preferences";
pub(crate) const LAB_SPLIT_RIGHT_HEAD: &str = "Live Preview Pane";
pub(crate) const LAB_SPLIT_RIGHT_DESC: &str =
    "Drag the center handle to resize panes without tearing down sibling reactive state.";
pub(crate) const LAB_SWITCH_AUTOSAVE: &str = "Auto-save layout state";
pub(crate) const LAB_SWITCH_TELEMETRY: &str = "Record frame traces";
pub(crate) const LAB_THREAD_TITLE: &str = "Assistant Thread & Poll Recipe";
pub(crate) const LAB_THREAD_SUB: &str =
    "Real-world chat composition combining message bubbles, attachments, and a quick poll.";
pub(crate) const LAB_BUBBLE_BOT_AUTHOR: &str = "Euv Runtime";
pub(crate) const LAB_BUBBLE_BOT_BODY: &str =
    "All 60+ components render directly through the Rust SceneTree with zero WebView.";
pub(crate) const LAB_BUBBLE_DEV_AUTHOR: &str = "Developer";
pub(crate) const LAB_BUBBLE_DEV_BODY: &str =
    "Route freeze preserves tab state, scroll offsets, and split ratios instantaneously.";
pub(crate) const LAB_TIME_A: &str = "09:41";
pub(crate) const LAB_TIME_B: &str = "09:42";
pub(crate) const LAB_ATTACH_FILE: &str = "workspace-profile.wasm";
pub(crate) const LAB_ATTACH_META: &str = "48.2 KB · application/wasm · SHA-verified";
pub(crate) const LAB_POLL_PROMPT: &str = "Preferred native deployment pipeline?";
pub(crate) const LAB_POLL_OPT_1: &str = "Universal Native (Mobile + Desktop + Web)";
pub(crate) const LAB_POLL_OPT_2: &str = "Signed Dynamic OTA .wasm Modules";
pub(crate) const LAB_POLL_OPT_3: &str = "Embedded 3D Ray-Traced Viewport";
