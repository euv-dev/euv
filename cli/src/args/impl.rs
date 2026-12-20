use super::*;

/// Conversion helpers between CLI arguments and `euv-core` types.
impl RenderArg {
    /// Converts a `RenderArg` into the core `RenderMode` enum.
    ///
    /// # Returns
    ///
    /// - `RenderMode` - Core rendering pipeline mode.
    #[must_use]
    pub const fn to_render_mode(self) -> RenderMode {
        match self {
            Self::Auto => RenderMode::Auto,
            Self::Software => RenderMode::Software,
            Self::Hardware => RenderMode::Hardware,
            Self::Hybrid => RenderMode::Hybrid,
        }
    }

    /// Returns the CLI flag string forwarded to `euv` applications.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Render flag token.
    #[must_use]
    pub const fn as_flag(self) -> &'static str {
        match self {
            Self::Auto => RENDER_FLAG_AUTO,
            Self::Software => RENDER_FLAG_SOFTWARE,
            Self::Hardware => RENDER_FLAG_HARDWARE,
            Self::Hybrid => RENDER_FLAG_HYBRID,
        }
    }
}

/// Wire string helpers for `HarmonyFormFactorArg`.
impl HarmonyFormFactorArg {
    /// Returns the canonical lowercase form factor label used by HarmonyOS builders.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Lowercase form factor label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Phone => HARMONY_FORM_PHONE,
            Self::Tablet => HARMONY_FORM_TABLET,
            Self::Pc => HARMONY_FORM_PC,
            Self::Foldable => HARMONY_FORM_FOLDABLE,
            Self::Tv => HARMONY_FORM_TV,
            Self::Car => HARMONY_FORM_CAR,
            Self::Wearable => HARMONY_FORM_WEARABLE,
        }
    }
}

/// Classification helpers for `TargetArg`.
impl TargetArg {
    /// Returns `true` when this variant represents a multi-target group rather than a single concrete target.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this selector expands to a group of concrete targets.
    #[must_use]
    pub const fn is_group(self) -> bool {
        matches!(
            self,
            Self::Desktop
                | Self::Mobile
                | Self::Apple
                | Self::Terminal
                | Self::HarmonyAll
                | Self::Wearables
                | Self::Miniapps
                | Self::Quickapps
                | Self::All
        )
    }
}

/// Canonical string helpers for `ProjectTemplateArg`.
impl ProjectTemplateArg {
    /// Returns the canonical lowercase CLI label for this scaffolding template.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Lowercase template label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::App => TEMPLATE_NAME_APP,
            Self::Web => TEMPLATE_NAME_WEB,
            Self::DynamicWidget => TEMPLATE_NAME_DYNAMIC_WIDGET,
            Self::Docs => TEMPLATE_NAME_DOCS,
        }
    }
}

/// Wire token and host ABI helpers for 3-tier `UpdateScopeArg`.
impl UpdateScopeArg {
    /// Returns the canonical lowercase CLI and HTTP header token for this update tier.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"component"`, `"page"`, or `"app"`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Component => UPDATE_SCOPE_COMPONENT,
            Self::Page => UPDATE_SCOPE_PAGE,
            Self::App => UPDATE_SCOPE_APP,
        }
    }

    /// Returns the required dynamic host ABI version for this update tier (`1` for component/page, `2` for full app).
    ///
    /// # Returns
    ///
    /// - `u32` - Required host ABI version (`DYNAMIC_HOST_ABI_V1` or `GUEST_APP_ABI_VERSION`).
    #[must_use]
    pub const fn required_host_abi(self) -> u32 {
        match self {
            Self::Component | Self::Page => DYNAMIC_HOST_ABI_V1,
            Self::App => GUEST_APP_ABI_VERSION,
        }
    }

    /// Parses a case-insensitive scope token (`component`/`partial`, `page`/`route`, or `app`/`global`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw CLI flag or HTTP query scope token.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Parsed 3-tier scope or `None` when unrecognized.
    #[must_use]
    pub fn parse_token(raw: &str) -> Option<Self> {
        let trimmed: &str = raw.trim();
        if trimmed.eq_ignore_ascii_case(UPDATE_SCOPE_COMPONENT)
            || trimmed.eq_ignore_ascii_case("partial")
        {
            Some(Self::Component)
        } else if trimmed.eq_ignore_ascii_case(UPDATE_SCOPE_PAGE)
            || trimmed.eq_ignore_ascii_case("route")
        {
            Some(Self::Page)
        } else if trimmed.eq_ignore_ascii_case(UPDATE_SCOPE_APP)
            || trimmed.eq_ignore_ascii_case("global")
        {
            Some(Self::App)
        } else {
            None
        }
    }
}

