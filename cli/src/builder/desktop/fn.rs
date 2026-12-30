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
pub(crate) fn stage_desktop_artifacts(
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
            let mut manifests_written: Vec<PathBuf> = Vec::new();
            for bin_path in binary_paths.iter() {
                if let Some(name) = bin_path.file_name().and_then(OsStr::to_str)
                    && name
                        .to_ascii_lowercase()
                        .ends_with(DESKTOP_EXE_SUFFIX_WINDOWS)
                {
                    let stem: &str = name
                        .strip_suffix(DESKTOP_EXE_SUFFIX_WINDOWS)
                        .or_else(|| name.strip_suffix(".EXE"))
                        .unwrap_or(name);
                    let manifest_spec: DesktopInstallerSpec = DesktopInstallerSpec {
                        app_name: default_display_app_name(stem),
                        bundle_id: format!(
                            "{DESKTOP_DEFAULT_BUNDLE_PREFIX}{}",
                            sanitize_deb_package_name(stem)
                        ),
                        bin_name: stem.to_string(),
                        version: WINDOWS_DEFAULT_ASSEMBLY_VERSION.to_string(),
                        arch_label: DESKTOP_ARCH_X86_64.to_string(),
                        deb_arch: DESKTOP_DEB_ARCH_AMD64.to_string(),
                        include_cli: false,
                    };
                    let manifest_path: PathBuf =
                        out_dir.join(format!("{name}{WINDOWS_MANIFEST_SUFFIX}"));
                    fs::write(&manifest_path, render_windows_app_manifest(&manifest_spec))?;
                    manifests_written.push(manifest_path);
                }
            }
            staged_files.extend(manifests_written);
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

/// Resolves the macOS deployment target (`"10.15"` for Intel `x86_64`, `"11.0"` for Apple Silicon) from a Rust target triple or architecture label.
///
/// # Arguments
///
/// - `Option<&str>` - Optional Rust target triple or architecture string.
///
/// # Returns
///
/// - `&'static str` - Minimum macOS deployment version string.
#[must_use]
pub(crate) fn macos_deployment_target_for_arch(arch_or_triple: Option<&str>) -> &'static str {
    if arch_or_triple.is_some_and(|val: &str| val.contains(DESKTOP_ARCH_X86_64)) {
        MACOS_MIN_SYSTEM_VERSION_X86_64
    } else {
        MACOS_MIN_SYSTEM_VERSION
    }
}

/// Computes backward-compatible Cargo invocation settings (subcommand, optional target override, and environment variables) for desktop builds.
///
/// # Arguments
///
/// - `DesktopTargetKind` - Target desktop platform kind.
/// - `Option<&str>` - Optional explicit Rust target triple.
/// - `Option<&str>` - Existing `RUSTFLAGS` environment variable value.
/// - `Option<&str>` - Existing `MACOSX_DEPLOYMENT_TARGET` environment variable value.
/// - `Option<&str>` - Optional `EUV_LINUX_GLIBC` version ceiling (for example `"2.28"`).
///
/// # Returns
///
/// - `(String, Option<String>, Vec<(String, String)>)` - Cargo subcommand (`"build"` or `"zigbuild"`), effective `--target` argument, and compatibility environment overrides.
#[must_use]
pub(crate) fn resolve_desktop_compat_build_plan(
    target: DesktopTargetKind,
    triple: Option<&str>,
    existing_rustflags: Option<&str>,
    existing_macos_min: Option<&str>,
    linux_glibc: Option<&str>,
) -> (String, Option<String>, Vec<(String, String)>) {
    let mut subcmd: String = DESKTOP_ARG_BUILD.to_string();
    let mut target_arg: Option<String> = triple.map(str::to_string);
    let mut envs: Vec<(String, String)> = Vec::new();
    match target {
        DesktopTargetKind::Macos => {
            let has_override: bool =
                existing_macos_min.is_some_and(|val: &str| !val.trim().is_empty());
            if !has_override {
                let min_os: &str = macos_deployment_target_for_arch(triple);
                envs.push((ENV_MACOSX_DEPLOYMENT_TARGET.to_string(), min_os.to_string()));
            }
        }
        DesktopTargetKind::Windows => {
            let is_msvc: bool =
                triple.is_none_or(|t: &str| t.ends_with(DESKTOP_TRIPLE_MSVC_SUFFIX));
            if is_msvc {
                let base: &str = existing_rustflags.map(str::trim).unwrap_or("");
                if !base.contains(DESKTOP_WIN_CRT_STATIC_TOKEN) {
                    let next_flags: String = if base.is_empty() {
                        DESKTOP_WIN_CRT_STATIC_FLAG.to_string()
                    } else {
                        format!("{base} {DESKTOP_WIN_CRT_STATIC_FLAG}")
                    };
                    envs.push((ENV_DESKTOP_RUSTFLAGS.to_string(), next_flags));
                }
            }
        }
        DesktopTargetKind::Linux => {
            let glibc_opt: Option<&str> = linux_glibc
                .map(str::trim)
                .filter(|val: &&str| !val.is_empty());
            if let (Some(glibc), Some(raw_triple)) = (glibc_opt, triple)
                && raw_triple.ends_with(DESKTOP_TRIPLE_LINUX_GNU_SUFFIX)
            {
                subcmd = DESKTOP_ARG_ZIGBUILD.to_string();
                target_arg = Some(format!("{raw_triple}.{glibc}"));
            }
        }
        DesktopTargetKind::Tui | DesktopTargetKind::Cli => {}
    }
    (subcmd, target_arg, envs)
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
pub(crate) fn build_desktop_client(config: &DesktopBuildConfig) -> io::Result<DesktopBuildReport> {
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
    let existing_rf: Option<String> = env::var(ENV_DESKTOP_RUSTFLAGS).ok();
    let existing_macos_min: Option<String> = env::var(ENV_MACOSX_DEPLOYMENT_TARGET).ok();
    let linux_glibc: Option<String> = env::var(ENV_LINUX_GLIBC).ok();
    let (cargo_subcmd, effective_target, compat_envs): (
        String,
        Option<String>,
        Vec<(String, String)>,
    ) = resolve_desktop_compat_build_plan(
        target,
        config.try_get_target_triple().as_deref(),
        existing_rf.as_deref(),
        existing_macos_min.as_deref(),
        linux_glibc.as_deref(),
    );
    let mut app_cargo_args: Vec<String> = vec![cargo_subcmd.clone()];
    if config.get_release() {
        app_cargo_args.push(DESKTOP_ARG_RELEASE.to_string());
    }
    if let Some(triple) = effective_target.as_ref() {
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
    let _: &mut Command = app_build_cmd
        .current_dir(repo_root)
        .args(&app_cargo_args)
        .env(ENV_DESKTOP_BUILD_VERSION, &version);
    for (env_k, env_v) in compat_envs.iter() {
        let _: &mut Command = app_build_cmd.env(env_k, env_v);
    }
    run_desktop_command(&mut app_build_cmd)?;
    if bundle_cli {
        let mut cli_cargo_args: Vec<String> = vec![cargo_subcmd];
        if config.get_release() {
            cli_cargo_args.push(DESKTOP_ARG_RELEASE.to_string());
        }
        if let Some(triple) = effective_target.as_ref() {
            cli_cargo_args.push(DESKTOP_ARG_TARGET.to_string());
            cli_cargo_args.push(triple.clone());
        }
        cli_cargo_args.push(DESKTOP_ARG_PACKAGE.to_string());
        cli_cargo_args.push(DESKTOP_CLI_PACKAGE.to_string());
        let mut cli_build_cmd: Command = Command::new(DESKTOP_BIN_CARGO);
        let _: &mut Command = cli_build_cmd
            .current_dir(repo_root)
            .args(&cli_cargo_args)
            .env(ENV_DESKTOP_BUILD_VERSION, &version);
        for (env_k, env_v) in compat_envs.iter() {
            let _: &mut Command = cli_build_cmd.env(env_k, env_v);
        }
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
    let installer_written: Option<PathBuf> =
        if config.get_installer() && target.default_installer_ext().is_some() {
            let inst_spec: DesktopInstallerSpec =
                resolve_desktop_installer_spec(config, &meta, &version, bundle_cli);
            let explicit_inst: Option<PathBuf> = config
                .try_get_installer_path()
                .as_ref()
                .map(|rel: &PathBuf| resolve_desktop_path(repo_root, rel));
            build_desktop_installer(
                target,
                &inst_spec,
                &binaries,
                icon_path.as_deref(),
                &out_dir,
                explicit_inst.as_deref(),
            )?
        } else {
            None
        };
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
        installer_path: installer_written,
        smoke_passed,
        ai_schema_clean,
        elapsed_ms,
    })
}

/// Resolves the canonical desktop release architecture label (`arm64`, `aarch64`, or `x86_64`) from a target kind and optional Rust triple.
///
/// # Arguments
///
/// - `DesktopTargetKind` - Target desktop platform kind.
/// - `Option<&str>` - Optional explicit Rust target triple.
///
/// # Returns
///
/// - `&'static str` - Canonical architecture label string.
#[must_use]
pub(crate) fn resolve_desktop_arch_label(
    target: DesktopTargetKind,
    target_triple: Option<&str>,
) -> &'static str {
    let is_arm64: bool = match target_triple {
        Some(triple) => {
            triple.contains(DESKTOP_ARCH_AARCH64) || triple.contains(DESKTOP_ARCH_ARM64)
        }
        None => cfg!(target_arch = "aarch64"),
    };
    if is_arm64 {
        match target {
            DesktopTargetKind::Macos => DESKTOP_ARCH_ARM64,
            _ => DESKTOP_ARCH_AARCH64,
        }
    } else {
        DESKTOP_ARCH_X86_64
    }
}

