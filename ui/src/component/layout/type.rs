use super::*;

/// Click callback invoked when the `EuvAppShell` top-left brand emblem or title is clicked.
pub(crate) type ShellBrandClickHandler = Rc<dyn Fn(&Event)>;
/// Click callback invoked when an interactive `EuvAppShell` top-bar breadcrumb segment is clicked.
pub(crate) type ShellBreadcrumbClickHandler = Rc<dyn Fn(&str)>;
/// Structural layout input key distinguishing geometry-changing shell updates from chrome-only scroll auto-hide toggles.
pub(crate) type ShellStructuralLayoutKey = (
    Breakpoint,
    u32,
    u32,
    u32,
    u32,
    u32,
    u32,
    bool,
    bool,
    bool,
    bool,
    bool,
);
