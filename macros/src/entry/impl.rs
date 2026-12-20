use super::*;

/// Parser for `EuvAttrArgs`.
impl Parse for EuvAttrArgs {
    /// Parses optional comma-separated key-value arguments inside `#[euv(...)]`.
    ///
    /// # Arguments
    ///
    /// - `ParseStream<'_>` - Attribute token stream.
    ///
    /// # Returns
    ///
    /// - `Result<Self>` - Parsed `#[euv]` configuration options.
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut title: Option<LitStr> = None;
        let mut width: Option<LitInt> = None;
        let mut height: Option<LitInt> = None;
        let mut render: Option<EntryRenderMode> = None;
        let mut headless: Option<LitBool> = None;
        let mut fullscreen: Option<LitBool> = None;
        let mut guest: Option<LitBool> = None;
        let mut first_opt_span: Option<Span> = None;
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            let kspan: Span = key.span();
            let kname: String = key.to_string();
            let _: Token![=] = input.parse()?;
            if kname.as_str() != EUV_ATTR_GUEST && first_opt_span.is_none() {
                first_opt_span = Some(kspan);
            }
            match kname.as_str() {
                EUV_ATTR_TITLE => {
                    if title.is_some() {
                        return Err(Error::new(kspan, ERR_EUV_DUPLICATE_ATTR));
                    }
                    title = Some(input.parse()?);
                }
                EUV_ATTR_WIDTH => {
                    if width.is_some() {
                        return Err(Error::new(kspan, ERR_EUV_DUPLICATE_ATTR));
                    }
                    width = Some(input.parse()?);
                }
                EUV_ATTR_HEIGHT => {
                    if height.is_some() {
                        return Err(Error::new(kspan, ERR_EUV_DUPLICATE_ATTR));
                    }
                    height = Some(input.parse()?);
                }
                EUV_ATTR_RENDER => {
                    if render.is_some() {
                        return Err(Error::new(kspan, ERR_EUV_DUPLICATE_ATTR));
                    }
                    let mode_ident: Ident = input.parse()?;
                    let mode_str: String = mode_ident.to_string();
                    let parsed_mode: EntryRenderMode = match mode_str.as_str() {
                        EUV_RENDER_AUTO => EntryRenderMode::Auto,
                        EUV_RENDER_SOFTWARE => EntryRenderMode::Software,
                        EUV_RENDER_HARDWARE => EntryRenderMode::Hardware,
                        EUV_RENDER_HYBRID => EntryRenderMode::Hybrid,
                        _ => return Err(Error::new(mode_ident.span(), ERR_EUV_INVALID_RENDER)),
                    };
                    render = Some(parsed_mode);
                }
                EUV_ATTR_HEADLESS => {
                    if headless.is_some() {
                        return Err(Error::new(kspan, ERR_EUV_DUPLICATE_ATTR));
                    }
                    headless = Some(input.parse()?);
                }
                EUV_ATTR_FULLSCREEN => {
                    if fullscreen.is_some() {
                        return Err(Error::new(kspan, ERR_EUV_DUPLICATE_ATTR));
                    }
                    fullscreen = Some(input.parse()?);
                }
                EUV_ATTR_GUEST => {
                    if guest.is_some() {
                        return Err(Error::new(kspan, ERR_EUV_DUPLICATE_ATTR));
                    }
                    guest = Some(input.parse()?);
                }
                _ => return Err(Error::new(kspan, ERR_EUV_UNKNOWN_ATTR)),
            }
            let _: Option<Token![,]> = input.parse()?;
        }
        Ok(Self {
            title,
            width,
            height,
            render,
            headless,
            fullscreen,
            guest,
            first_opt_span,
        })
    }
}
