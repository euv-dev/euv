use super::*;

/// Strict argument parsing and usage formatting for the `euv-docs` CLI.
impl DocsCliCommand {
    /// Consumes the required value argument following a flag, rejecting missing, empty, or flag-like (`-*`) values.
    ///
    /// # Arguments
    ///
    /// - `&'a [String]` - Full CLI argument slice (`argv`).
    /// - `&mut usize` - Current parser cursor index (incremented on success).
    /// - `&str` - Flag name used in diagnostics.
    ///
    /// # Returns
    ///
    /// - `Result<&'a str, String>` - Consumed flag value or descriptive error message.
    fn consume_flag_value<'a>(
        args: &'a [String],
        idx: &mut usize,
        flag: &str,
    ) -> Result<&'a str, String> {
        let Some(val) = args.get(*idx + 1) else {
            return Err(format!("{CLI_ERR_MISSING_VALUE}: {flag}"));
        };
        if val.is_empty() || val.starts_with('-') {
            return Err(format!("{CLI_ERR_MISSING_VALUE}: {flag}"));
        }
        *idx += 1;
        Ok(val.as_str())
    }

    /// Parses `euv-docs` CLI arguments strictly, rejecting missing values, unknown flags, extra positionals, and build/viewer conflicts.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Full CLI argument slice including `argv[0]`.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Parsed command variant or human-readable error message.
    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut src_dir: Option<PathBuf> = None;
        let mut out_dir: PathBuf = PathBuf::from(CLI_DEFAULT_OUT_DIR);
        let mut out_dir_set: bool = false;
        let mut title_override: Option<String> = None;
        let mut base_url: String = String::new();
        let mut locale_filter: Option<String> = None;
        let mut saw_build_flag: bool = false;
        let mut saw_viewer_flag: bool = false;
        let mut release_mode: bool = true;
        let mut force_static_html: bool = false;
        let mut headless: bool = false;
        let mut interactive: bool = false;
        let mut idx: usize = 1;
        while idx < args.len() {
            let arg: &str = args[idx].as_str();
            if arg == CLI_FLAG_HELP_SHORT || arg == CLI_FLAG_HELP_LONG {
                return Ok(Self::Help);
            }
            if arg == CLI_FLAG_VERSION_SHORT || arg == CLI_FLAG_VERSION_LONG {
                return Ok(Self::Version);
            }
            if arg == DOCS_FLAG_GENERATE {
                saw_build_flag = true;
                if let Some(dir_val) = args.get(idx + 1)
                    && !dir_val.starts_with('-')
                {
                    if src_dir.is_some() {
                        return Err(format!("{CLI_ERR_EXTRA_POSITIONAL}: {dir_val}"));
                    }
                    src_dir = Some(PathBuf::from(dir_val));
                    idx += 1;
                }
                if let Some(out_val) = args.get(idx + 1)
                    && !out_val.starts_with('-')
                {
                    if out_dir_set {
                        return Err(format!("{CLI_ERR_EXTRA_POSITIONAL}: {out_val}"));
                    }
                    out_dir = PathBuf::from(out_val);
                    out_dir_set = true;
                    idx += 1;
                }
            } else if arg == CLI_FLAG_OUT {
                saw_build_flag = true;
                let val: &str = Self::consume_flag_value(args, &mut idx, CLI_FLAG_OUT)?;
                out_dir = PathBuf::from(val);
                out_dir_set = true;
            } else if let Some(val) = arg.strip_prefix(CLI_FLAG_OUT_PREFIX) {
                saw_build_flag = true;
                if val.is_empty() {
                    return Err(format!("{CLI_ERR_MISSING_VALUE}: {CLI_FLAG_OUT}"));
                }
                out_dir = PathBuf::from(val);
                out_dir_set = true;
            } else if arg == CLI_FLAG_TITLE {
                let val: &str = Self::consume_flag_value(args, &mut idx, CLI_FLAG_TITLE)?;
                title_override = Some(val.to_string());
            } else if let Some(val) = arg.strip_prefix(CLI_FLAG_TITLE_PREFIX) {
                if val.is_empty() {
                    return Err(format!("{CLI_ERR_MISSING_VALUE}: {CLI_FLAG_TITLE}"));
                }
                title_override = Some(val.to_string());
            } else if arg == CLI_FLAG_BASE {
                saw_build_flag = true;
                let val: &str = Self::consume_flag_value(args, &mut idx, CLI_FLAG_BASE)?;
                base_url = val.to_string();
            } else if let Some(val) = arg.strip_prefix(CLI_FLAG_BASE_PREFIX) {
                saw_build_flag = true;
                base_url = val.to_string();
            } else if arg == DOCS_FLAG_LOCALE {
                saw_build_flag = true;
                let val: &str = Self::consume_flag_value(args, &mut idx, DOCS_FLAG_LOCALE)?;
                locale_filter = Some(val.to_string());
            } else if let Some(val) = arg.strip_prefix(CLI_FLAG_LOCALE_PREFIX) {
                saw_build_flag = true;
                if val.is_empty() {
                    return Err(format!("{CLI_ERR_MISSING_VALUE}: {DOCS_FLAG_LOCALE}"));
                }
                locale_filter = Some(val.to_string());
            } else if arg == DOCS_FLAG_RELEASE {
                saw_build_flag = true;
                release_mode = true;
            } else if arg == DOCS_FLAG_DEBUG {
                saw_build_flag = true;
                release_mode = false;
            } else if arg == DOCS_FLAG_STATIC_HTML {
                saw_build_flag = true;
                force_static_html = true;
            } else if arg == DOCS_FLAG_HEADLESS {
                saw_viewer_flag = true;
                headless = true;
            } else if arg == DOCS_FLAG_INTERACTIVE {
                saw_viewer_flag = true;
                interactive = true;
            } else if arg.starts_with('-') {
                return Err(format!("{CLI_ERR_UNKNOWN_FLAG}: {arg}"));
            } else if src_dir.is_none() {
                src_dir = Some(PathBuf::from(arg));
            } else {
                return Err(format!("{CLI_ERR_EXTRA_POSITIONAL}: {arg}"));
            }
            idx += 1;
        }
        if saw_build_flag && saw_viewer_flag {
            return Err(CLI_ERR_CONFLICT_BUILD_VIEWER.to_string());
        }
        if headless && interactive {
            return Err(CLI_ERR_CONFLICT_VIEWER_MODES.to_string());
        }
        let resolved_src: PathBuf = src_dir.unwrap_or_else(|| PathBuf::from(CLI_DEFAULT_DOCS_DIR));
        if saw_build_flag {
            Ok(Self::Build(DocsCliBuildArgs {
                src_dir: resolved_src,
                out_dir,
                title: title_override,
                base_url,
                locale_filter,
                release_mode,
                force_static_html,
            }))
        } else {
            Ok(Self::View(DocsCliViewArgs {
                src_dir: resolved_src,
                title: title_override,
                headless,
                interactive,
            }))
        }
    }

    /// Formats complete CLI usage help text documenting all build and viewer options.
    ///
    /// # Arguments
    ///
    /// - `&str` - Package semantic version string.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted help text for stdout.
    #[must_use]
    pub fn usage(version: &str) -> String {
        format!("euv-docs {version} - {CLI_USAGE_BODY}")
    }
}
