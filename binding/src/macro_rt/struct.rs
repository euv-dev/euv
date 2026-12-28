use super::*;

/// Zero-sized macro runtime namespace targeted by `euv-macros` declarative `view!` expansions.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ReactiveBinding;
