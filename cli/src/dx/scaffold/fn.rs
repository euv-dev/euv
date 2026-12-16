use super::*;

/// Scaffolds a modern `euv` project matching `options.template` with valid keyless `style!`, `view!`, `euv.toml`, and `.gitignore`.
///
/// # Arguments
///
/// - `&ScaffoldOptions` - Project name, parent path, template preset, and optional bundle ID / version.
///
/// # Returns
///
/// - `io::Result<ScaffoldReport>` - Created project root and ordered file list, or I/O / validation error.
pub(crate) fn scaffold_with_options(options: &ScaffoldOptions) -> io::Result<ScaffoldReport> {
    let name: &str = options.get_project_name().trim();
    validate_project_name(name)?;
    let parent_dir: &Path = options.get_parent_dir();
    let project_dir: PathBuf = parent_dir.join(name);
    fs::create_dir_all(&project_dir)?;
    let euv_ver: String = match options.try_get_euv_version() {
        Some(ver) if !ver.trim().is_empty() => ver.trim().to_string(),
        _ => resolve_effective_version(parent_dir, None, None),
    };
    let bundle_id: String = match options.try_get_bundle_id() {
        Some(explicit) if !explicit.trim().is_empty() => explicit.trim().to_string(),
        _ => default_bundle_id(name),
    };
    let mut created_files: Vec<String> = Vec::new();
    match options.get_template() {
        ProjectTemplateArg::App => {
            scaffold_app_template(&project_dir, name, &euv_ver, &bundle_id, &mut created_files)?;
        }
        ProjectTemplateArg::Web => {
            scaffold_web_template(&project_dir, name, &euv_ver, &bundle_id, &mut created_files)?;
        }
        ProjectTemplateArg::DynamicWidget => {
            scaffold_dynamic_widget_template(&project_dir, name, &bundle_id, &mut created_files)?;
        }
        ProjectTemplateArg::Docs => {
            scaffold_docs_template(&project_dir, name, &bundle_id, &mut created_files)?;
        }
    }
    Ok(ScaffoldReport::new(
        project_dir.display().to_string(),
        created_files,
    ))
}

/// Formats a human-readable summary of a freshly scaffolded `euv` project.
///
/// # Arguments
///
/// - `&ScaffoldReport` - Generated project paths.
/// - `ProjectTemplateArg` - Selected template preset.
///
/// # Returns
///
/// - `String` - Multi-line terminal summary with next-step commands.
#[must_use]
pub(crate) fn format_scaffold_report(
    report: &ScaffoldReport,
    template: ProjectTemplateArg,
) -> String {
    let mut out: String = format!(
        "Created euv project ({}) at {}\n",
        template.as_str(),
        report.get_project_dir()
    );
    for file in report.get_files().iter() {
        out.push_str(&format!("  + {file}\n"));
    }
    out.push_str(&format!(
        "Next steps:\n  cd {}\n  euv doctor\n",
        report.get_project_dir()
    ));
    out
}

/// Validates that a scaffolded project name is non-empty and safe for Cargo packages and directory names.
///
/// # Arguments
///
/// - `&str` - Candidate project name.
///
/// # Returns
///
/// - `io::Result<()>` - `Ok(())` when valid or `InvalidInput`.
fn validate_project_name(name: &str) -> io::Result<()> {
    let valid: bool = !name.is_empty()
        && name.bytes().all(|byte_val: u8| {
            byte_val.is_ascii_alphanumeric()
                || byte_val == SCAFFOLD_ASCII_HYPHEN
                || byte_val == SCAFFOLD_ASCII_UNDERSCORE
        });
    if !valid {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{ERR_INVALID_PROJECT_NAME}: `{name}`"),
        ));
    }
    Ok(())
}

/// Derives a clean reverse-DNS bundle identifier from `name`.
///
/// # Arguments
///
/// - `&str` - Project name.
///
/// # Returns
///
/// - `String` - Generated bundle identifier (e.g. `dev.euv.demo_app`).
fn default_bundle_id(name: &str) -> String {
    let sanitized: String = name
        .chars()
        .map(|ch: char| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    format!("{BUNDLE_ID_PREFIX}{sanitized}")
}

/// Writes `content` to `path` and records its display path in `created_files`.
///
/// # Arguments
///
/// - `&Path` - Destination file path.
/// - `&str` - UTF-8 file content.
/// - `&mut Vec<String>` - Accumulator of created file paths.
///
/// # Returns
///
/// - `io::Result<()>` - Write outcome.
fn write_scaffold_file(
    path: &Path,
    content: &str,
    created_files: &mut Vec<String>,
) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    created_files.push(path.display().to_string());
    Ok(())
}