/// Resolves the Debian package architecture identifier (`amd64` or `arm64`) from an optional Rust triple.
///
/// # Arguments
///
/// - `Option<&str>` - Optional explicit Rust target triple.
///
/// # Returns
///
/// - `&'static str` - Debian architecture label (`amd64` or `arm64`).
#[must_use]
pub(crate) fn resolve_deb_arch(target_triple: Option<&str>) -> &'static str {
    let is_arm64: bool = match target_triple {
        Some(triple) => {
            triple.contains(DESKTOP_ARCH_AARCH64) || triple.contains(DESKTOP_ARCH_ARM64)
        }
        None => cfg!(target_arch = "aarch64"),
    };
    if is_arm64 {
        DESKTOP_DEB_ARCH_ARM64
    } else {
        DESKTOP_DEB_ARCH_AMD64
    }
}

/// Computes the canonical native PC installer filename for `target` and `spec`.
///
/// # Arguments
///
/// - `DesktopTargetKind` - Desktop target platform kind.
/// - `&DesktopInstallerSpec` - Resolved desktop installer specification.
///
/// # Returns
///
/// - `Option<String>` - Installer filename (`.dmg`, `-setup.exe`, `.deb`) or `None` for terminal targets.
#[must_use]
pub(crate) fn resolve_desktop_installer_filename(
    target: DesktopTargetKind,
    spec: &DesktopInstallerSpec,
) -> Option<String> {
    let compact_name: String = compact_app_stem(spec.get_app_name());
    let deb_name: String = sanitize_deb_package_name(spec.get_app_name());
    match target {
        DesktopTargetKind::Macos => Some(format!(
            "{compact_name}-{}-macos-{}.{DESKTOP_INSTALLER_EXT_MACOS}",
            spec.get_version(),
            spec.get_arch_label()
        )),
        DesktopTargetKind::Windows => Some(format!(
            "{compact_name}-{}-windows-{}-setup.{DESKTOP_INSTALLER_EXT_WINDOWS}",
            spec.get_version(),
            spec.get_arch_label()
        )),
        DesktopTargetKind::Linux => Some(format!(
            "{deb_name}-{}-linux-{}.{DESKTOP_INSTALLER_EXT_LINUX}",
            spec.get_version(),
            spec.get_deb_arch()
        )),
        DesktopTargetKind::Tui | DesktopTargetKind::Cli => None,
    }
}

