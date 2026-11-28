use super::*;

/// Parser for `StateInput`.
impl Parse for StateInput {
    /// Parses `global Type`, `global Type = init_expr`, or a local `init_expr` for `state!`.
    ///
    /// # Arguments
    ///
    /// - `ParseStream<'_>` - Token input stream.
    ///
    /// # Returns
    ///
    /// - `Result<Self>` - Parsed unified state invocation.
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        if input.peek(Ident) {
            let fork: ParseBuffer<'_> = input.fork();
            if let Ok(kw) = fork.parse::<Ident>()
                && kw == STATE_KW_GLOBAL
                && !fork.is_empty()
                && fork.parse::<Type>().is_ok()
                && (fork.is_empty() || fork.peek(Token![=]))
            {
                let _: Ident = input.parse()?;
                let ty: Type = input.parse()?;
                if input.peek(Token![=]) {
                    let _: Token![=] = input.parse()?;
                    let init: Expr = input.parse()?;
                    return Ok(Self::GlobalInit {
                        ty: Box::new(ty),
                        init: Box::new(init),
                    });
                }
                return Ok(Self::GlobalLookup(Box::new(ty)));
            }
        }
        let expr: Expr = input.parse()?;
        Ok(Self::Local(Box::new(expr)))
    }
}
