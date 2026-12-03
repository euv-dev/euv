use super::*;

/// Parameters governing modern `euv new` project scaffolding.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct ScaffoldOptions {
    /// New project folder and Cargo package name.
    pub(crate) project_name: String,
    /// Parent directory where `<project_name>/` will be created.
    pub(crate) parent_dir: PathBuf,
    /// Selected project preset template.
    #[get(type(copy))]
    pub(crate) template: ProjectTemplateArg,
    /// Optional reverse-DNS mobile/desktop bundle identifier.
    #[new(skip)]
    pub(crate) bundle_id: Option<String>,
    /// Optional explicit `euv` dependency version (resolved dynamically when `None`).
    #[new(skip)]
    pub(crate) euv_version: Option<String>,
}