/// Renders a valid macOS `Contents/Info.plist` XML document for a desktop `.app` bundle.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
///
/// # Returns
///
/// - `String` - Complete Apple XML property list string.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn render_macos_info_plist(spec: &DesktopInstallerSpec) -> String {
    MACOS_INFO_PLIST_TEMPLATE
        .replace(
            DESKTOP_PLACEHOLDER_APP_NAME,
            &xml_escape_attr(spec.get_app_name()),
        )
        .replace(
            DESKTOP_PLACEHOLDER_BIN_NAME,
            &xml_escape_attr(spec.get_bin_name()),
        )
        .replace(DESKTOP_PLACEHOLDER_ICON_FILE, DESKTOP_ICON_MACOS)
        .replace(
            DESKTOP_PLACEHOLDER_BUNDLE_ID,
            &xml_escape_attr(spec.get_bundle_id()),
        )
        .replace(
            DESKTOP_PLACEHOLDER_VERSION,
            &xml_escape_attr(spec.get_version()),
        )
        .replace(
            DESKTOP_PLACEHOLDER_MIN_OS,
            macos_deployment_target_for_arch(Some(spec.get_arch_label().as_str())),
        )
}

/// Returns the safe ad-hoc-compatible non-sandboxed macOS entitlements XML property list.
///
/// # Returns
///
/// - `String` - Complete Apple XML entitlements property list string.
#[cfg(any(test, target_os = "macos"))]
#[must_use]
pub(crate) fn render_macos_entitlements_plist() -> String {
    MACOS_ENTITLEMENTS_PLIST_TEMPLATE.to_string()
}

/// Formats a SemVer string into a 4-part numeric Windows assembly version (`major.minor.patch.0`).
///
/// # Arguments
///
/// - `&str` - Semantic version string (for example `"0.73.31"` or `"1.2.3-rc.1"`).
///
/// # Returns
///
/// - `String` - Four-component numeric Windows assembly version string.
#[must_use]
fn normalize_windows_assembly_version(version: &str) -> String {
    let core_ver: &str = version.split(['-', '+']).next().unwrap_or("");
    let mut parts: Vec<u16> = core_ver
        .split('.')
        .filter_map(|seg: &str| seg.trim().parse::<u16>().ok())
        .take(4)
        .collect();
    if parts.is_empty() {
        return WINDOWS_DEFAULT_ASSEMBLY_VERSION.to_string();
    }
    while parts.len() < 4 {
        parts.push(0);
    }
    format!("{}.{}.{}.{}", parts[0], parts[1], parts[2], parts[3])
}

/// Renders a side-by-side Windows `<bin>.exe.manifest` declaring `asInvoker`, Win10/11 compatibility, PerMonitorV2 DPI, long paths, and UTF-8 code page.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
///
/// # Returns
///
/// - `String` - Complete Windows side-by-side XML application manifest.
#[must_use]
pub(crate) fn render_windows_app_manifest(spec: &DesktopInstallerSpec) -> String {
    let assembly_ver: String = normalize_windows_assembly_version(spec.get_version());
    WINDOWS_APP_MANIFEST_TEMPLATE
        .replace(DESKTOP_PLACEHOLDER_ASSEMBLY_VER, &assembly_ver)
        .replace(
            DESKTOP_PLACEHOLDER_BUNDLE_ID,
            &xml_escape_attr(spec.get_bundle_id()),
        )
        .replace(
            DESKTOP_PLACEHOLDER_APP_NAME,
            &xml_escape_attr(spec.get_app_name()),
        )
}

/// Stages a complete macOS `<AppName>.app` bundle directory containing `Info.plist`, executables, and `euv.icns`.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
/// - `&[PathBuf]` - Compiled Mach-O executables (`[app_bin, optional cli_bin]`).
/// - `&Path` - Staged `euv.icns` application icon path.
/// - `&Path` - Parent directory in which `<AppName>.app` is created.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Path to the created `.app` bundle directory.
#[cfg(any(test, target_os = "macos"))]
pub(crate) fn stage_macos_app_bundle(
    spec: &DesktopInstallerSpec,
    binaries: &[PathBuf],
    icon_icns: &Path,
    parent_dir: &Path,
) -> io::Result<PathBuf> {
    let app_bundle: PathBuf = parent_dir.join(format!("{}.app", spec.get_app_name()));
    if app_bundle.exists() {
        fs::remove_dir_all(&app_bundle)?;
    }
    let contents_dir: PathBuf = app_bundle.join("Contents");
    let macos_dir: PathBuf = contents_dir.join("MacOS");
    let resources_dir: PathBuf = contents_dir.join("Resources");
    fs::create_dir_all(&macos_dir)?;
    fs::create_dir_all(&resources_dir)?;
    for bin_path in binaries.iter() {
        let name: &OsStr = bin_path.file_name().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidInput,
                format!("{ERR_DESKTOP_BINARY_MISSING}: {}", bin_path.display()),
            )
        })?;
        let dest: PathBuf = macos_dir.join(name);
        let _: u64 = fs::copy(bin_path, &dest)?;
        preserve_executable_permissions(bin_path, &dest)?;
    }
    let _: u64 = fs::copy(icon_icns, resources_dir.join(DESKTOP_ICON_MACOS))?;
    fs::write(
        contents_dir.join("Info.plist"),
        render_macos_info_plist(spec),
    )?;
    Ok(app_bundle)
}

/// Renders a Linux FreeDesktop `.desktop` launcher entry for a packaged desktop application.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
///
/// # Returns
///
/// - `String` - `.desktop` file contents referencing `/usr/bin/<bin_name>` and hicolor icon name.
#[must_use]
pub(crate) fn render_linux_desktop_entry(spec: &DesktopInstallerSpec) -> String {
    let icon_name: String = sanitize_deb_package_name(spec.get_app_name());
    format!(
        concat!(
            "[Desktop Entry]\n",
            "Type=Application\n",
            "Name={app}\n",
            "Comment={app} native Rust desktop application\n",
            "Exec=/usr/bin/{bin}\n",
            "Icon={icon}\n",
            "Terminal=false\n",
            "Categories=Development;Utility;\n",
            "MimeType=x-scheme-handler/euv;\n",
            "StartupWMClass={bin}\n"
        ),
        app = spec.get_app_name(),
        bin = spec.get_bin_name(),
        icon = icon_name
    )
}

