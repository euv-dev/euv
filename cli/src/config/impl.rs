use super::*;

/// Lookup helpers on `WorkspaceMetadata`.
impl WorkspaceMetadata {
    /// Finds a discovered package by its Cargo package name.
    ///
    /// # Arguments
    ///
    /// - `&str` - Cargo package name.
    ///
    /// # Returns
    ///
    /// - `Option<&WorkspacePackageInfo>` - Matching package metadata if present.
    #[must_use]
    pub fn find_package(&self, name: &str) -> Option<&WorkspacePackageInfo> {
        self.get_packages()
            .iter()
            .find(|pkg: &&WorkspacePackageInfo| pkg.get_name() == name)
    }

    /// Returns the first discovered package declaring a `cdylib` library target.
    ///
    /// # Returns
    ///
    /// - `Option<&WorkspacePackageInfo>` - Matching `cdylib` package if present.
    #[must_use]
    pub fn first_cdylib_package(&self) -> Option<&WorkspacePackageInfo> {
        self.get_packages()
            .iter()
            .find(|pkg: &&WorkspacePackageInfo| pkg.get_has_cdylib())
    }
}
