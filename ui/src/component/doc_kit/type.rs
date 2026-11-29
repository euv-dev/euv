use super::*;

/// Shared string callback type used by documentation navigation, TOC, and pager components.
pub type DocKitStrCallback = Rc<dyn Fn(&str)>;

/// Reactive header node handle bundle for a collapsible `EuvDocSectionNav` section group.
pub(crate) type DocSectionHeaderEntry = (NodeId, NodeId, NodeId, NodeId, Signal<bool>, Vec<String>);