/// Root CLI command dispatcher and programmatic toolchain APIs on `Cli`.
impl Cli {
    /// Executes the parsed CLI subcommand and returns formatted text or JSON output.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parsed CLI invocation.
    ///
    /// # Returns
    ///
    /// - `io::Result<String>` - Command output text or I/O execution error.
    pub fn execute(&self) -> io::Result<String> {
        execute_cli(self)
    }

    /// Decompresses a gzip payload into verified raw bytes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Gzip-compressed input bytes.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<u8>>` - Verified decompressed bytes.
    pub fn gzip_decompress(input: &[u8]) -> io::Result<Vec<u8>> {
        gzip_decompress(input)
    }

    /// Appends additional ZIP entries into an existing archive file.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Existing ZIP archive path.
    /// - `&[ZipEntryInput]` - Extra entries to append.
    ///
    /// # Returns
    ///
    /// - `io::Result<u64>` - Final archive byte size after rewrite.
    pub fn append_entries_to_zip(
        existing_zip: &Path,
        extra_entries: &[ZipEntryInput],
    ) -> io::Result<u64> {
        append_entries_to_zip(existing_zip, extra_entries)
    }

    /// Renders an Inno Setup installer script for Windows desktop builds.
    ///
    /// # Arguments
    ///
    /// - `&DesktopInstallerSpec` - Desktop installer specification.
    /// - `&[PathBuf]` - Built binary paths.
    /// - `&Path` - Windows `.ico` file path.
    /// - `&Path` - Installer output directory.
    /// - `&str` - Output installer base filename.
    ///
    /// # Returns
    ///
    /// - `String` - Complete Inno Setup script text.
    #[must_use]
    pub fn render_windows_inno_script(
        spec: &DesktopInstallerSpec,
        binaries: &[PathBuf],
        icon_ico: &Path,
        out_dir: &Path,
        out_base_name: &str,
    ) -> String {
        render_windows_inno_script(spec, binaries, icon_ico, out_dir, out_base_name)
    }

    /// Renders an NSIS installer script for Windows desktop builds.
    ///
    /// # Arguments
    ///
    /// - `&DesktopInstallerSpec` - Desktop installer specification.
    /// - `&[PathBuf]` - Built binary paths.
    /// - `&Path` - Windows `.ico` file path.
    /// - `&Path` - Destination installer executable path.
    ///
    /// # Returns
    ///
    /// - `String` - Complete NSIS script text.
    #[must_use]
    pub fn render_windows_nsis_script(
        spec: &DesktopInstallerSpec,
        binaries: &[PathBuf],
        icon_ico: &Path,
        dest_exe: &Path,
    ) -> String {
        render_windows_nsis_script(spec, binaries, icon_ico, dest_exe)
    }

    /// Parses a HarmonyOS form factor string into a [`HarmonyDeviceKind`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw device form factor string.
    ///
    /// # Returns
    ///
    /// - `io::Result<HarmonyDeviceKind>` - Parsed form factor or `InvalidInput` error.
    pub fn parse_harmony_device_kind(raw: &str) -> io::Result<HarmonyDeviceKind> {
        parse_harmony_device_kind(raw)
    }

