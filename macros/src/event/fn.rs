use super::*;

/// Expands `#[event]` on a struct, implementing `::euv::CustomEvent` plus `.emit()` and `::on(...)` helpers.
///
/// # Arguments
///
/// - `ItemStruct` - Annotated event payload struct.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Original struct plus `CustomEvent` impl and ergonomic dispatch helpers.
pub(crate) fn expand_event_attr(item: ItemStruct) -> proc_macro2::TokenStream {
    let struct_ident: &Ident = &item.ident;
    let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
    let has_clone: bool = struct_has_derive(&item.attrs, "Clone");
    let extra_derive: proc_macro2::TokenStream = if has_clone {
        quote! {}
    } else {
        quote! { #[derive(Clone)] }
    };
    quote! {
            #extra_derive
            #item
    /// Implements `impl #impl_generics ::euv::CustomEvent for #struct_ident #ty_generics #where_clause {}`.
            impl #impl_generics ::euv::CustomEvent for #struct_ident #ty_generics #where_clause {}
    /// Implements `impl #impl_generics #struct_ident #ty_generics #where_clause`.
            impl #impl_generics #struct_ident #ty_generics #where_clause {
    /// Implements the `emit` operation on [`Self`].
                #[cfg_attr(not(target_arch = "wasm32"), inline)]
                pub fn emit(self) {
                    ::euv::EventBus::emit(self);
                }
    /// Implements the `on` operation on [`Self`].
    ///
    /// # Arguments
    ///
    /// - `EventHandlerFn` - A `EventHandlerFn` parameter.
    ///
    /// # Returns
    ///
    /// - `::euv::Effect` - A `::euv::Effect` value.
                #[must_use]
                #[cfg_attr(not(target_arch = "wasm32"), inline)]
                pub fn on<EventHandlerFn>(handler: EventHandlerFn) -> ::euv::Effect
                where
                    EventHandlerFn: ::core::ops::FnMut(&Self) + 'static,
                {
                    ::euv::EventBus::on::<Self, EventHandlerFn>(handler)
                }
            }
        }
}

/// Checks whether a struct's `#[derive(...)]` attributes already contain `trait_name`.
///
/// # Arguments
///
/// - `&[Attribute]` - Item attribute slice.
/// - `&str` - Trait identifier to probe.
///
/// # Returns
///
/// - `bool` - `true` when already derived.
pub(crate) fn struct_has_derive(attributes: &[Attribute], trait_name: &str) -> bool {
    for attribute in attributes.iter() {
        if attribute.path().is_ident("derive")
            && let Meta::List(meta_list) = &attribute.meta
        {
            let token_text: String = meta_list.tokens.to_string();
            if token_text
                .split(|character: char| !character.is_alphanumeric() && character != '_')
                .any(|token: &str| token == trait_name)
            {
                return true;
            }
        }
    }
    false
}

/// Expands `emit!(event_expr)` into `::euv::EventBus::emit(event_expr)`.
///
/// # Arguments
///
/// - `Expr` - Event payload expression.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded event dispatch expression.
pub(crate) fn expand_emit(event_expr: Expr) -> proc_macro2::TokenStream {
    let expr_span: Span = event_expr.span();
    quote_spanned! {expr_span=>
        ::euv::EventBus::emit(#event_expr)
    }
}

/// Expands `on!(EventType => handler)` into `::euv::EventBus::on::<EventType, _>(handler)`.
///
/// # Arguments
///
/// - `OnEventInput` - Parsed event type and callback closure.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Expanded scoped event subscription returning `::euv::Effect`.
pub(crate) fn expand_on(input: OnEventInput) -> proc_macro2::TokenStream {
    let event_type: Type = input.event_type;
    let handler_expr: Expr = input.handler;
    let handler_span: Span = handler_expr.span();
    quote_spanned! {handler_span=>
        ::euv::EventBus::on::<#event_type, _>(#handler_expr)
    }
}