/// Renders a Debian `DEBIAN/control` metadata manifest for a `.deb` package.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
/// - `u64` - Total installed payload size in KiB.
///
/// # Returns
///
/// - `String` - RFC-compliant Debian control file text.
#[must_use]
pub(crate) fn render_linux_deb_control(spec: &DesktopInstallerSpec, installed_kb: u64) -> String {
    let deb_pkg: String = sanitize_deb_package_name(spec.get_app_name());
    let extra_deps: String = env::var(ENV_LINUX_DEB_EXTRA_DEPENDS)
        .ok()
        .map(|val: String| val.trim().to_string())
        .filter(|val: &String| !val.is_empty())
        .map_or_else(
            || DEB_DEFAULT_DEPENDS.to_string(),
            |extra: String| format!("{DEB_DEFAULT_DEPENDS}, {extra}"),
        );
    format!(
        concat!(
            "Package: {pkg}\n",
            "Version: {ver}\n",
            "Section: utils\n",
            "Priority: optional\n",
            "Architecture: {arch}\n",
            "Depends: {deps}\n",
            "Installed-Size: {kb}\n",
            "Maintainer: {maint}\n",
            "Description: {app} native desktop application\n",
            " Packaged directly by euv-cli with desktop launcher and hicolor icons.\n"
        ),
        pkg = deb_pkg,
        ver = spec.get_version(),
        arch = spec.get_deb_arch(),
        deps = extra_deps,
        kb = installed_kb.max(1),
        maint = DEB_DEFAULT_MAINTAINER,
        app = spec.get_app_name()
    )
}

/// Builds a pure-Rust RFC-compliant Debian `.deb` installer package without requiring external `dpkg-deb`.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
/// - `&[PathBuf]` - Compiled ELF executables installed into `/usr/bin/`.
/// - `&Path` - Staged 512px PNG icon installed into `/usr/share/icons/hicolor/512x512/apps/`.
/// - `&Path` - Destination `.deb` file path.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Written `.deb` file path.
pub(crate) fn build_linux_deb_package(
    spec: &DesktopInstallerSpec,
    binaries: &[PathBuf],
    icon_png: &Path,
    dest_deb: &Path,
) -> io::Result<PathBuf> {
    let deb_pkg: String = sanitize_deb_package_name(spec.get_app_name());
    let mut data_entries: Vec<TarEntryInput> = Vec::with_capacity(binaries.len() + 2);
    let mut total_bytes: u64 = 0;
    for bin_path in binaries.iter() {
        let file_name: String = bin_path
            .file_name()
            .and_then(OsStr::to_str)
            .ok_or_else(|| {
                Error::new(
                    ErrorKind::InvalidInput,
                    format!("{ERR_DESKTOP_BINARY_MISSING}: {}", bin_path.display()),
                )
            })?
            .to_string();
        let bytes: Vec<u8> = fs::read(bin_path)?;
        total_bytes = total_bytes.saturating_add(bytes.len() as u64);
        data_entries.push(TarEntryInput::new(
            format!("./usr/bin/{file_name}"),
            bytes,
            0o755,
            false,
        ));
    }
    let desktop_bytes: Vec<u8> = render_linux_desktop_entry(spec).into_bytes();
    total_bytes = total_bytes.saturating_add(desktop_bytes.len() as u64);
    data_entries.push(TarEntryInput::new(
        format!("./usr/share/applications/{deb_pkg}.desktop"),
        desktop_bytes,
        0o644,
        false,
    ));
    let icon_bytes: Vec<u8> = fs::read(icon_png)?;
    total_bytes = total_bytes.saturating_add(icon_bytes.len() as u64);
    data_entries.push(TarEntryInput::new(
        format!("./usr/share/icons/hicolor/512x512/apps/{deb_pkg}.png"),
        icon_bytes,
        0o644,
        false,
    ));
    let installed_kb: u64 = total_bytes.div_ceil(1024).max(1);
    let control_entries: Vec<TarEntryInput> = vec![
        TarEntryInput::new(
            "./control".to_string(),
            render_linux_deb_control(spec, installed_kb).into_bytes(),
            0o644,
            false,
        ),
        TarEntryInput::new(
            "./postinst".to_string(),
            DEB_POSTINST_SCRIPT.as_bytes().to_vec(),
            0o755,
            false,
        ),
    ];
    let control_gz: Vec<u8> = build_tar_gz_bytes(&control_entries)?;
    let data_tar: Vec<u8> = build_tar_bytes(&data_entries)?;
    let (data_member, data_payload): (&str, Vec<u8>) = compress_deb_data_tar(&data_tar);
    let mut deb_bytes: Vec<u8> = Vec::with_capacity(control_gz.len() + data_payload.len() + 256);
    deb_bytes.extend_from_slice(DEB_AR_MAGIC);
    append_ar_member(&mut deb_bytes, DEB_MEMBER_BINARY, DEB_FORMAT_VERSION);
    append_ar_member(&mut deb_bytes, DEB_MEMBER_CONTROL, &control_gz);
    append_ar_member(&mut deb_bytes, data_member, &data_payload);
    if let Some(parent) = dest_deb.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(dest_deb, &deb_bytes)?;
    Ok(dest_deb.to_path_buf())
}