    /// Parses a comma-separated MiniApp vendor specification.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw vendor filter string.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<MiniAppVendor>>` - Resolved MiniApp vendor list.
    pub fn parse_miniapp_vendors(raw: &str) -> io::Result<Vec<MiniAppVendor>> {
        parse_miniapp_vendors(raw)
    }

    /// Parses a comma-separated QuickApp vendor specification.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw vendor filter string.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<QuickAppVendor>>` - Resolved QuickApp vendor list.
    pub fn parse_quickapp_vendors(raw: &str) -> io::Result<Vec<QuickAppVendor>> {
        parse_quickapp_vendors(raw)
    }

    /// Parses a comma-separated wearable vendor specification.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw vendor filter string.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<WearableVendor>>` - Resolved wearable vendor list.
    pub fn parse_wearable_vendors(raw: &str) -> io::Result<Vec<WearableVendor>> {
        parse_wearable_vendors(raw)
    }

    /// Decodes a Base64-encoded icon or asset byte slice.
    ///
    /// # Arguments
    ///
    /// - `&str` - Base64 text input.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<u8>>` - Decoded raw bytes.
    pub fn decode_base64(input: &str) -> io::Result<Vec<u8>> {
        decode_base64(input)
    }

    /// Composes an optical macOS HIG rounded-tile icon from `source`.
    ///
    /// # Arguments
    ///
    /// - `&RgbaImage` - Source icon raster.
    /// - `u32` - Output square pixel dimension.
    ///
    /// # Returns
    ///
    /// - `RgbaImage` - Composited macOS icon raster.
    #[must_use]
    pub fn compose_macos_icon(source: &RgbaImage, size: u32) -> RgbaImage {
        compose_macos_icon(source, size)
    }

    /// Writes a fully opaque PNG icon composited onto `bg_rgb`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Destination PNG path.
    /// - `u32` - Output square pixel dimension.
    /// - `[u8; 3]` - Opaque background RGB color.
    /// - `Option<&Path>` - Optional custom icon source path.
    ///
    /// # Returns
    ///
    /// - `io::Result<()>` - Write completion result.
    pub fn write_opaque_icon_png(
        output_path: &Path,
        size: u32,
        bg_rgb: [u8; 3],
        custom_icon: Option<&Path>,
    ) -> io::Result<()> {
        write_opaque_icon_png(output_path, size, bg_rgb, custom_icon)
    }

    /// Flattens an existing PNG file onto an opaque RGB background.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Target PNG file path.
    /// - `[u8; 3]` - Opaque background RGB color.
    ///
    /// # Returns
    ///
    /// - `io::Result<()>` - Rewrite completion result.
    pub fn flatten_png_file_to_opaque_rgb(png_path: &Path, bg_rgb: [u8; 3]) -> io::Result<()> {
        flatten_png_file_to_opaque_rgb(png_path, bg_rgb)
    }

    /// Writes Android launcher mipmap and adaptive icon resources into `res_dir`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Android `res/` directory path.
    /// - `Option<&Path>` - Optional custom icon source path.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<PathBuf>>` - Written icon resource paths.
    pub fn write_android_mipmap_icons(
        res_dir: &Path,
        custom_icon: Option<&Path>,
    ) -> io::Result<Vec<PathBuf>> {
        write_android_mipmap_icons(res_dir, custom_icon)
    }

    /// Writes iOS bundle icon PNG files into `bundle_dir`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - iOS app bundle directory path.
    /// - `Option<&Path>` - Optional custom icon source path.
    ///
    /// # Returns
    ///
    /// - `io::Result<Vec<PathBuf>>` - Written bundle icon paths.
    pub fn write_ios_bundle_icons(
        bundle_dir: &Path,
        custom_icon: Option<&Path>,
    ) -> io::Result<Vec<PathBuf>> {
        write_ios_bundle_icons(bundle_dir, custom_icon)
    }

    /// Collects a concise toolchain doctor report for the current host.
    ///
    /// # Returns
    ///
    /// - `DoctorReport` - Host toolchain readiness report.
    #[must_use]
    pub fn collect_doctor_report() -> DoctorReport {
        collect_doctor_report()
    }

