/// Semantic sub-part slot identifier for targeted internal styling via `EuvPartStyles`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EuvUiPart {
    /// Outermost root element of the component.
    #[default]
    Root,
    /// Inner structural wrapper or frame container.
    Container,
    /// Top header bar or heading band.
    Header,
    /// Primary title text node.
    Title,
    /// Secondary subtitle text node.
    Subtitle,
    /// Descriptive helper or summary text node.
    Description,
    /// Main body region.
    Body,
    /// Inner content viewport or slot.
    Content,
    /// Bottom footer region.
    Footer,
    /// Control or field label text node.
    Label,
    /// Primary inline text run.
    Text,
    /// Vector or symbol icon slot.
    Icon,
    /// Leading inline slot before primary content.
    Leading,
    /// Trailing inline slot after primary content.
    Trailing,
    /// Prefix addon or adornment slot.
    Prefix,
    /// Suffix addon or adornment slot.
    Suffix,
    /// Interactive trigger control or button.
    Trigger,
    /// Editable text input node.
    Input,
    /// Placeholder text styling slot.
    Placeholder,
    /// Slider, progress, switch, or segmented track bar.
    Track,
    /// Draggable switch or slider thumb knob.
    Thumb,
    /// Progress or slider active fill bar.
    Fill,
    /// Active tab, step, or status indicator element.
    Indicator,
    /// Drag, resize, or sheet grabber handle.
    Handle,
    /// Floating overlay root layer.
    Overlay,
    /// Dimmed modal or drawer scrim backdrop.
    Backdrop,
    /// Floating panel or card container.
    Panel,
    /// Dialog box surface container.
    Dialog,
    /// Popup or dropdown menu surface.
    Menu,
    /// Floating popover surface.
    Popover,
    /// List or options container.
    List,
    /// Grouped item container.
    Group,
    /// Horizontal row container.
    Row,
    /// Table or grid data cell.
    Cell,
    /// Vertical column container.
    Column,
    /// Individual selectable or navigable item.
    Item,
    /// Active or selected item state slot.
    ActiveItem,
    /// Hovered item state override slot.
    ItemHover,
    /// Inline status or counter badge.
    Badge,
    /// Inline tag pill.
    Tag,
    /// Avatar circle or image container.
    Avatar,
    /// Dismiss or close button control.
    CloseButton,
    /// Primary action button slot.
    Action,
    /// Action buttons row or group.
    Actions,
    /// Control toolbar strip.
    Toolbar,
    /// Side navigation or inspector rail.
    Sidebar,
    /// Structural separator line.
    Separator,
    /// Content divider rule.
    Divider,
    /// Code block line number gutter.
    LineNumber,
    /// Monospace code surface or text slot.
    Code,
    /// Blockquote or callout container.
    Quote,
    /// Hyperlink text slot.
    Link,
    /// Tooltip bubble surface.
    Tooltip,
    /// Empty state placeholder container.
    Empty,
    /// Error caption or alert region.
    Error,
    /// Helper caption or hint text.
    Helper,
    /// Keyboard focus ring styling slot.
    FocusRing,
    /// Caller-defined named sub-part slot.
    Custom(&'static str),
}