/// Compresses a `.deb` `data.tar` payload with `xz` when installed, falling back to pure-Rust gzip otherwise.
///
/// # Arguments
///
/// - `&[u8]` - Uncompressed USTAR tar archive bytes.
///
/// # Returns
///
/// - `(&'static str, Vec<u8>)` - Debian archive member name (`data.tar.xz` or `data.tar.gz`) and compressed bytes.
pub(crate) fn compress_deb_data_tar(tar_bytes: &[u8]) -> (&'static str, Vec<u8>) {
    if let Ok(mut child) = Command::new("xz")
        .args(["-6", "-T0", "-c"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        let wrote: bool = child
            .stdin
            .take()
            .is_some_and(|mut stdin: ChildStdin| stdin.write_all(tar_bytes).is_ok());
        if wrote
            && let Ok(output) = child.wait_with_output()
            && output.status.success()
            && !output.stdout.is_empty()
        {
            return (DEB_MEMBER_DATA_XZ, output.stdout);
        }
    }
    (DEB_MEMBER_DATA, gzip_compress(tar_bytes))
}

/// Renders an Inno Setup 6 `.iss` script that builds a graphical Windows setup wizard supporting in-place upgrades, Start Menu/Desktop shortcuts, and system Add/Remove Programs uninstallation.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
/// - `&[PathBuf]` - Compiled Windows `.exe` files to bundle.
/// - `&Path` - Staged Windows `.ico` file path.
/// - `&Path` - Output directory where `ISCC.exe` writes `<out_base_name>.exe`.
/// - `&str` - Output installer filename stem without `.exe`.
///
/// # Returns
///
/// - `String` - Complete Inno Setup script text.
#[must_use]
pub(crate) fn render_windows_inno_script(
    spec: &DesktopInstallerSpec,
    binaries: &[PathBuf],
    icon_ico: &Path,
    out_dir: &Path,
    out_base_name: &str,
) -> String {
    let arch_allowed: &str = if spec.get_arch_label() == DESKTOP_ARCH_AARCH64 {
        DESKTOP_ARCH_ARM64
    } else {
        WINDOWS_INNO_ARCH_X64
    };
    let mut files_section: String = String::new();
    for bin_path in binaries.iter() {
        let clean_bin: String = strip_windows_verbatim_prefix(bin_path);
        files_section.push_str(&format!(
            "Source: \"{}\"; DestDir: \"{{app}}\"; Flags: ignoreversion\n",
            clean_bin
        ));
        if clean_bin
            .to_ascii_lowercase()
            .ends_with(DESKTOP_EXE_SUFFIX_WINDOWS)
        {
            files_section.push_str(&format!(
                "Source: \"{clean_bin}{WINDOWS_MANIFEST_SUFFIX}\"; DestDir: \"{{app}}\"; Flags: ignoreversion\n"
            ));
        }
    }
    let clean_icon: String = strip_windows_verbatim_prefix(icon_ico);
    let clean_out_dir: String = strip_windows_verbatim_prefix(out_dir);
    files_section.push_str(&format!(
        "Source: \"{}\"; DestDir: \"{{app}}\"; Flags: ignoreversion\n",
        clean_icon
    ));
    format!(
        concat!(
            "[Setup]\n",
            "AppId={{{{{bid}}}}}\n",
            "AppName={app}\n",
            "AppVersion={ver}\n",
            "AppPublisher={pub_name}\n",
            "DefaultDirName={{autopf}}\\{app}\n",
            "DefaultGroupName={app}\n",
            "DisableProgramGroupPage=yes\n",
            "PrivilegesRequired=lowest\n",
            "PrivilegesRequiredOverridesAllowed=dialog\n",
            "ArchitecturesAllowed={arch}\n",
            "ArchitecturesInstallIn64BitMode={arch}\n",
            "OutputDir={out_dir}\n",
            "OutputBaseFilename={out_base}\n",
            "SetupIconFile={icon}\n",
            "UninstallDisplayIcon={{app}}\\{bin}.exe\n",
            "Compression=lzma2/ultra64\n",
            "SolidCompression=yes\n",
            "WizardStyle=modern\n\n",
            "[Tasks]\n",
            "Name: \"desktopicon\"; Description: \"Create a &desktop shortcut\"; GroupDescription: \"Additional shortcuts:\"\n\n",
            "[Files]\n",
            "{files}\n",
            "[Icons]\n",
            "Name: \"{{autoprograms}}\\{app}\"; Filename: \"{{app}}\\{bin}.exe\"; IconFilename: \"{{app}}\\{icon_name}\"\n",
            "Name: \"{{autodesktop}}\\{app}\"; Filename: \"{{app}}\\{bin}.exe\"; IconFilename: \"{{app}}\\{icon_name}\"; Tasks: desktopicon\n\n",
            "[Run]\n",
            "Filename: \"{{app}}\\{bin}.exe\"; Description: \"Launch {app}\"; Flags: nowait postinstall skipifsilent\n"
        ),
        bid = spec.get_bundle_id(),
        app = spec.get_app_name(),
        ver = spec.get_version(),
        pub_name = WINDOWS_INSTALLER_PUBLISHER,
        arch = arch_allowed,
        out_dir = clean_out_dir,
        out_base = out_base_name,
        icon = clean_icon,
        bin = spec.get_bin_name(),
        files = files_section,
        icon_name = DESKTOP_ICON_WINDOWS
    )
}

/// Renders an NSIS `.nsi` fallback script producing a standalone Windows installer with uninstaller and shortcuts.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
/// - `&[PathBuf]` - Compiled Windows `.exe` files to bundle.
/// - `&Path` - Staged Windows `.ico` file path.
/// - `&Path` - Destination setup `.exe` file path.
///
/// # Returns
///
/// - `String` - Complete NSIS script text.
#[must_use]
pub(crate) fn render_windows_nsis_script(
    spec: &DesktopInstallerSpec,
    binaries: &[PathBuf],
    icon_ico: &Path,
    dest_exe: &Path,
) -> String {
    let mut file_lines: String = String::new();
    for bin_path in binaries.iter() {
        let clean_bin: String = strip_windows_verbatim_prefix(bin_path);
        file_lines.push_str(&format!("  File \"{}\"\n", clean_bin));
        if clean_bin
            .to_ascii_lowercase()
            .ends_with(DESKTOP_EXE_SUFFIX_WINDOWS)
        {
            file_lines.push_str(&format!(
                "  File \"{clean_bin}{WINDOWS_MANIFEST_SUFFIX}\"\n"
            ));
        }
    }
    let clean_icon: String = strip_windows_verbatim_prefix(icon_ico);
    let clean_dest: String = strip_windows_verbatim_prefix(dest_exe);
    file_lines.push_str(&format!("  File \"{}\"\n", clean_icon));
    format!(
        concat!(
            "Name \"{app} {ver}\"\n",
            "SetCompressor /SOLID lzma\n",
            "OutFile \"{out}\"\n",
            "InstallDir \"$LOCALAPPDATA\\Programs\\{app}\"\n",
            "RequestExecutionLevel user\n",
            "Icon \"{icon}\"\n",
            "UninstallIcon \"{icon}\"\n\n",
            "Page directory\n",
            "Page instfiles\n",
            "UninstPage confirm\n",
            "UninstPage instfiles\n\n",
            "Section \"Install\"\n",
            "  SetOutPath \"$INSTDIR\"\n",
            "{files}",
            "  WriteUninstaller \"$INSTDIR\\Uninstall.exe\"\n",
            "  CreateDirectory \"$SMPROGRAMS\\{app}\"\n",
            "  CreateShortcut \"$SMPROGRAMS\\{app}\\{app}.lnk\" \"$INSTDIR\\{bin}.exe\" \"\" \"$INSTDIR\\{icon_name}\"\n",
            "  CreateShortcut \"$DESKTOP\\{app}.lnk\" \"$INSTDIR\\{bin}.exe\" \"\" \"$INSTDIR\\{icon_name}\"\n",
            "SectionEnd\n\n",
            "Section \"Uninstall\"\n",
            "  Delete \"$DESKTOP\\{app}.lnk\"\n",
            "  RMDir /r \"$SMPROGRAMS\\{app}\"\n",
            "  RMDir /r \"$INSTDIR\"\n",
            "SectionEnd\n"
        ),
        app = spec.get_app_name(),
        ver = spec.get_version(),
        out = clean_dest,
        icon = clean_icon,
        files = file_lines,
        bin = spec.get_bin_name(),
        icon_name = DESKTOP_ICON_WINDOWS
    )
}

/// Builds a native PC installer (`.dmg` on macOS, `-setup.exe` on Windows, `.deb` on Linux) for a staged desktop application.
///
/// # Arguments
///
/// - `DesktopTargetKind` - Target desktop platform kind.
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
/// - `&[PathBuf]` - Compiled application executables (`[app_bin, optional cli_bin]`).
/// - `Option<&Path>` - Staged native icon path (`euv.icns`, `euv.ico`, or `euv.png`).
/// - `&Path` - Staged output directory where the default installer is written.
/// - `Option<&Path>` - Optional explicit installer output path overriding the default filename in `out_dir`.
///
/// # Returns
///
/// - `io::Result<Option<PathBuf>>` - Written native installer path or `None` for terminal targets.
pub(crate) fn build_desktop_installer(
    target: DesktopTargetKind,
    spec: &DesktopInstallerSpec,
    binaries: &[PathBuf],
    icon_path: Option<&Path>,
    out_dir: &Path,
    explicit_dest: Option<&Path>,
) -> io::Result<Option<PathBuf>> {
    let Some(default_name) = resolve_desktop_installer_filename(target, spec) else {
        return Ok(None);
    };
    let dest_path: PathBuf = match explicit_dest {
        Some(path) => path.to_path_buf(),
        None => out_dir.join(default_name),
    };
    match target {
        DesktopTargetKind::Linux => {
            let icon_png: PathBuf = icon_path
                .map(Path::to_path_buf)
                .unwrap_or_else(|| out_dir.join(DESKTOP_ICON_LINUX));
            let written: PathBuf = build_linux_deb_package(spec, binaries, &icon_png, &dest_path)?;
            Ok(Some(written))
        }
        DesktopTargetKind::Macos => {
            let icon_icns: PathBuf = icon_path
                .map(Path::to_path_buf)
                .unwrap_or_else(|| out_dir.join(DESKTOP_ICON_MACOS));
            let written: PathBuf =
                build_macos_dmg_installer(spec, binaries, &icon_icns, &dest_path)?;
            Ok(Some(written))
        }
        DesktopTargetKind::Windows => {
            let icon_ico: PathBuf = icon_path
                .map(Path::to_path_buf)
                .unwrap_or_else(|| out_dir.join(DESKTOP_ICON_WINDOWS));
            let written: PathBuf =
                build_windows_setup_installer(spec, binaries, &icon_ico, &dest_path)?;
            Ok(Some(written))
        }
        DesktopTargetKind::Tui | DesktopTargetKind::Cli => Ok(None),
    }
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
    let target_dir: PathBuf = root_val
        .get(DESKTOP_META_TARGET_DIR)
        .and_then(Value::as_str)
        .filter(|path: &&str| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os(DESKTOP_ENV_TARGET_DIR)
                .filter(|val: &OsString| !val.is_empty())
                .map(PathBuf::from)
        })
        .unwrap_or_else(|| repo_root.join(DESKTOP_TARGET_DIR_NAME));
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

/// Resolves complete installer metadata from `DesktopBuildConfig` and `DesktopPackageMeta`.
///
/// # Arguments
///
/// - `&DesktopBuildConfig` - Desktop build configuration.
/// - `&DesktopPackageMeta` - Cargo workspace package metadata.
/// - `&str` - Resolved semantic version string.
/// - `bool` - Whether `euv` CLI is bundled alongside the primary app executable.
///
/// # Returns
///
/// - `DesktopInstallerSpec` - Resolved desktop installer specification.
fn resolve_desktop_installer_spec(
    config: &DesktopBuildConfig,
    meta: &DesktopPackageMeta,
    version: &str,
    include_cli: bool,
) -> DesktopInstallerSpec {
    let app_name: String = match config.try_get_app_name() {
        Some(explicit) if !explicit.trim().is_empty() => explicit.trim().to_string(),
        _ => default_display_app_name(&meta.bin_name),
    };
    let bundle_id: String = match config.try_get_bundle_id() {
        Some(explicit) if !explicit.trim().is_empty() => explicit.trim().to_string(),
        _ => format!(
            "{DESKTOP_DEFAULT_BUNDLE_PREFIX}{}",
            sanitize_deb_package_name(&meta.bin_name)
        ),
    };
    let triple_opt: Option<&str> = config.try_get_target_triple().as_deref();
    DesktopInstallerSpec {
        app_name,
        bundle_id,
        bin_name: meta.bin_name.clone(),
        version: version.to_string(),
        arch_label: resolve_desktop_arch_label(config.get_target(), triple_opt).to_string(),
        deb_arch: resolve_deb_arch(triple_opt).to_string(),
        include_cli,
    }
}

/// Converts a kebab-case or snake_case binary stem into a human-friendly title-cased application name.
///
/// # Arguments
///
/// - `&str` - Raw binary stem (e.g. `euv-showcase` or `euv-agent`).
///
/// # Returns
///
/// - `String` - Title-cased display name (e.g. `Euv Showcase` or `Euv Agent`).
fn default_display_app_name(bin_name: &str) -> String {
    let words: Vec<String> = bin_name
        .split(['-', '_'])
        .filter(|part: &&str| !part.is_empty())
        .map(|part: &str| {
            let mut chars: Chars<'_> = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect();
    if words.is_empty() {
        "Euv App".to_string()
    } else {
        words.join(" ")
    }
}

/// Strips spaces and non-alphanumeric separators to produce a compact PascalCase release filename stem.
///
/// # Arguments
///
/// - `&str` - Display application name.
///
/// # Returns
///
/// - `String` - Compact filename stem (e.g. `Euv Showcase` -> `EuvShowcase`).
fn compact_app_stem(app_name: &str) -> String {
    let out: String = app_name
        .chars()
        .filter(|ch: &char| ch.is_ascii_alphanumeric())
        .collect();
    if out.is_empty() {
        "EuvApp".to_string()
    } else {
        out
    }
}

/// Normalizes an application or package name into a valid Debian lowercase package identifier (`[a-z0-9-]`).
///
/// # Arguments
///
/// - `&str` - Source name.
///
/// # Returns
///
/// - `String` - Sanitized lowercase Debian package identifier.
fn sanitize_deb_package_name(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    let mut prev_dash: bool = true;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed: &str = out.trim_matches('-');
    if trimmed.is_empty() {
        "euv-app".to_string()
    } else {
        trimmed.to_string()
    }
}

/// Escapes XML special characters for safe embedding inside macOS `Info.plist` string elements.
///
/// # Arguments
///
/// - `&str` - Raw string value.
///
/// # Returns
///
/// - `String` - XML-escaped text.
fn xml_escape_attr(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Appends one GNU `ar` member header (60 ASCII bytes) and payload with 2-byte alignment padding to `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination `.deb` archive byte buffer.
/// - `&str` - Member identifier (at most 16 ASCII bytes).
/// - `&[u8]` - Raw member payload bytes.
fn append_ar_member(out: &mut Vec<u8>, name: &str, data: &[u8]) {
    let header: String = format!(
        "{:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n",
        name,
        0,
        0,
        0,
        "100644",
        data.len()
    );
    out.extend_from_slice(header.as_bytes());
    out.extend_from_slice(data);
    if !data.len().is_multiple_of(2) {
        out.push(b'\n');
    }
}

/// Stages `<AppName>.app`, applies ad-hoc code signing, and packs a drag-and-drop macOS `.dmg` installer.
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
/// - `&[PathBuf]` - Compiled Mach-O executables.
/// - `&Path` - Staged `euv.icns` file path.
/// - `&Path` - Destination `.dmg` output path.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Written `.dmg` file path.
fn build_macos_dmg_installer(
    spec: &DesktopInstallerSpec,
    binaries: &[PathBuf],
    icon_icns: &Path,
    dest_dmg: &Path,
) -> io::Result<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        if let Some(parent) = dest_dmg.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let stage_dir: PathBuf = dest_dmg.with_extension("dmg-stage");
        if stage_dir.exists() {
            fs::remove_dir_all(&stage_dir)?;
        }
        fs::create_dir_all(&stage_dir)?;
        let app_bundle: PathBuf = stage_macos_app_bundle(spec, binaries, icon_icns, &stage_dir)?;
        let entitlements_path: PathBuf = stage_dir.join(MACOS_ENTITLEMENTS_FILE);
        fs::write(&entitlements_path, render_macos_entitlements_plist())?;
        let _: io::Result<ExitStatus> = Command::new("codesign")
            .args(["--force", "--deep", "--entitlements"])
            .arg(&entitlements_path)
            .args(["--sign", "-"])
            .arg(&app_bundle)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _: io::Result<()> = fs::remove_file(&entitlements_path);
        symlink(Path::new("/Applications"), stage_dir.join("Applications"))?;
        if dest_dmg.exists() {
            fs::remove_file(dest_dmg)?;
        }
        let vol_name: String = format!("{} {}", spec.get_app_name(), spec.get_version());
        let run_res: io::Result<()> = run_with_retry(
            MACOS_HDIUTIL_MAX_ATTEMPTS,
            Duration::from_secs(MACOS_HDIUTIL_BACKOFF_SECS),
            |_attempt: u32| -> io::Result<()> {
                if dest_dmg.exists() {
                    let _: io::Result<()> = fs::remove_file(dest_dmg);
                }
                let mut hdiutil_cmd: Command = Command::new("hdiutil");
                let _: &mut Command = hdiutil_cmd
                    .args(["create", "-volname"])
                    .arg(&vol_name)
                    .arg("-srcfolder")
                    .arg(&stage_dir)
                    .args(["-ov", "-format", MACOS_DMG_FORMAT_ULFO])
                    .arg(dest_dmg);
                run_desktop_command(&mut hdiutil_cmd)
            },
        );
        let _: io::Result<()> = fs::remove_dir_all(&stage_dir);
        run_res?;
        Ok(dest_dmg.to_path_buf())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _: (&DesktopInstallerSpec, &[PathBuf], &Path, &Path) =
            (spec, binaries, icon_icns, dest_dmg);
        Err(Error::new(
            ErrorKind::Unsupported,
            "macOS .dmg installer generation requires a macOS host with hdiutil",
        ))
    }
}

/// Builds a graphical Windows Setup `.exe` installer using Inno Setup (`ISCC.exe`) or NSIS (`makensis.exe`).
///
/// # Arguments
///
/// - `&DesktopInstallerSpec` - Resolved desktop installer metadata.
/// - `&[PathBuf]` - Compiled Windows `.exe` files.
/// - `&Path` - Staged Windows `.ico` file path.
/// - `&Path` - Destination setup `.exe` file path.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Written Windows setup `.exe` file path.
fn build_windows_setup_installer(
    spec: &DesktopInstallerSpec,
    binaries: &[PathBuf],
    icon_ico: &Path,
    dest_exe: &Path,
) -> io::Result<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let out_parent: PathBuf = dest_exe
            .parent()
            .filter(|p: &&Path| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        fs::create_dir_all(&out_parent)?;
        let abs_out_parent: PathBuf = PathBuf::from(strip_windows_verbatim_prefix(
            &fs::canonicalize(&out_parent).unwrap_or(out_parent),
        ));
        let abs_icon: PathBuf = PathBuf::from(strip_windows_verbatim_prefix(
            &fs::canonicalize(icon_ico).unwrap_or_else(|_| icon_ico.to_path_buf()),
        ));
        let abs_bins: Vec<PathBuf> = binaries
            .iter()
            .map(|p: &PathBuf| {
                let resolved: PathBuf = fs::canonicalize(p).unwrap_or_else(|_| p.clone());
                PathBuf::from(strip_windows_verbatim_prefix(&resolved))
            })
            .collect();
        let manifest_xml: String = render_windows_app_manifest(spec);
        for abs_bin in abs_bins.iter() {
            let bin_str: String = abs_bin.to_string_lossy().into_owned();
            if bin_str
                .to_ascii_lowercase()
                .ends_with(DESKTOP_EXE_SUFFIX_WINDOWS)
            {
                let manifest_file: PathBuf =
                    PathBuf::from(format!("{bin_str}{WINDOWS_MANIFEST_SUFFIX}"));
                fs::write(&manifest_file, &manifest_xml)?;
            }
        }
        let out_stem: String = dest_exe
            .file_stem()
            .and_then(OsStr::to_str)
            .unwrap_or("setup")
            .to_string();
        if let Some(iscc) = find_windows_tool(WINDOWS_INNO_CANDIDATES) {
            let iss_path: PathBuf = abs_out_parent.join(format!("{out_stem}.iss"));
            let iss_body: String =
                render_windows_inno_script(spec, &abs_bins, &abs_icon, &abs_out_parent, &out_stem);
            fs::write(&iss_path, iss_body)?;
            let mut cmd: Command = Command::new(&iscc);
            let _: &mut Command = cmd.arg(&iss_path);
            let res: io::Result<()> = run_desktop_command(&mut cmd);
            let _: io::Result<()> = fs::remove_file(&iss_path);
            res?;
            return Ok(dest_exe.to_path_buf());
        }
        if let Some(makensis) = find_windows_tool(WINDOWS_NSIS_CANDIDATES) {
            let nsi_path: PathBuf = abs_out_parent.join(format!("{out_stem}.nsi"));
            let abs_dest: PathBuf = abs_out_parent.join(format!("{out_stem}.exe"));
            let nsi_body: String =
                render_windows_nsis_script(spec, &abs_bins, &abs_icon, &abs_dest);
            fs::write(&nsi_path, nsi_body)?;
            let mut cmd: Command = Command::new(&makensis);
            let _: &mut Command = cmd.arg(&nsi_path);
            let res: io::Result<()> = run_desktop_command(&mut cmd);
            let _: io::Result<()> = fs::remove_file(&nsi_path);
            res?;
            return Ok(dest_exe.to_path_buf());
        }
        Err(Error::new(
            ErrorKind::NotFound,
            ERR_WINDOWS_INSTALLER_TOOL_MISSING,
        ))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _: (&DesktopInstallerSpec, &[PathBuf], &Path, &Path) =
            (spec, binaries, icon_ico, dest_exe);
        Err(Error::new(
            ErrorKind::Unsupported,
            "Windows setup .exe installer generation requires a Windows host with Inno Setup or NSIS",
        ))
    }
}

/// Runs a fallible desktop packaging operation with bounded retries and linear backoff.
///
/// # Arguments
///
/// - `u32` - Maximum number of attempts (clamped to at least 1).
/// - `Duration` - Linear backoff base multiplied by the failed 1-based attempt index.
/// - `F` - Fallible closure invoked with the 1-based attempt index.
///
/// # Returns
///
/// - `io::Result<()>` - First `Ok(())` result or the final attempt's error.
#[cfg(any(test, target_os = "macos"))]
pub(crate) fn run_with_retry<F>(
    max_attempts: u32,
    backoff_base: Duration,
    mut op: F,
) -> io::Result<()>
where
    F: FnMut(u32) -> io::Result<()>,
{
    let attempts: u32 = max_attempts.max(1);
    let mut last_err: Option<io::Error> = None;
    for attempt in 1..=attempts {
        match op(attempt) {
            Ok(()) => return Ok(()),
            Err(err) => {
                last_err = Some(err);
                if attempt < attempts && !backoff_base.is_zero() {
                    thread::sleep(backoff_base.saturating_mul(attempt));
                }
            }
        }
    }
    Err(last_err.unwrap_or_else(|| Error::other(ERR_DESKTOP_CMD_FAILED)))
}

/// Strips Windows extended-length verbatim path prefixes (`\\?\` and `\\?\UNC\`) rejected by Inno Setup and NSIS.
///
/// # Arguments
///
/// - `&Path` - Raw or canonicalized filesystem path.
///
/// # Returns
///
/// - `String` - Normalized path string safe for Windows installer scripts and CLI arguments.
#[must_use]
fn strip_windows_verbatim_prefix(path: &Path) -> String {
    let raw: String = path.display().to_string();
    if let Some(unc_rest) = raw.strip_prefix(WINDOWS_VERBATIM_UNC_PREFIX) {
        return format!("{WINDOWS_UNC_PREFIX}{unc_rest}");
    }
    if let Some(rest) = raw.strip_prefix(WINDOWS_VERBATIM_PREFIX) {
        return rest.to_string();
    }
    raw
}

/// Locates the first invocable Windows installer compiler from `candidates`.
///
/// # Arguments
///
/// - `&[&str]` - Candidate executable names or absolute paths.
///
/// # Returns
///
/// - `Option<String>` - First executable path that exists or responds to `--version`/`/?`.
#[cfg(target_os = "windows")]
fn find_windows_tool(candidates: &[&str]) -> Option<String> {
    for candidate in candidates.iter() {
        let p: &Path = Path::new(candidate);
        if p.is_file() {
            return Some((*candidate).to_string());
        }
        let ok: bool = Command::new(candidate)
            .arg("/?")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok();
        if ok {
            return Some((*candidate).to_string());
        }
    }
    None
}
