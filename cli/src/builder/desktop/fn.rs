use super::*;

/// Stages compiled desktop binaries, emits the native platform icon, and optionally writes a `.tar.gz` or `.zip` archive.
///
/// # Arguments
///
/// - `DesktopTargetKind` - Desktop or terminal platform kind.
/// - `&[PathBuf]` - Compiled executable paths to copy into `out_dir`.
/// - `&Path` - Destination staging directory.
/// - `Option<&Path>` - Optional custom source PNG icon override.
/// - `Option<&Path>` - Optional archive output path (`.tar.gz` or `.zip`).
///
/// # Returns
///
/// - `io::Result<(Vec<PathBuf>, Option<PathBuf>, Option<PathBuf>)>` - Tuple of `(staged_files, icon_path, archive_path)`.
pub fn stage_desktop_artifacts(
    target: DesktopTargetKind,
    binary_paths: &[PathBuf],
    out_dir: &Path,
    custom_icon: Option<&Path>,
    archive_path: Option<&Path>,
) -> io::Result<(Vec<PathBuf>, Option<PathBuf>, Option<PathBuf>)> {
    fs::create_dir_all(out_dir)?;
    let mut staged_files: Vec<PathBuf> = Vec::with_capacity(binary_paths.len() + 1);
    for bin_path in binary_paths.iter() {
        if !bin_path.is_file() {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("{ERR_DESKTOP_BINARY_MISSING}: {}", bin_path.display()),
            ));
        }
        let file_name: &OsStr = bin_path.file_name().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                format!("{ERR_DESKTOP_BINARY_MISSING}: {}", bin_path.display()),
            )
        })?;
        let dest_path: PathBuf = out_dir.join(file_name);
        let _: u64 = fs::copy(bin_path, &dest_path)?;
        preserve_executable_permissions(bin_path, &dest_path)?;
        staged_files.push(dest_path);
    }
    let icon_written: Option<PathBuf> = match target {
        DesktopTargetKind::Macos => {
            let icon_dest: PathBuf = out_dir.join(DESKTOP_ICON_MACOS);
            write_icon_icns(&icon_dest, custom_icon)?;
            staged_files.push(icon_dest.clone());
            Some(icon_dest)
        }
        DesktopTargetKind::Windows => {
            let icon_dest: PathBuf = out_dir.join(DESKTOP_ICON_WINDOWS);
            write_icon_ico(&icon_dest, custom_icon)?;
            staged_files.push(icon_dest.clone());
            Some(icon_dest)
        }
        DesktopTargetKind::Linux => {
            let linux_icons: Vec<PathBuf> = write_linux_desktop_icons(out_dir, custom_icon)?;
            staged_files.extend(linux_icons);
            let desktop_entry: PathBuf = out_dir.join(DESKTOP_LINUX_ENTRY_FILE);
            fs::write(&desktop_entry, DESKTOP_LINUX_ENTRY_BODY)?;
            staged_files.push(desktop_entry);
            Some(out_dir.join(DESKTOP_ICON_LINUX))
        }
        DesktopTargetKind::Tui | DesktopTargetKind::Cli => None,
    };
    let archive_written: Option<PathBuf> = if let Some(dest) = archive_path {
        let _: u64 = archive_directory_auto(out_dir, dest, None)?;
        Some(dest.to_path_buf())
    } else {
        None
    };
    Ok((staged_files, icon_written, archive_written))
}

