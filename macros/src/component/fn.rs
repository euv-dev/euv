use super::*;

/// Expands `#[component]` on an `impl Type { ... }` block into clean `impl Lifecycle` + `impl Component` (plus inherent helpers).
///
/// # Arguments
///
/// - `ComponentAttrArgs` - Parsed `#[component(...)]` options.
/// - `ItemImpl` - Annotated `impl` block.
///
/// # Returns
///
/// - `proc_macro2::TokenStream` - Generated `Lifecycle`, `Component`, and optional helper `impl` blocks.
pub(crate) fn expand_component_attr(
    args: ComponentAttrArgs,
    item: ItemImpl,
) -> proc_macro2::TokenStream {
    let self_type: &Type = item.self_ty.as_ref();
    let (impl_generics, _, where_clause) = item.generics.split_for_impl();
    let mut lifecycle_items: Vec<ImplItemFn> = Vec::new();
    let mut render_fn: Option<ImplItemFn> = None;
    let mut inherent_items: Vec<ImplItem> = Vec::new();
    let mut has_retention_fn: bool = false;
    for impl_item in item.items.into_iter() {
        match impl_item {
            ImplItem::Fn(method_item) => {
                let method_name: String = method_item.sig.ident.to_string();
                if method_name == COMPONENT_RENDER_FN {
                    render_fn = Some(method_item);
                } else if LIFECYCLE_METHOD_NAMES.contains(&method_name.as_str()) {
                    if method_name == "retention_policy" {
                        has_retention_fn = true;
                    }
                    lifecycle_items.push(method_item);
                } else {
                    inherent_items.push(ImplItem::Fn(method_item));
                }
            }
            other_item => inherent_items.push(other_item),
        }
    }
    let Some(render_method) = render_fn else {
        return Error::new(self_type.span(), ERR_COMPONENT_MISSING_RENDER).to_compile_error();
    };
    let has_lifecycle: bool = !lifecycle_items.is_empty() || args.retention.is_some();
    let needs_lifecycle_const: proc_macro2::TokenStream = if has_lifecycle {
        quote! {
            const NEEDS_LIFECYCLE: bool = true;
        }
    } else {
        quote! {}
    };
    let retention_override: proc_macro2::TokenStream =
        if !has_retention_fn && let Some(retention_ident) = args.retention {
            quote_spanned! {retention_ident.span()=>
            /// Body of the `retention_policy` free function.
            ///
            /// # Returns
            ///
            /// - `::euv::PageRetention` - A `::euv::PageRetention` value.
                            #[cfg_attr(not(target_arch = "wasm32"), inline)]
                            fn retention_policy(&self) -> ::euv::PageRetention {
                                ::euv::PageRetention::#retention_ident
                            }
                        }
        } else {
            quote! {}
        };
    let inherent_block: proc_macro2::TokenStream = if inherent_items.is_empty() {
        quote! {}
    } else {
        quote! {
        /// Implements `impl #impl_generics #self_type #where_clause`.
                    impl #impl_generics #self_type #where_clause {
                        #(#inherent_items)*
                    }
                }
    };
    quote! {
            #inherent_block
    /// Implements `impl #impl_generics ::euv::Lifecycle for #self_type #where_clause`.
            impl #impl_generics ::euv::Lifecycle for #self_type #where_clause {
                #retention_override
                #(#lifecycle_items)*
            }
    /// Implements `impl #impl_generics ::euv::Component for #self_type #where_clause`.
            impl #impl_generics ::euv::Component for #self_type #where_clause {
                #needs_lifecycle_const
                #render_method
            }
        }
}
