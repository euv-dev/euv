use super::*;

/// Compact zero-allocation initialization patch applied to a newly mounted `view!` primitive node under a single scene lock.
#[derive(Data, Default)]
pub struct NodeInitPatch {
    #[get(skip)]
    pub(crate) focusable: Option<bool>,
    #[get(skip)]
    pub(crate) on_click: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_change: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_scroll: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_pointer_down: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_pointer_move: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_pointer_up: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_pointer_enter: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_pointer_leave: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_key_down: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_focus: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) on_blur: Option<UiEventHandler>,
    #[get(skip)]
    pub(crate) a11y: Option<A11yProps>,
}
