//! euv-macros
//!
//! Zero-overhead native procedural macros for the cross-platform euv UI framework,
//! compiling declarative `view!`, `style!`, `var!`, `watch!`, `computed!`,
//! `state!`, `#[store]`, `#[component]`, `#[event]`, `emit!`, `on!`, and `#[euv]`
//! directly into arena scene graph operations with span-preserving IDE completion
//! and actionable compile-time diagnostics.

mod component;
mod diagnostic;
mod entry;
mod event;
mod props;
mod reactive;
mod state;
mod style;
mod view;

pub(crate) use {
    component::*, diagnostic::*, entry::*, event::*, props::*, reactive::*, state::*, style::*,
    view::*,
};

use std::{
    collections::HashSet,
    mem::{replace, take},
};

use {
    proc_macro::TokenStream,
    proc_macro2::Span,
    quote::{quote, quote_spanned},
    syn::{
        Attribute, Data, DeriveInput, Error, Expr, ExprPath, ExprRange, Field, Fields, FnArg,
        GenericArgument, Ident, ImplGenerics, Item, ItemFn, ItemStruct, LitBool, LitInt, LitStr,
        Meta, Pat, Path, PathArguments, PathSegment, RangeLimits, Result, ReturnType, Stmt, Token,
        Type, TypeGenerics, UnOp, Visibility, WhereClause, braced, parenthesized,
        parse::{Parse, ParseBuffer, ParseStream},
        parse_macro_input,
        punctuated::Punctuated,
        spanned::Spanned,
        token::{Brace, Paren},
    },
};

/// Declarative zero-VDOM, zero-context UI construction macro managing `Context` automatically.
///
/// Component parameters must be passed as self-documenting named attributes inside `Component { prop: value }` blocks; positional `Component(...)` calls are rejected at compile time:
///
/// ```compile_fail
/// use euv::*;
///
/// #[component]
/// #[derive(Props)]
/// struct DemoBtn {
///     label: String,
/// }
///
/// impl DemoBtn {
///     fn render(&self) -> NodeId {
///         view! { text { "ok" } }
///     }
/// }
///
/// fn invalid() -> NodeId {
///     view! {
///         DemoBtn("positional")
///     }
/// }
/// ```
///
/// Inline style definitions (`style: { ... }`, `style: style! { ... }`, or `style: Style::default()...`) and loose style properties inside `view!` are rejected at compile time — define styles via keyless `style!` functions or pre-bound `Style` variables:
///
/// ```compile_fail
/// use euv::*;
///
/// fn invalid_inline_style() -> NodeId {
///     view! {
///         column {
///             style: {
///                 Width::Size(Length::Number(100.0))
///             }
///         }
///     }
/// }
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// fn invalid_loose_style() -> NodeId {
///     view! {
///         column {
///             width: Length::Number(100.0)
///         }
///     }
/// }
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// fn invalid_loose_css_alias() -> NodeId {
///     view! {
///         row {
///             border_radius: 8.0
///         }
///     }
/// }
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// #[component]
/// #[derive(Props)]
/// struct StyledCard {
///     title: String,
///     style: Option<Style>,
/// }
///
/// impl StyledCard {
///     fn render(&self) -> NodeId {
///         let Self { title, style } = self;
///         let card_style: Style = style! {
///             *style
///         };
///         view! {
///             column {
///                 style: card_style
///                 text { { title.as_str() } }
///             }
///         }
///     }
/// }
///
/// fn invalid_component_loose_style() -> NodeId {
///     view! {
///         StyledCard {
///             title: "Demo"
///             width: Length::Number(200.0)
///         }
///     }
/// }
/// ```
///
/// # Arguments
///
/// - `TokenStream` - Invocation tokens `view! { ... }`.
///
/// # Returns
///
/// - `TokenStream` - Expanded arena node construction and reactive binding tokens.
#[proc_macro]
pub fn view(input: TokenStream) -> TokenStream {
    let parsed: ViewMacroInput = parse_macro_input!(input as ViewMacroInput);
    expand_view(parsed).into()
}

