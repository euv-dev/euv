use super::*;

/// Parsed command dispatch for the `euv-docs` binary CLI.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DocsCliCommand {
    /// Prints usage instructions and exits with status 0.
    Help,
    /// Prints crate version information and exits with status 0.
    Version,
    /// Builds a static HTML or multi-locale WASM documentation site.
    Build(DocsCliBuildArgs),
    /// Launches the native documentation viewer.
    View(DocsCliViewArgs),
}
