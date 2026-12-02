/// Canonical interface identifier for the reference `ProductCardContract` (Sec 11.9).
pub const PRODUCT_CARD_INTERFACE_ID: &str = "euv:product-card/v1";

/// Interface version number for `ProductCardContract`.
pub const PRODUCT_CARD_INTERFACE_VERSION: u32 = 1;

/// Local UI state schema version for `ProductCardContract`.
pub const PRODUCT_CARD_STATE_SCHEMA_VERSION: u32 = 1;

/// WIT interface definition for `euv:product-card/v1` shared across Wasm Component and Declarative Data delivery modes.
pub const PRODUCT_CARD_WIT_DEF: &str = "package euv:product-card@1.0.0;\ninterface card {\n  record props { product-id: string, quantity: u32 }\n  variant event { quantity-changed(u32), save-requested(props) }\n  render: func(p: props) -> string;\n  on-action: func(action: string, payload: string) -> option<event>;\n}\n";

/// Built-in action identifier dispatched when a `ProductCardContract` increments quantity.
pub const PRODUCT_CARD_ACTION_INC: &str = "product_card_increment";

/// Built-in action identifier dispatched when a `ProductCardContract` requests saving.
pub const PRODUCT_CARD_ACTION_SAVE: &str = "product_card_save";

/// Default label on the fallback product card increment button.
pub(crate) const PRODUCT_CARD_BUTTON_INCREMENT_LABEL: &str = "+1 Qty";

/// Default label on the fallback product card save button.
pub(crate) const PRODUCT_CARD_BUTTON_SAVE_LABEL: &str = "Save";

/// Action prefix encoding typed JSON event payloads dispatched across the dynamic contract boundary.
pub(crate) const TYPED_EVENT_ACTION_PREFIX: &str = "euv:typed-event:";