/// Keyless compile-time style macro compiling newline-separated subject-first typed enum rules (`Width`, `Height`, `Aspect`, `Flex`, `Layout`, `Space`, `Paint`, `Text`, `Interact`) directly into zero-copy `Style` constructor functions or `Style` expressions.
///
/// ```
/// use euv::*;
///
/// let card_style: Style = style! {
///     Flex::Direction(FlexDirection::Column)
///     Layout::Overflow(Overflow::Hidden)
///     Width::Size(Length::Percent(100.0))
///     Width::Max(Length::Number(480.0))
///     Height::Min(Length::Number(120.0))
///     Aspect::Ratio(Ratio::Wide)
///     Space::Padding(Edges::all(16.0))
///     Space::Gap(Length::Number(8.0))
///     Paint::Radius(Length::Number(12.0))
///     Paint::Opacity(Opacity::Opaque)
///     Text::Size(Length::Number(14.0))
///     Text::Weight(FontWeight::Bold)
///     Text::LineHeight(LineHeight::Normal)
///     Interact::Cursor(CursorIcon::Pointer)
///     Interact::StopScroll(Toggle::On)
/// };
/// assert_eq!(card_style.text_ref().get_weight(), FontWeight::Bold);
/// ```
///
/// Inverted `Size::*` rules, bare magic variant words, raw primitive literals, legacy bare enums, and legacy `Type::new(...)` wrappers are rejected at compile time:
///
/// ```compile_fail
/// use euv::*;
///
/// let _inverted_size: Style = style! {
///     Size::Width(Length::Number(120.0))
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _bare_variant: Style = style! {
///     Text::Weight(Bold)
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _raw_number: Style = style! {
///     Text::Size(14.0)
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _raw_bool: Style = style! {
///     Interact::StopScroll(true)
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _legacy_bare_enum: Style = style! {
///     FlexDirection::Column
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _legacy_wrapper: Style = style! {
///     Width::new(Length::Number(10.0))
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _bare_tuple: Style = style! {
///     Width(Length::Number(10.0))
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _bare_struct: Style = style! {
///     Border::new(1.0, Color::hex(0xFFFFFF))
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _empty_domain_arg: Style = style! {
///     Flex::Direction()
/// };
/// ```
///
/// Legacy `key: value` entries are rejected at compile time:
///
/// ```compile_fail
/// use euv::*;
///
/// let _legacy: Style = style! {
///     width: Length::Number(120.0)
/// };
/// ```
///
/// Every statement inside `style! { ... }` must occupy its own line without semicolons:
///
/// ```compile_fail
/// use euv::*;
///
/// let _same_line: Style = style! {
///     Flex::AlignItems(AlignItems::Center) Layout::Overflow(Overflow::Hidden)
/// };
/// ```
///
/// ```compile_fail
/// use euv::*;
///
/// let _semicolons: Style = style! {
///     Flex::AlignItems(AlignItems::Center);
///     Layout::Overflow(Overflow::Hidden);
/// };
/// ```
///
/// # Arguments
///
/// - `TokenStream` - Keyless typed style rule block tokens.
///
/// # Returns
///
/// - `TokenStream` - Expanded typed `Style` functions or inline `Style` expression.
#[proc_macro]
pub fn style(input: TokenStream) -> TokenStream {
    let parsed: StyleBlockInput = parse_macro_input!(input as StyleBlockInput);
    expand_style(parsed).into()
}

/// Compile-time design token variable macro generating span-preserving typed `const` items.
///
/// ```
/// use euv::*;
///
/// var! {
///     const ACCENT_HEX: u32 = 0x2563EB;
///     pub const SPACING_BASE: f32 = 8.0;
/// }
///
/// assert_eq!(ACCENT_HEX, 0x2563EB);
/// assert!((SPACING_BASE - 8.0).abs() < f32::EPSILON);
/// ```
///
/// # Arguments
///
/// - `TokenStream` - Typed constant variable definition entries.
///
/// # Returns
///
/// - `TokenStream` - Expanded `#vis const #name: #ty = #value;` constant declarations.
#[proc_macro]
pub fn var(input: TokenStream) -> TokenStream {
    let parsed: DesignTokenBlockInput = parse_macro_input!(input as DesignTokenBlockInput);
    expand_var(parsed).into()
}

/// Ergonomic reactive side-effect macro watching one or more signals or a global state type.
///
/// # Arguments
///
/// - `TokenStream` - Signal list or `global Type` and effect closure tokens.
///
/// # Returns
///
/// - `TokenStream` - Expanded `Effect::new` or `GlobalState::watch` expression.
#[proc_macro]
pub fn watch(input: TokenStream) -> TokenStream {
    let parsed: WatchInput = parse_macro_input!(input as WatchInput);
    expand_watch(parsed).into()
}

/// Ergonomic memoized derived signal macro with equality short-circuiting.
///
/// # Arguments
///
/// - `TokenStream` - Signal list, return type, and computation closure tokens.
///
/// # Returns
///
/// - `TokenStream` - Expanded `Memo::new` expression.
#[proc_macro]
pub fn computed(input: TokenStream) -> TokenStream {
    let parsed: ComputedInput = parse_macro_input!(input as ComputedInput);
    expand_computed(parsed).into()
}

/// Unified cross-platform application entry-point attribute macro (`#[euv]` or `#[euv(title = "...", width = 1280, height = 800)]`).
///
/// Generates native desktop/TUI/CLI, WebAssembly/MiniApp/QuickApp, Android/WearOS, iOS/iPadOS,
/// HarmonyOS, and wearable/spatial entry points from a single annotated root function.
///
/// # Arguments
///
/// - `TokenStream` - Optional window/runtime attribute options (`title`, `width`, `height`, `render`, `headless`, `fullscreen`).
/// - `TokenStream` - Target root view, `App` builder, or `main` function item tokens.
///
/// # Returns
///
/// - `TokenStream` - Original entry function plus target-specific platform bootstrap entry points.
#[proc_macro_attribute]
pub fn euv(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args: EuvAttrArgs = parse_macro_input!(attr as EuvAttrArgs);
    let func: ItemFn = parse_macro_input!(item as ItemFn);
    expand_euv_attr(args, func).into()
}

/// Attribute macro marking a struct as a typed cross-component `CustomEvent` with ergonomic `::emit` and `::on` helpers.
///
/// # Arguments
///
/// - `TokenStream` - Unused attribute arguments.
/// - `TokenStream` - Target struct item tokens.
///
/// # Returns
///
/// - `TokenStream` - Expanded struct plus `CustomEvent` implementation and helpers.
#[proc_macro_attribute]
pub fn event(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let parsed: ItemStruct = parse_macro_input!(item as ItemStruct);
    expand_event_attr(parsed).into()
}

/// Dispatches a typed cross-component custom event through `EventBus`.
///
/// # Arguments
///
/// - `TokenStream` - Event value expression tokens.
///
/// # Returns
///
/// - `TokenStream` - Expanded `::euv::EventBus::emit(...)` call.
#[proc_macro]
pub fn emit(input: TokenStream) -> TokenStream {
    let expr: Expr = parse_macro_input!(input as Expr);
    expand_emit(expr).into()
}

/// Subscribes a scope-owned listener to a typed cross-component custom event (`on!(MyEvent => |event_payload| { ... })`).
///
/// ```
/// use euv::*;
///
/// #[event]
/// struct PingEvent {
///     sequence: u32,
/// }
///
/// reset_reactive_runtime();
/// let received_sequence: Signal<u32> = Signal::new(0);
/// let _subscription: Effect = on!(PingEvent => move |event_payload: &PingEvent| {
///     let _: bool = received_sequence.set(event_payload.sequence);
/// });
/// emit!(PingEvent { sequence: 7 });
/// assert_eq!(received_sequence.get_untracked(), 7);
/// ```
///
/// # Arguments
///
/// - `TokenStream` - `EventType => handler` tokens.
///
/// # Returns
///
/// - `TokenStream` - Expanded `::euv::EventBus::on::<EventType, _>(handler)` returning `::euv::Effect`.
#[proc_macro]
pub fn on(input: TokenStream) -> TokenStream {
    let parsed: OnEventInput = parse_macro_input!(input as OnEventInput);
    expand_on(parsed).into()
}

/// Attribute macro turning a struct into a typed app-wide `GlobalState` store with `.provide()`, `::use_global()`, `::get_global()`, `::set_global()`, and `::watch_global()`.
///
/// ```
/// use euv::*;
///
/// #[store]
/// #[derive(Debug, Default, PartialEq)]
/// struct CounterStore {
///     count: u32,
/// }
///
/// reset_reactive_runtime();
/// let store_signal: Signal<CounterStore> = state!(global CounterStore = CounterStore { count: 2 });
/// assert_eq!(CounterStore::get_global(), Some(CounterStore { count: 2 }));
/// let _: bool = CounterStore::set_global(CounterStore { count: 5 });
/// assert_eq!(store_signal.get_untracked().count, 5);
/// ```
///
/// # Arguments
///
/// - `TokenStream` - Unused attribute arguments.
/// - `TokenStream` - Target struct item tokens.
///
/// # Returns
///
/// - `TokenStream` - Expanded struct plus global state store methods.
#[proc_macro_attribute]
pub fn store(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let parsed: ItemStruct = parse_macro_input!(item as ItemStruct);
    expand_store_attr(parsed).into()
}

/// Unified reactive state macro for scoped local state and typed app-wide global state.
///
/// - `state!(init_expr)` creates a scope-owned `::euv::LocalState::new(init_expr)`
/// - `state!(global Type)` looks up `::euv::GlobalState::use_state::<Type>()`
/// - `state!(global Type = init_expr)` lazily initializes or looks up `::euv::GlobalState::use_or_init::<Type, _>(...)`
///
/// # Arguments
///
/// - `TokenStream` - Local initializer expression or `global Type [= init_expr]` tokens.
///
/// # Returns
///
/// - `TokenStream` - Expanded `LocalState` or `GlobalState` expression.
#[proc_macro]
pub fn state(input: TokenStream) -> TokenStream {
    let parsed: StateInput = parse_macro_input!(input as StateInput);
    expand_state(parsed).into()
}

/// Attribute macro marking a `struct` as an `euv` declarative `Component` with optional `Lifecycle` or `retention = Freeze | Destroy | Alive` configuration.
///
/// Applying `#[component]` to an `impl` block is rejected at compile time:
///
/// ```compile_fail
/// use euv::*;
///
/// struct BadImplComp;
///
/// #[component]
/// impl BadImplComp {
///     fn render(&self) -> NodeId {
///         view! { text { "nope" } }
///     }
/// }
/// ```
///
/// Combining `lifecycle` with `retention = ...` is rejected at compile time so `retention_policy` is implemented directly inside `impl Lifecycle`:
///
/// ```compile_fail
/// use euv::*;
///
/// #[component(lifecycle, retention = Freeze)]
/// struct BadComboComp;
/// ```
///
/// # Arguments
///
/// - `TokenStream` - Optional `lifecycle` flag or `retention = Freeze | Destroy | Alive` option.
/// - `TokenStream` - Target `struct` definition tokens.
///
/// # Returns
///
/// - `TokenStream` - Original struct plus generated `::euv::Lifecycle` (when `lifecycle` is omitted) and `::euv::Component` implementations delegating `render` to `Self::render`.
#[proc_macro_attribute]
pub fn component(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args: ComponentAttrArgs = parse_macro_input!(attr as ComponentAttrArgs);
    let parsed: Item = parse_macro_input!(item as Item);
    match parsed {
        Item::Struct(struct_item) => expand_component_struct_attr(args, struct_item).into(),
        other => Error::new(other.span(), ERR_COMPONENT_EXPECT_STRUCT)
            .to_compile_error()
            .into(),
    }
}

/// Derive macro implementing `ComponentProps` and span-preserving fluent named-prop setters for `view! { MyComp { prop: value } }`.
///
/// # Arguments
///
/// - `TokenStream` - Target struct definition tokens.
///
/// # Returns
///
/// - `TokenStream` - Generated `ComponentProps` and fluent setter implementations.
#[proc_macro_derive(Props, attributes(prop))]
pub fn derive_props(input: TokenStream) -> TokenStream {
    let parsed: DeriveInput = parse_macro_input!(input as DeriveInput);
    expand_props_derive(parsed).into()
}