/// Generates the default cross-platform native + Web `app` template.
///
/// # Arguments
///
/// - `&Path` - Project root directory.
/// - `&str` - Package name.
/// - `&str` - Resolved `euv` dependency version.
/// - `&str` - Reverse-DNS bundle identifier.
/// - `&mut Vec<String>` - Accumulator of created file paths.
///
/// # Returns
///
/// - `io::Result<()>` - Write outcome.
fn scaffold_app_template(
    project_dir: &Path,
    name: &str,
    euv_ver: &str,
    bundle_id: &str,
    created_files: &mut Vec<String>,
) -> io::Result<()> {
    let cargo_toml: String = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n[dependencies]\neuv = \"{euv_ver}\"\neuv-ui = \"{euv_ver}\"\n"
    );
    let euv_toml: String = format!(
        "[app]\nname = \"{name}\"\nbundle_id = \"{bundle_id}\"\npackage = \"{name}\"\ndefault_targets = [\"native\", \"web\"]\nrender = \"auto\"\n\n[build]\nout_dir = \"dist\"\nbase = \"./\"\n\n[ota]\nproject = \"{name}\"\nchannel = \"prod\"\nstore = \".euv-updates\"\n"
    );
    let readme: String = format!(
        "# {name}\n\nCross-platform native Rust UI application built with `euv` and `euv-ui`.\n\n## Quick Start\n\n```sh\neuv dev --target native\neuv build --target web --release\n```\n"
    );
    write_scaffold_file(
        &project_dir.join(CARGO_TOML_NAME),
        &cargo_toml,
        created_files,
    )?;
    write_scaffold_file(
        &project_dir.join(SRC_DIR_NAME).join(MAIN_RS_NAME),
        SCAFFOLD_APP_MAIN_RS,
        created_files,
    )?;
    write_scaffold_file(
        &project_dir.join(SRC_DIR_NAME).join(LIB_RS_NAME),
        SCAFFOLD_APP_LIB_RS,
        created_files,
    )?;
    write_scaffold_file(&project_dir.join(EUV_TOML_NAME), &euv_toml, created_files)?;
    write_scaffold_file(
        &project_dir.join(GITIGNORE_NAME),
        SCAFFOLD_GITIGNORE,
        created_files,
    )?;
    write_scaffold_file(&project_dir.join(README_NAME), &readme, created_files)?;
    Ok(())
}

/// Generates the zero-JS `web` WebAssembly template.
///
/// # Arguments
///
/// - `&Path` - Project root directory.
/// - `&str` - Package name.
/// - `&str` - Resolved `euv` dependency version.
/// - `&str` - Reverse-DNS bundle identifier.
/// - `&mut Vec<String>` - Accumulator of created file paths.
///
/// # Returns
///
/// - `io::Result<()>` - Write outcome.
fn scaffold_web_template(
    project_dir: &Path,
    name: &str,
    euv_ver: &str,
    bundle_id: &str,
    created_files: &mut Vec<String>,
) -> io::Result<()> {
    let cargo_toml: String = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n[dependencies]\neuv = \"{euv_ver}\"\neuv-ui = \"{euv_ver}\"\nwasm-bindgen = \"0.2\"\n"
    );
    let euv_toml: String = format!(
        "[app]\nname = \"{name}\"\nbundle_id = \"{bundle_id}\"\npackage = \"{name}\"\ndefault_targets = [\"web\"]\n\n[build]\nout_dir = \"dist/web\"\nbase = \"./\"\n"
    );
    let readme: String = format!(
        "# {name}\n\nZero-JS WebAssembly application built with `euv` and `euv-ui`.\n\n```sh\neuv dev --target web\neuv build --target web --release --verify\n```\n"
    );
    write_scaffold_file(
        &project_dir.join(CARGO_TOML_NAME),
        &cargo_toml,
        created_files,
    )?;
    write_scaffold_file(
        &project_dir.join(SRC_DIR_NAME).join(LIB_RS_NAME),
        SCAFFOLD_WEB_LIB_RS,
        created_files,
    )?;
    write_scaffold_file(&project_dir.join(EUV_TOML_NAME), &euv_toml, created_files)?;
    write_scaffold_file(
        &project_dir.join(GITIGNORE_NAME),
        SCAFFOLD_GITIGNORE,
        created_files,
    )?;
    write_scaffold_file(&project_dir.join(README_NAME), &readme, created_files)?;
    Ok(())
}

