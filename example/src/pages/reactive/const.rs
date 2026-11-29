pub(crate) const REACTIVE_TITLE: &str = "Reactivity & Single-Word Macros";
pub(crate) const REACTIVE_SUBTITLE: &str = "Glitch-free signals, computed! memos, state!, #[store], emit!/on!, watch!, var!/style!, and keyed list diffing.";
pub(crate) const REACTIVE_CARD_TITLE: &str = "Signal & computed! Memo Graph";
pub(crate) const REACTIVE_CARD_SUB: &str =
    "Fine-grained push-pull memos patch only subscribed text nodes with zero VDOM diffing.";
pub(crate) const BTN_INCREMENT: &str = "Increment (+1)";
pub(crate) const BTN_BATCH_TEN: &str = "Batch (+10)";
pub(crate) const BTN_RESET: &str = "Reset";
pub(crate) const PREFIX_COUNTER: &str = "Counter: ";
pub(crate) const PREFIX_DOUBLED: &str = "Memo (x2): ";
pub(crate) const REACTIVE_PARITY_EVEN: &str = "Even";
pub(crate) const REACTIVE_PARITY_ODD: &str = "Odd";
pub(crate) const REACTIVE_LOCAL_CARD_TITLE: &str = "state! Local State (Freeze-Preserved)";
pub(crate) const REACTIVE_LOCAL_CARD_SUB: &str =
    "Component-local state! signals survive route switches under PageRetention::Freeze.";
pub(crate) const REACTIVE_LOCAL_DEFAULT_NOTE: &str = "Preserved across Freeze";
pub(crate) const REACTIVE_LOCAL_PLACEHOLDER: &str = "Edit local note...";
pub(crate) const REACTIVE_BTN_LOCAL_INC: &str = "Local (+1)";
pub(crate) const REACTIVE_BTN_LOCAL_RESET: &str = "Reset Local";
pub(crate) const REACTIVE_STORE_CARD_TITLE: &str = "#[store] + emit! / on! Cross-Component Pulse";
pub(crate) const REACTIVE_STORE_CARD_SUB: &str =
    "Broadcast typed ShowcasePulseEvent messages into global ShowcaseGlobalBanner state.";
pub(crate) const REACTIVE_BTN_EMIT_PULSE: &str = "Emit Reactive Pulse";
pub(crate) const REACTIVE_SOURCE_NONE: &str = "none";
pub(crate) const REACTIVE_WATCH_CARD_TITLE: &str = "watch! Observer Log";
pub(crate) const REACTIVE_WATCH_CARD_SUB: &str =
    "Scoped reactive side-effect observer capturing counter transitions automatically.";
pub(crate) const REACTIVE_BTN_CLEAR_WATCH: &str = "Clear Watch Log";
pub(crate) const REACTIVE_WATCH_EMPTY: &str = "Waiting for watch! counter transitions...";
pub(crate) const REACTIVE_TOKENS_CARD_TITLE: &str = "var! / style! Dynamic Tokens";
pub(crate) const REACTIVE_TOKENS_CARD_SUB: &str =
    "Compile-time var! geometry tokens combined with live contrast-paired theme roles.";
pub(crate) const REACTIVE_DENSITY_COMPACT: &str = "Compact";
pub(crate) const REACTIVE_DENSITY_BALANCED: &str = "Balanced";
pub(crate) const REACTIVE_DENSITY_ROOMY: &str = "Roomy";
pub(crate) const REACTIVE_ROLE_PRIMARY: &str = "Primary";
pub(crate) const REACTIVE_ROLE_SECONDARY: &str = "Secondary";
pub(crate) const REACTIVE_ROLE_SUCCESS: &str = "Success";
pub(crate) const REACTIVE_ROLE_WARNING: &str = "Warning";
pub(crate) const REACTIVE_TOKEN_SAMPLE_TITLE: &str = "Contrast-Paired Token Surface";
pub(crate) const REACTIVE_LIST_CARD_TITLE: &str = "Keyed List Diffing";
pub(crate) const REACTIVE_LIST_CARD_SUB: &str =
    "Add, rotate, or remove keyed entries with reactive reconciliation.";
pub(crate) const REACTIVE_BTN_ADD_ITEM: &str = "Add Item";
pub(crate) const REACTIVE_BTN_SHUFFLE_ITEMS: &str = "Rotate / Shuffle";
pub(crate) const REACTIVE_BTN_REMOVE_FIRST: &str = "Remove First";
pub(crate) const REACTIVE_BTN_RESET_LIST: &str = "Reset List";
pub(crate) const REACTIVE_LIST_EMPTY: &str = "List is empty — click Add Item or Reset List.";
pub(crate) const REACTIVE_SEED_ITEMS: [(u32, &str); 4] = [
    (1, "Signal Arena (24B SBO)"),
    (2, "Push-Pull Memo Graph"),
    (3, "Scoped Effect Owner"),
    (4, "Keyed List Reconciler"),
];
pub(crate) const REACTIVE_EXTRA_LABELS: [&str; 4] = [
    "Batched Transaction",
    "Global Store Slot",
    "Event Bus Subscriber",
    "Zero-VDOM Patch",
];
pub(crate) const REACTIVE_WATCH_LIMIT: usize = 6;
