use super::*;

/// Expands `#[component]` on a `struct` item into clean `impl Lifecycle` (unless `lifecycle` is specified) and `impl Component` delegating to `Self::render`.
///
/// # Arguments
///
/// - `ComponentAttrArgs` - Parsed `#[component(...)]` options.
/// - `ItemStruct` - Annotated `struct` definition.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Original struct plus generated `Lifecycle` and `Component` implementations.
pub(crate) fn expand_component_struct_attr(
    args: ComponentAttrArgs,
    item: ItemStruct,
) -> proc_macro2::TokenStream {
    let struct_ident: &Ident = &item.ident;
    let (impl_generics, ty_generics, where_clause) = item.generics.split_for_impl();
    let needs_lifecycle: bool = args.lifecycle || args.retention.is_some();
    let needs_lifecycle_const: proc_macro2::TokenStream = if needs_lifecycle {
        quote! {
            const NEEDS_LIFECYCLE: bool = true;
        }
    } else {
        quote! {}
    };
    let lifecycle_impl: proc_macro2::TokenStream = if args.lifecycle {
        quote! {}
    } else if let Some(retention_ident) = args.retention {
        quote_spanned! {retention_ident.span()=>
            impl #impl_generics ::euv::Lifecycle for #struct_ident #ty_generics #where_clause {
                /// Returns the configured `PageRetention` policy for this component.
                ///
                /// # Arguments
                ///
                /// - `&Self` - Component instance reference.
                ///
                /// # Returns
                ///
                /// - `::euv::PageRetention` - Configured retention strategy.
                #[cfg_attr(not(target_arch = "wasm32"), inline)]
                fn retention_policy(&self) -> ::euv::PageRetention {
                    ::euv::PageRetention::#retention_ident
                }
            }
        }
    } else {
        quote! {
            impl #impl_generics ::euv::Lifecycle for #struct_ident #ty_generics #where_clause {}
        }
    };
    quote! {
        #item
        #lifecycle_impl
        impl #impl_generics ::euv::Component for #struct_ident #ty_generics #where_clause {
            #needs_lifecycle_const
            /// Renders this component by delegating to `Self::render`.
            ///
            /// # Arguments
            ///
            /// - `&Self` - Component instance reference.
            ///
            /// # Returns
            ///
            /// - `::euv::NodeId` - Mounted root scene node handle.
            #[cfg_attr(not(target_arch = "wasm32"), inline)]
            fn render(&self) -> ::euv::NodeId {
                Self::render(self)
            }
        }
    }
}
