use super::*;

/// Click callback invoked when the `EuvAppShell` top-left brand emblem or title is clicked.
pub(crate) type ShellBrandClickHandler = Rc<dyn Fn(&UiEvent)>;