/// Builds, optionally smoke-tests and AI-schema-verifies, stages, and archives a desktop or terminal client.
///
/// # Arguments
///
/// - `&DesktopBuildConfig` - Desktop build and packaging configuration.
///
/// # Returns
///
/// - `io::Result<DesktopBuildReport>` - Structured build report with staged files, icon, archive, and elapsed duration.
pub fn build_desktop_client(config: &DesktopBuildConfig) -> io::Result<DesktopBuildReport> {
    let started: SystemTime = SystemTime::now();
    let repo_root: &Path = config.get_repo_root().as_path();
    let target: DesktopTargetKind = config.get_target();
    let meta: DesktopPackageMeta =
        resolve_desktop_package_meta(repo_root, config.try_get_package().as_deref(), target)?;
    let version: String = match config.try_get_version() {
        Some(explicit) if !explicit.trim().is_empty() => explicit.trim().to_string(),
        _ => meta.version.clone(),
    };
    let bundle_cli: bool =
        config.get_include_cli() && meta.has_cli_member && meta.package_name != DESKTOP_CLI_PACKAGE;
    let mut app_cargo_args: Vec<String> = vec![DESKTOP_ARG_BUILD.to_string()];
    if config.get_release() {
        app_cargo_args.push(DESKTOP_ARG_RELEASE.to_string());
    }
    if let Some(triple) = config.try_get_target_triple() {
        app_cargo_args.push(DESKTOP_ARG_TARGET.to_string());
        app_cargo_args.push(triple.clone());
    }
    app_cargo_args.push(DESKTOP_ARG_PACKAGE.to_string());
    app_cargo_args.push(meta.package_name.clone());
    if !config.get_features().is_empty() {
        app_cargo_args.push(DESKTOP_ARG_FEATURES.to_string());
        app_cargo_args.push(config.get_features().join(","));
    }
    let mut app_build_cmd: Command = Command::new(DESKTOP_BIN_CARGO);
    let _: &mut Command = app_build_cmd.current_dir(repo_root).args(&app_cargo_args);
    run_desktop_command(&mut app_build_cmd)?;
    if bundle_cli {
        let mut cli_cargo_args: Vec<String> = vec![DESKTOP_ARG_BUILD.to_string()];
        if config.get_release() {
            cli_cargo_args.push(DESKTOP_ARG_RELEASE.to_string());
        }
        if let Some(triple) = config.try_get_target_triple() {
            cli_cargo_args.push(DESKTOP_ARG_TARGET.to_string());
            cli_cargo_args.push(triple.clone());
        }
        cli_cargo_args.push(DESKTOP_ARG_PACKAGE.to_string());
        cli_cargo_args.push(DESKTOP_CLI_PACKAGE.to_string());
        let mut cli_build_cmd: Command = Command::new(DESKTOP_BIN_CARGO);
        let _: &mut Command = cli_build_cmd.current_dir(repo_root).args(&cli_cargo_args);
        run_desktop_command(&mut cli_build_cmd)?;
    }
    let profile_dir: &str = if config.get_release() {
        DESKTOP_PROFILE_RELEASE
    } else {
        DESKTOP_PROFILE_DEBUG
    };
    let bin_root: PathBuf = match config.try_get_target_triple() {
        Some(triple) => meta.target_dir.join(triple).join(profile_dir),
        None => meta.target_dir.join(profile_dir),
    };
    let suffix: &str = target.exe_suffix();
    let app_bin: PathBuf = bin_root.join(format!("{}{suffix}", meta.bin_name));
    if !app_bin.is_file() {
        return Err(Error::new(
            ErrorKind::NotFound,
            format!("{ERR_DESKTOP_BINARY_MISSING}: {}", app_bin.display()),
        ));
    }
    let mut binaries: Vec<PathBuf> = vec![app_bin.clone()];
    let cli_bin: Option<PathBuf> = if bundle_cli {
        let candidate: PathBuf = bin_root.join(format!("{DESKTOP_CLI_BIN_NAME}{suffix}"));
        if !candidate.is_file() {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("{ERR_DESKTOP_BINARY_MISSING}: {}", candidate.display()),
            ));
        }
        binaries.push(candidate.clone());
        Some(candidate)
    } else {
        None
    };
    let ai_schema_clean: bool = if config.get_release() && config.get_verify_ai_schema() {
        let _: AiSchemaScanReport = verify_no_ai_schema_leak(&app_bin)?;
        true
    } else {
        false
    };
    let smoke_passed: bool = if config.get_smoke() {
        run_desktop_smoke_checks(repo_root, target, &app_bin, cli_bin.as_deref())?;
        true
    } else {
        false
    };
    let out_dir: PathBuf = resolve_desktop_path(repo_root, config.get_out_dir());
    let archive_dest: Option<PathBuf> = config
        .try_get_archive_path()
        .as_ref()
        .map(|rel: &PathBuf| resolve_desktop_path(repo_root, rel));
    let (mut staged_files, icon_path, _): (Vec<PathBuf>, Option<PathBuf>, Option<PathBuf>) =
        stage_desktop_artifacts(
            target,
            &binaries,
            &out_dir,
            config.try_get_icon_path().as_deref(),
            None,
        )?;
    let marker: PathBuf = out_dir.join(PACKAGE_VERSION_FILE);
    fs::write(&marker, &version)?;
    staged_files.push(marker);
    if let Some(dest) = archive_dest.as_deref() {
        let _: u64 = archive_directory_auto(&out_dir, dest, None)?;
    }
    let elapsed_ms: u64 = started
        .elapsed()
        .map(|dur: Duration| dur.as_millis() as u64)
        .unwrap_or(0);
    Ok(DesktopBuildReport {
        platform: target.platform_label().to_string(),
        package: meta.package_name,
        version,
        out_dir,
        staged_files,
        icon_path,
        archive_path: archive_dest,
        smoke_passed,
        ai_schema_clean,
        elapsed_ms,
    })
}