    /// Formats a `DoctorReport` into human-readable multi-line text.
    ///
    /// # Arguments
    ///
    /// - `&DoctorReport` - Report to format.
    ///
    /// # Returns
    ///
    /// - `String` - Multi-line formatted summary.
    #[must_use]
    pub fn format_doctor_report(report: &DoctorReport) -> String {
        format_doctor_report(report)
    }

    /// Collects a full doctor report covering all host targets and SDKs.
    ///
    /// # Returns
    ///
    /// - `FullDoctorReport` - Complete host readiness report.
    #[must_use]
    pub fn collect_full_doctor_report() -> FullDoctorReport {
        collect_full_doctor_report()
    }

    /// Resolves deduplicated `cargo check` build steps for `target` and optional `package`.
    ///
    /// # Arguments
    ///
    /// - `TargetArg` - Target selector or group.
    /// - `Option<&str>` - Optional workspace package name.
    ///
    /// # Returns
    ///
    /// - `Vec<BuildStep>` - Ordered check steps.
    #[must_use]
    pub fn resolve_check_steps(target: TargetArg, package: Option<&str>) -> Vec<BuildStep> {
        resolve_check_steps(target, package)
    }

    /// Scaffolds a minimal starter `euv` project inside `parent_dir/name`.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Parent directory path.
    /// - `&str` - New project name.
    ///
    /// # Returns
    ///
    /// - `io::Result<ScaffoldReport>` - Created project file manifest.
    pub fn scaffold_project(parent_dir: &Path, name: &str) -> io::Result<ScaffoldReport> {
        scaffold_project(parent_dir, name)
    }

    /// Formats all `euv` DSL macro blocks inside Rust source text.
    ///
    /// # Arguments
    ///
    /// - `&str` - Rust source text.
    ///
    /// # Returns
    ///
    /// - `(String, usize)` - Formatted source and number of formatted macro blocks.
    #[must_use]
    pub fn format_euv_macros_in_source(source: &str) -> (String, usize) {
        format_euv_macros_in_source(source)
    }

    /// Starts a live hot-reload development server for `config`.
    ///
    /// # Arguments
    ///
    /// - `DevServerConfig` - Hot-reload server configuration.
    ///
    /// # Returns
    ///
    /// - `io::Result<DevServerHandle>` - Running server handle or startup error.
    pub fn start_dev_server(config: DevServerConfig) -> io::Result<DevServerHandle> {
        start_dev_server(config)
    }

    /// Expands a CLI [`TargetArg`] into its concrete platform [`TargetSpec`] list.
    ///
    /// # Arguments
    ///
    /// - `TargetArg` - Target selector or group.
    ///
    /// # Returns
    ///
    /// - `Vec<TargetSpec>` - Resolved platform target specifications.
    #[must_use]
    pub fn resolve_target_specs(target: TargetArg) -> Vec<TargetSpec> {
        resolve_target_specs(target)
    }

    /// Queries a live `DevAutomationBridge` verification report over HTTP.
    ///
    /// # Arguments
    ///
    /// - `&str` - Live automation bridge base URL.
    /// - `VerifySuiteFilter` - Verification suite filter.
    ///
    /// # Returns
    ///
    /// - `io::Result<VerifyProtocolReportV1>` - Parsed verification report or error.
    pub fn fetch_live_verify_report(
        live_url: &str,
        suite: VerifySuiteFilter,
    ) -> io::Result<VerifyProtocolReportV1> {
        fetch_live_verify_report(live_url, suite)
    }
}

/// Canonical string helpers for `ShellKindArg`.
impl ShellKindArg {
    /// Returns the canonical lowercase CLI label for this shell dialect.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Lowercase shell dialect label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Bash => SHELL_NAME_BASH,
            Self::Zsh => SHELL_NAME_ZSH,
            Self::Fish => SHELL_NAME_FISH,
            Self::Powershell => SHELL_NAME_POWERSHELL,
        }
    }
}
