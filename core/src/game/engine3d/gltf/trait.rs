/// Pluggable external resource resolver for `.gltf` buffer and image URIs.
pub trait GltfBufferResolver {
    /// Loads raw binary buffer bytes referenced by a relative or external `uri`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resolver reference.
    /// - `&str` - Non-data URI string from `buffers[].uri`.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Raw buffer bytes or resolution error.
    fn resolve_buffer(&self, uri: &str) -> Result<Vec<u8>, String>;

    /// Loads raw encoded image bytes referenced by a relative or external `uri`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resolver reference.
    /// - `&str` - Non-data URI string from `images[].uri`.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Raw image bytes or resolution error.
    fn resolve_image(&self, uri: &str) -> Result<Vec<u8>, String>;
}