/// Resolves workspace package name, binary stem, dynamic version, and target directory via `cargo metadata`.
///
/// # Arguments
///
/// - `&Path` - Repository or crate root directory.
/// - `Option<&str>` - Optional explicit `--package` override.
/// - `DesktopTargetKind` - Target platform kind.
///
/// # Returns
///
/// - `io::Result<DesktopPackageMeta>` - Resolved desktop package metadata.
fn resolve_desktop_package_meta(
    repo_root: &Path,
    explicit_package: Option<&str>,
    target: DesktopTargetKind,
) -> io::Result<DesktopPackageMeta> {
    let output: Output = Command::new(DESKTOP_BIN_CARGO)
        .current_dir(repo_root)
        .args([
            DESKTOP_ARG_METADATA,
            DESKTOP_ARG_NO_DEPS,
            DESKTOP_ARG_FORMAT_VERSION,
            "1",
        ])
        .output()?;
    if !output.status.success() {
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(Error::other(format!("{ERR_DESKTOP_METADATA}: {stderr}")));
    }
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    let root_val: Value = from_str(&stdout)
        .map_err(|err: serde_json::Error| Error::new(ErrorKind::InvalidData, err.to_string()))?;
    let packages: &Vec<Value> = root_val
        .get(DESKTOP_META_PACKAGES)
        .and_then(Value::as_array)
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_DESKTOP_METADATA))?;
    let has_cli_member: bool = packages.iter().any(|pkg: &Value| {
        pkg.get(DESKTOP_META_NAME).and_then(Value::as_str) == Some(DESKTOP_CLI_PACKAGE)
    });
    let preferred_name: &str = match explicit_package {
        Some(name) if !name.trim().is_empty() => name.trim(),
        _ if target == DesktopTargetKind::Cli => DESKTOP_CLI_PACKAGE,
        _ => DESKTOP_DEFAULT_APP_PACKAGE,
    };
    let selected: &Value = packages
        .iter()
        .find(|pkg: &&Value| {
            pkg.get(DESKTOP_META_NAME).and_then(Value::as_str) == Some(preferred_name)
        })
        .or_else(|| {
            if explicit_package.is_none() {
                packages.iter().find(|pkg: &&Value| has_bin_target(pkg))
            } else {
                None
            }
        })
        .ok_or_else(|| {
            Error::new(
                ErrorKind::NotFound,
                format!("{ERR_DESKTOP_METADATA}: {preferred_name}"),
            )
        })?;
    let package_name: String = selected
        .get(DESKTOP_META_NAME)
        .and_then(Value::as_str)
        .unwrap_or(preferred_name)
        .to_string();
    let version: String = selected
        .get(DESKTOP_META_VERSION)
        .and_then(Value::as_str)
        .unwrap_or(DESKTOP_FALLBACK_VERSION)
        .to_string();
    let bin_name: String = resolve_primary_bin_name(selected, &package_name);
    let target_dir: PathBuf = match env::var_os(DESKTOP_ENV_TARGET_DIR) {
        Some(val) if !val.is_empty() => PathBuf::from(val),
        _ => root_val
            .get(DESKTOP_META_TARGET_DIR)
            .and_then(Value::as_str)
            .map(PathBuf::from)
            .unwrap_or_else(|| repo_root.join(DESKTOP_TARGET_DIR_NAME)),
    };
    Ok(DesktopPackageMeta {
        package_name,
        bin_name,
        version,
        target_dir,
        has_cli_member,
    })
}

