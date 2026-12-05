/// Cardinal attachment face of a Mermaid node box used by the port allocator and orthogonal router.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(crate) enum MermaidNodeFace {
    /// Upper horizontal edge (`normal = (0, -1)`).
    #[default]
    Top,
    /// Lower horizontal edge (`normal = (0, 1)`).
    Bottom,
    /// Left vertical edge (`normal = (-1, 0)`).
    Left,
    /// Right vertical edge (`normal = (1, 0)`).
    Right,
}
