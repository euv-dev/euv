use super::*;

/// Parser for `StyleBlockInput`.
impl Parse for StyleBlockInput {
    /// Parses either named `vis [fn] [const] name[(params...)] { expr\n ... }` definitions or an inline `style! { expr\n ... }` expression.
    ///
    /// # Arguments
    ///
    /// - `ParseStream<'_>` - Token input stream.
    ///
    /// # Returns
    ///
    /// - `Result<Self>` - Parsed keyless style block with one-rule-per-line syntax enforced.
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        if input.is_empty() {
            return Ok(Self::Inline(Vec::new()));
        }
        if is_named_style_def(input) {
            let mut defs: Vec<StyleDef> = Vec::new();
            while !input.is_empty() {
                let vis: Visibility = input.parse()?;
                let _: Option<Token![const]> = input.parse()?;
                let _: Option<Token![fn]> = input.parse()?;
                let name: Ident = input.parse()?;
                let params: Vec<FnArg> = if input.peek(Paren) {
                    let param_buf: ParseBuffer<'_>;
                    parenthesized!(param_buf in input);
                    let parsed: Punctuated<FnArg, Token![,]> =
                        param_buf.parse_terminated(FnArg::parse, Token![,])?;
                    parsed.into_iter().collect()
                } else {
                    Vec::new()
                };
                if input.peek(Token![->]) {
                    let _: Token![->] = input.parse()?;
                    let _: Type = input.parse()?;
                }
                let body: ParseBuffer<'_>;
                braced!(body in input);
                let stmts: Vec<Expr> = parse_style_stmts(&body)?;
                defs.push(StyleDef {
                    vis,
                    name,
                    params,
                    stmts,
                });
            }
            return Ok(Self::Defs(defs));
        }
        let stmts: Vec<Expr> = parse_style_stmts(input)?;
        Ok(Self::Inline(stmts))
    }
}

/// Parser for `DesignTokenBlockInput`.
impl Parse for DesignTokenBlockInput {
    /// Parses `vis [const] NAME: Type = expr;` design token entries.
    ///
    /// # Arguments
    ///
    /// - `ParseStream<'_>` - Token input stream.
    ///
    /// # Returns
    ///
    /// - `Result<Self>` - Parsed design token definitions.
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut entries: Vec<DesignTokenEntry> = Vec::new();
        while !input.is_empty() {
            let vis: Visibility = input.parse()?;
            let _: Option<Token![const]> = input.parse()?;
            let name: Ident = input.parse()?;
            let _: Token![:] = input.parse()?;
            let ty: Type = input.parse()?;
            let _: Token![=] = input.parse()?;
            let value: Expr = input.parse()?;
            let _: Option<Token![;]> = input.parse()?;
            entries.push(DesignTokenEntry {
                vis,
                name,
                ty,
                value,
            });
        }
        Ok(Self { entries })
    }
}
