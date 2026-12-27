use super::*;

/// Callback invoked when the user clicks a toast entry inside `EuvSonner` `(index, title, description)`.
pub type EuvSonnerSelectCallback = Rc<dyn Fn(usize, &str, &str)>;
