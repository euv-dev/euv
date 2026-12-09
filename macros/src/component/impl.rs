use super::*;

/// Parser for `ComponentAttrArgs`.
impl Parse for ComponentAttrArgs {
    /// Parses optional `lifecycle` and `retention = Freeze | Destroy | Alive` arguments inside `#[component(...)]`.
    ///
    /// # Arguments
    ///
    /// - `ParseStream<'_>` - Attribute token stream.
    ///
    /// # Returns
    ///
    /// - `Result<Self>` - Parsed component attribute options.
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut lifecycle: bool = false;
        let mut lifecycle_span: Option<Span> = None;
        let mut retention: Option<Ident> = None;
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            if key == COMP_ATTR_LIFECYCLE {
                lifecycle = true;
                lifecycle_span = Some(key.span());
            } else if key == COMP_ATTR_RETENTION {
                let _: Token![=] = input.parse()?;
                let val: Ident = input.parse()?;
                retention = Some(val);
            } else {
                return Err(Error::new(key.span(), ERR_COMPONENT_UNKNOWN_ATTR));
            }
            if !input.is_empty() {
                let _: Token![,] = input.parse()?;
            }
        }
        if lifecycle && let Some(ref retention_ident) = retention {
            let err_span: Span = lifecycle_span.unwrap_or_else(|| retention_ident.span());
            return Err(Error::new(err_span, ERR_COMPONENT_LIFECYCLE_AND_RETENTION));
        }
        Ok(Self {
            lifecycle,
            retention,
        })
    }
}