/// Checks whether a `cargo metadata` package object defines at least one binary target.
///
/// # Arguments
///
/// - `&Value` - Package JSON node.
///
/// # Returns
///
/// - `bool` - `true` when the package exposes a `bin` target.
fn has_bin_target(pkg: &Value) -> bool {
    pkg.get(DESKTOP_META_TARGETS)
        .and_then(Value::as_array)
        .map(|targets: &Vec<Value>| {
            targets.iter().any(|item: &Value| {
                item.get(DESKTOP_META_KIND)
                    .and_then(Value::as_array)
                    .map(|kinds: &Vec<Value>| {
                        kinds
                            .iter()
                            .any(|kind_val: &Value| kind_val.as_str() == Some("bin"))
                    })
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

/// Extracts the primary binary target name from a `cargo metadata` package node.
///
/// # Arguments
///
/// - `&Value` - Package JSON node.
/// - `&str` - Fallback package name.
///
/// # Returns
///
/// - `String` - Executable binary stem.
fn resolve_primary_bin_name(pkg: &Value, fallback: &str) -> String {
    if let Some(targets) = pkg.get(DESKTOP_META_TARGETS).and_then(Value::as_array) {
        for item in targets.iter() {
            let is_bin: bool = item
                .get(DESKTOP_META_KIND)
                .and_then(Value::as_array)
                .map(|kinds: &Vec<Value>| {
                    kinds
                        .iter()
                        .any(|kind_val: &Value| kind_val.as_str() == Some("bin"))
                })
                .unwrap_or(false);
            if is_bin && let Some(name) = item.get(DESKTOP_META_NAME).and_then(Value::as_str) {
                return name.to_string();
            }
        }
    }
    fallback.to_string()
}

/// Runs post-build headless smoke verification for the desktop app and optional CLI binary.
///
/// # Arguments
///
/// - `&Path` - Working directory for smoke execution.
/// - `DesktopTargetKind` - Target platform kind.
/// - `&Path` - Compiled primary executable path.
/// - `Option<&Path>` - Optional compiled `euv` CLI binary path.
///
/// # Returns
///
/// - `io::Result<()>` - Smoke verification status.
fn run_desktop_smoke_checks(
    repo_root: &Path,
    target: DesktopTargetKind,
    app_bin: &Path,
    cli_bin: Option<&Path>,
) -> io::Result<()> {
    let mut app_cmd: Command = Command::new(app_bin);
    let _: &mut Command = app_cmd.current_dir(repo_root);
    if target == DesktopTargetKind::Cli {
        let _: &mut Command = app_cmd.arg(DESKTOP_SMOKE_DOCTOR);
    } else {
        let _: &mut Command = app_cmd.args([DESKTOP_SMOKE_HEADLESS, DESKTOP_SMOKE_SOFTWARE]);
    }
    run_desktop_command(&mut app_cmd)?;
    if let Some(cli_path) = cli_bin {
        let mut cli_cmd: Command = Command::new(cli_path);
        let _: &mut Command = cli_cmd.current_dir(repo_root).arg(DESKTOP_SMOKE_DOCTOR);
        run_desktop_command(&mut cli_cmd)?;
    }
    Ok(())
}

/// Preserves executable file permission bits when copying compiled binaries into `out_dir`.
///
/// # Arguments
///
/// - `&Path` - Source compiled binary path.
/// - `&Path` - Destination staged binary path.
///
/// # Returns
///
/// - `io::Result<()>` - Permission synchronization status.
fn preserve_executable_permissions(src: &Path, dst: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        let perms: Permissions = fs::metadata(src)?.permissions();
        fs::set_permissions(dst, perms)?;
    }
    #[cfg(not(unix))]
    {
        let _: (&Path, &Path) = (src, dst);
    }
    Ok(())
}

/// Resolves a potentially relative path against `repo_root`.
///
/// # Arguments
///
/// - `&Path` - Repository root directory.
/// - `&Path` - Candidate path.
///
/// # Returns
///
/// - `PathBuf` - Resolved path.
fn resolve_desktop_path(repo_root: &Path, candidate: &Path) -> PathBuf {
    if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        repo_root.join(candidate)
    }
}

/// Executes an external command with streaming inherited stdio and verifies exit success.
///
/// # Arguments
///
/// - `&mut Command` - Configured command to run.
///
/// # Returns
///
/// - `io::Result<()>` - Ok on zero exit status, error otherwise.
fn run_desktop_command(cmd: &mut Command) -> io::Result<()> {
    let status: ExitStatus = cmd
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(Error::other(format!("{ERR_DESKTOP_CMD_FAILED}: {status}")))
    }
}