/// Generates a hot-updatable `dynamic-widget` WASM crate exporting `euv_abi_version` and `euv_render`.
///
/// # Arguments
///
/// - `&Path` - Project root directory.
/// - `&str` - Package name.
/// - `&str` - Reverse-DNS bundle identifier.
/// - `&mut Vec<String>` - Accumulator of created file paths.
///
/// # Returns
///
/// - `io::Result<()>` - Write outcome.
fn scaffold_dynamic_widget_template(
    project_dir: &Path,
    name: &str,
    bundle_id: &str,
    created_files: &mut Vec<String>,
) -> io::Result<()> {
    let cargo_toml: String = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[lib]\ncrate-type = [\"cdylib\"]\n\n[profile.release]\nopt-level = \"z\"\nlto = true\ncodegen-units = 1\npanic = \"abort\"\n"
    );
    let euv_toml: String = format!(
        "[app]\nname = \"{name}\"\nbundle_id = \"{bundle_id}\"\npackage = \"{name}\"\ndefault_targets = [\"web\"]\n\n[ota]\nproject = \"{name}\"\nchannel = \"dev\"\nstore = \".euv-updates\"\n"
    );
    let readme: String = format!(
        "# {name}\n\nDynamic WASM hot-update widget crate targeting the `euv` ABI v1 sandbox.\n\n```sh\neuv update build --path . --push --channel dev\n```\n"
    );
    write_scaffold_file(
        &project_dir.join(CARGO_TOML_NAME),
        &cargo_toml,
        created_files,
    )?;
    write_scaffold_file(
        &project_dir.join(SRC_DIR_NAME).join(LIB_RS_NAME),
        SCAFFOLD_DYNAMIC_WIDGET_LIB_RS,
        created_files,
    )?;
    write_scaffold_file(&project_dir.join(EUV_TOML_NAME), &euv_toml, created_files)?;
    write_scaffold_file(
        &project_dir.join(GITIGNORE_NAME),
        SCAFFOLD_GITIGNORE,
        created_files,
    )?;
    write_scaffold_file(&project_dir.join(README_NAME), &readme, created_files)?;
    Ok(())
}

/// Generates a multi-locale documentation site template for `euv docs`.
///
/// # Arguments
///
/// - `&Path` - Project root directory.
/// - `&str` - Site project name.
/// - `&str` - Reverse-DNS identifier.
/// - `&mut Vec<String>` - Accumulator of created file paths.
///
/// # Returns
///
/// - `io::Result<()>` - Write outcome.
fn scaffold_docs_template(
    project_dir: &Path,
    name: &str,
    bundle_id: &str,
    created_files: &mut Vec<String>,
) -> io::Result<()> {
    let euv_toml: String = format!(
        "[app]\nname = \"{name}\"\nbundle_id = \"{bundle_id}\"\n\n[docs]\nsrc = \"docs\"\nout = \"dist/docs\"\ntitle = \"{name}\"\nbase = \"\"\nwasm = true\n"
    );
    let readme: String = format!(
        "# {name}\n\nMulti-locale documentation site built with `euv docs`.\n\n```sh\neuv docs dev docs\neuv docs build docs --wasm --release\n```\n"
    );
    let docs_dir: PathBuf = project_dir.join(DOCS_DIR_NAME);
    write_scaffold_file(&project_dir.join(EUV_TOML_NAME), &euv_toml, created_files)?;
    write_scaffold_file(
        &docs_dir.join(README_NAME),
        SCAFFOLD_DOCS_ROOT_MD,
        created_files,
    )?;
    write_scaffold_file(
        &docs_dir
            .join(DOCS_GUIDE_DIR_NAME)
            .join(GETTING_STARTED_MD_NAME),
        SCAFFOLD_DOCS_GUIDE_MD,
        created_files,
    )?;
    write_scaffold_file(
        &docs_dir.join(DOCS_ZH_DIR_NAME).join(README_NAME),
        SCAFFOLD_DOCS_ZH_MD,
        created_files,
    )?;
    write_scaffold_file(
        &project_dir.join(GITIGNORE_NAME),
        SCAFFOLD_GITIGNORE,
        created_files,
    )?;
    write_scaffold_file(&project_dir.join(README_NAME), &readme, created_files)?;
    Ok(())
}
