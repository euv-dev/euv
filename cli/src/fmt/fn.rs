use super::*;

/// Formats all `euv` procedural macro bodies (`view!`, `style!`, `var!`, `state!`, etc.) in a single Rust source string deterministically and idempotently.
///
/// # Arguments
///
/// - `&str` - Raw Rust source code.
///
/// # Returns
///
/// - `(String, usize)` - Tuple of `(formatted_source, formatted_macro_count)`.
#[must_use]
pub(crate) fn format_euv_macros_in_source(source: &str) -> (String, usize) {
    format_euv_macros_if_needed(source).unwrap_or_else(|| (source.to_string(), 0))
}

/// Formats `euv` macro blocks in `source`, returning `None` with zero whole-file copy when unchanged.
///
/// # Arguments
///
/// - `&str` - Raw Rust source code.
///
/// # Returns
///
/// - `Option<(String, usize)>` - `Some((formatted_source, formatted_macro_count))` when modified.
pub(crate) fn format_euv_macros_if_needed(source: &str) -> Option<(String, usize)> {
    if !may_contain_euv_macro(source) {
        return None;
    }
    let bytes: &[u8] = source.as_bytes();
    let len: usize = bytes.len();
    let mut out: Option<String> = None;
    let mut copy_start: usize = 0;
    let mut block_buf: String = String::new();
    let mut indent_stack: Vec<usize> = Vec::with_capacity(16);
    let mut idx: usize = 0;
    let mut count: usize = 0;
    while idx < len {
        let current_byte: u8 = bytes[idx];
        if (current_byte == BYTE_SLASH
            || current_byte == BYTE_DQUOTE
            || current_byte == BYTE_SQUOTE
            || current_byte == BYTE_LOWER_R)
            && let Some(next_idx) = skip_string_or_comment(bytes, idx)
        {
            idx = next_idx;
            continue;
        }
        if is_ident_start(current_byte) && (idx == 0 || !is_ident_continue(bytes[idx - 1])) {
            let ident_start: usize = idx;
            let mut ident_end: usize = idx + 1;
            while ident_end < len && is_ident_continue(bytes[ident_end]) {
                ident_end += 1;
            }
            let ident_len: usize = ident_end - ident_start;
            if ident_end < len
                && bytes[ident_end] == BYTE_BANG
                && (EUV_FMT_MACRO_MIN_LEN..=EUV_FMT_MACRO_MAX_LEN).contains(&ident_len)
            {
                let ident: &str = &source[ident_start..ident_end];
                if EUV_FMT_MACRO_NAMES.contains(&ident) {
                    let mut probe: usize = ident_end + 1;
                    while probe < len && (bytes[probe] == BYTE_SPACE || bytes[probe] == BYTE_TAB) {
                        probe += 1;
                    }
                    if probe < len
                        && bytes[probe] == BYTE_LBRACE
                        && let Some(close_brace) = find_matching_brace(bytes, probe)
                    {
                        let inner: &str = &source[(probe + 1)..close_brace];
                        let base_indent: usize = line_leading_spaces(source, ident_start);
                        format_macro_brace_body_into(
                            inner,
                            base_indent,
                            &mut block_buf,
                            &mut indent_stack,
                        );
                        if block_buf.as_str() != &source[probe..=close_brace]
                            || &source[(ident_end + 1)..probe] != " "
                        {
                            count += 1;
                            let buf: &mut String =
                                out.get_or_insert_with(|| String::with_capacity(len + 64));
                            buf.push_str(&source[copy_start..ident_start]);
                            buf.push_str(ident);
                            buf.push_str("! ");
                            buf.push_str(&block_buf);
                            copy_start = close_brace + 1;
                        }
                        idx = close_brace + 1;
                        continue;
                    }
                }
            }
            idx = ident_end;
            continue;
        }
        idx += 1;
    }
    if let Some(mut buf) = out {
        buf.push_str(&source[copy_start..]);
        Some((buf, count))
    } else {
        None
    }
}

/// Fast zero-allocation pre-scan checking whether `source` contains any candidate `<euv_macro>!` token.
///
/// # Arguments
///
/// - `&str` - Raw Rust source text.
///
/// # Returns
///
/// - `bool` - `true` if a supported `euv` macro name immediately precedes `!` anywhere in `source`.
fn may_contain_euv_macro(source: &str) -> bool {
    let bytes: &[u8] = source.as_bytes();
    let len: usize = bytes.len();
    let mut pos: usize = 0;
    while pos < len {
        if bytes[pos] == BYTE_BANG {
            let mut start: usize = pos;
            while start > 0 && is_ident_continue(bytes[start - 1]) {
                start -= 1;
            }
            let ident_len: usize = pos - start;
            if (EUV_FMT_MACRO_MIN_LEN..=EUV_FMT_MACRO_MAX_LEN).contains(&ident_len)
                && is_ident_start(bytes[start])
            {
                let ident: &str = &source[start..pos];
                if EUV_FMT_MACRO_NAMES.contains(&ident) {
                    return true;
                }
            }
        }
        pos += 1;
    }
    false
}

/// Runs `crate-cli`'s unified Prettier-aligned text, derive, and Rust formatting pass before `euv` macro normalization.
///
/// # Arguments
///
/// - `&Path` - Root directory, `Cargo.toml` manifest path, or single file path.
/// - `bool` - When `true`, checks formatting without modifying files.
///
/// # Returns
///
/// - `io::Result<UnifiedFmtReport>` - Summary of scanned and formatted non-Rust text files.
pub(crate) fn run_unified_base_fmt(
    target_root: &Path,
    check: bool,
) -> io::Result<UnifiedFmtReport> {
    let is_non_manifest_file: bool = target_root.is_file()
        && target_root.file_name().and_then(OsStr::to_str) != Some(CARGO_TOML_NAME);
    if is_non_manifest_file {
        return WorkspaceFormatter::format_workspace_text_files(target_root, check);
    }
    let runtime: Runtime = Builder::new_current_thread().enable_all().build()?;
    runtime.block_on(WorkspaceFormatter::execute_unified_fmt(target_root, check))
}

/// Resolves the explicit `Cargo.toml` manifest path for `cargo fmt` when `target_root` is a project directory or manifest file.
///
/// # Arguments
///
/// - `&Path` - Root directory or file path passed to `euv fmt --path`.
///
/// # Returns
///
/// - `Option<PathBuf>` - Resolved `Cargo.toml` path if present.
#[must_use]
pub(crate) fn resolve_cargo_fmt_manifest_path(target_root: &Path) -> Option<PathBuf> {
    if target_root.is_dir() {
        let candidate: PathBuf = target_root.join(CARGO_TOML_NAME);
        return candidate.is_file().then_some(candidate);
    }
    if target_root.file_name().and_then(OsStr::to_str) == Some(CARGO_TOML_NAME)
        && target_root.is_file()
    {
        return Some(target_root.to_path_buf());
    }
    None
}

/// Constructs `cargo fmt` arguments forwarding `--manifest-path` to support external directories cleanly.
///
/// # Arguments
///
/// - `&Path` - Concrete `Cargo.toml` manifest path.
/// - `bool` - When `true`, appends `-- --check`.
///
/// # Returns
///
/// - `Vec<String>` - Argument vector passed to `cargo`.
#[must_use]
pub(crate) fn build_cargo_fmt_args(manifest_path: &Path, check: bool) -> Vec<String> {
    let mut args: Vec<String> = vec![
        ARG_FMT.to_string(),
        ARG_MANIFEST_PATH.to_string(),
        manifest_path.display().to_string(),
        ARG_FMT_ALL.to_string(),
    ];
    if check {
        args.push(ARG_DOUBLE_DASH.to_string());
        args.push(ARG_FMT_CHECK.to_string());
    }
    args
}

/// Executes `cargo fmt --manifest-path <path> --all` for `target_root` when a `Cargo.toml` manifest exists.
///
/// # Arguments
///
/// - `&Path` - Target project directory or manifest path.
/// - `bool` - When `true`, verifies formatting without modifying files.
///
/// # Returns
///
/// - `io::Result<Option<CommandRunMetrics>>` - Execution metrics if `Cargo.toml` was found, or `None`.
pub(crate) fn run_cargo_fmt_for_root(
    target_root: &Path,
    check: bool,
) -> io::Result<Option<CommandRunMetrics>> {
    let Some(manifest_path) = resolve_cargo_fmt_manifest_path(target_root) else {
        return Ok(None);
    };
    let args: Vec<String> = build_cargo_fmt_args(&manifest_path, check);
    let metrics: CommandRunMetrics =
        run_command_streaming(BIN_CARGO, &args, manifest_path.parent(), &[], false)?;
    Ok(Some(metrics))
}

/// Formats a contiguous slice of `.rs` files in order, returning chunk counters and changed paths.
///
/// # Arguments
///
/// - `&[PathBuf]` - Slice of Rust source file paths to process.
/// - `bool` - When `true`, verifies formatting without writing modified files back to disk.
///
/// # Returns
///
/// - `io::Result<FmtChunkSummary>` - Chunk formatting counters and changed paths, or I/O error.
fn format_rs_file_chunk(chunk: &[PathBuf], check: bool) -> io::Result<FmtChunkSummary> {
    let mut files_formatted: usize = 0;
    let mut macros_formatted: usize = 0;
    let mut changed_files: Vec<String> = Vec::new();
    for file_path in chunk.iter() {
        let original: String = fs::read_to_string(file_path)?;
        if let Some((formatted, macro_hits)) = format_euv_macros_if_needed(&original) {
            files_formatted += 1;
            macros_formatted += macro_hits.max(1);
            changed_files.push(file_path.display().to_string());
            if !check {
                fs::write(file_path, formatted)?;
            }
        }
    }
    Ok(FmtChunkSummary::new(
        files_formatted,
        macros_formatted,
        changed_files,
    ))
}

/// Formats all `.rs` files under `root` (or a single `.rs` file) in place or in `--check` mode.
///
/// # Arguments
///
/// - `&Path` - Root directory or single Rust source file.
/// - `bool` - When `true`, verifies formatting without modifying files and returns an error if changes are needed.
///
/// # Returns
///
/// - `io::Result<FmtReport>` - Structured formatting report or error on I/O / check failure.
pub(crate) fn format_workspace_macros(root: &Path, check: bool) -> io::Result<FmtReport> {
    let mut files: Vec<PathBuf> = Vec::new();
    collect_rs_files(root, &mut files)?;
    files.sort();
    let files_scanned: usize = files.len();
    let worker_count: usize = if files_scanned >= EUV_FMT_PARALLEL_THRESHOLD {
        thread::available_parallelism()
            .map(NonZeroUsize::get)
            .unwrap_or(1)
            .clamp(1, EUV_FMT_MAX_WORKERS)
            .min(files_scanned)
    } else {
        1
    };
    let summary: FmtChunkSummary = if worker_count <= 1 {
        format_rs_file_chunk(&files, check)?
    } else {
        let chunk_size: usize = files_scanned.div_ceil(worker_count);
        let chunk_results: Vec<io::Result<FmtChunkSummary>> =
            thread::scope(|scope: &Scope<'_, '_>| {
                let mut handles: Vec<ScopedJoinHandle<'_, io::Result<FmtChunkSummary>>> =
                    Vec::with_capacity(worker_count);
                for chunk in files.chunks(chunk_size) {
                    handles.push(scope.spawn(move || format_rs_file_chunk(chunk, check)));
                }
                let mut results: Vec<io::Result<FmtChunkSummary>> =
                    Vec::with_capacity(handles.len());
                for handle in handles {
                    match handle.join() {
                        Ok(res) => results.push(res),
                        Err(_) => results.push(Err(Error::other(ERR_FMT_WORKER_PANICKED))),
                    }
                }
                results
            });
        let mut total_files: usize = 0;
        let mut total_macros: usize = 0;
        let mut all_changed: Vec<String> = Vec::new();
        for res in chunk_results {
            let FmtChunkSummary {
                files_formatted,
                macros_formatted,
                changed_files,
            } = res?;
            total_files += files_formatted;
            total_macros += macros_formatted;
            all_changed.extend(changed_files);
        }
        FmtChunkSummary::new(total_files, total_macros, all_changed)
    };
    let FmtChunkSummary {
        files_formatted,
        macros_formatted,
        changed_files,
    } = summary;
    let report: FmtReport = FmtReport::new(
        files_scanned,
        files_formatted,
        macros_formatted,
        0,
        0,
        check,
        changed_files,
    );
    if check && report.get_files_formatted() > 0 {
        return Err(Error::other(format!(
            "{ERR_FMT_CHECK_FAILED}: {}",
            report.get_changed_files().join(", ")
        )));
    }
    Ok(report)
}

/// Recursively collects `.rs` source files under `path`, skipping build/VCS directories.
///
/// # Arguments
///
/// - `&Path` - Directory or file path to inspect.
/// - `&mut Vec<PathBuf>` - Output accumulator of Rust source paths.
///
/// # Returns
///
/// - `io::Result<()>` - Traversal result.
fn collect_rs_files(path: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    if path.is_file() {
        if path.extension().and_then(OsStr::to_str) == Some(EUV_FMT_RS_EXT) {
            out.push(path.to_path_buf());
        }
        return Ok(());
    }
    if !path.is_dir() {
        return Ok(());
    }
    for entry_res in fs::read_dir(path)? {
        let entry: DirEntry = entry_res?;
        let child: PathBuf = entry.path();
        let is_dir: bool = match entry.file_type() {
            Ok(ft) if ft.is_dir() => true,
            Ok(ft) if ft.is_file() => false,
            _ => child.is_dir(),
        };
        if is_dir {
            let file_name: OsString = entry.file_name();
            let name: Cow<'_, str> = file_name.to_string_lossy();
            if name.starts_with('.') || EUV_FMT_SKIP_DIRS.contains(&name.as_ref()) {
                continue;
            }
            collect_rs_files(&child, out)?;
        } else if child.extension().and_then(OsStr::to_str) == Some(EUV_FMT_RS_EXT) {
            out.push(child);
        }
    }
    Ok(())
}

/// Appends `count` ASCII space bytes into `out` via bulk slicing of `INDENT_SPACES_128`.
///
/// # Arguments
///
/// - `&mut String` - Destination output buffer.
/// - `usize` - Number of space characters to append.
fn push_spaces(out: &mut String, mut count: usize) {
    while count >= INDENT_SPACES_128.len() {
        out.push_str(INDENT_SPACES_128);
        count -= INDENT_SPACES_128.len();
    }
    if count > 0 {
        out.push_str(&INDENT_SPACES_128[..count]);
    }
}

/// Formats the contents inside `{ ... }` of an `euv` macro invocation into reusable buffer `out`.
///
/// # Arguments
///
/// - `&str` - Raw interior slice between `{` and `}`.
/// - `usize` - Base indentation in spaces of the macro call line.
/// - `&mut String` - Reusable formatted block output buffer.
/// - `&mut Vec<usize>` - Reusable delimiter indentation stack.
fn format_macro_brace_body_into(
    inner: &str,
    base_indent: usize,
    out: &mut String,
    indent_stack: &mut Vec<usize>,
) {
    out.clear();
    if !inner.contains('\n') {
        let trimmed: &str = inner.trim();
        if trimmed.is_empty() {
            out.push_str("{}");
        } else {
            out.reserve(trimmed.len() + 4);
            out.push_str("{ ");
            out.push_str(trimmed);
            out.push_str(" }");
        }
        return;
    }
    out.reserve(inner.len() + 64);
    out.push_str("{\n");
    indent_stack.clear();
    let mut visual_depth: usize = 1;
    let mut in_block_comment: bool = false;
    let mut raw_hashes: Option<usize> = None;
    for raw_line in inner.lines() {
        if let Some(hashes) = raw_hashes {
            out.push_str(raw_line);
            out.push('\n');
            raw_hashes = scan_raw_string_end(raw_line, hashes);
            continue;
        }
        let trimmed: &str = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (leading_closes, trailing_closes, line_opens, next_comment, next_raw): (
            usize,
            usize,
            usize,
            bool,
            Option<usize>,
        ) = scan_line_delimiter_counts(trimmed, in_block_comment);
        in_block_comment = next_comment;
        raw_hashes = next_raw;
        for _ in 0..leading_closes {
            if let Some(delta) = indent_stack.pop() {
                visual_depth -= delta;
            }
        }
        let indent_spaces: usize = base_indent + visual_depth * EUV_FMT_INDENT_SPACES;
        push_spaces(out, indent_spaces);
        out.push_str(trimmed);
        out.push('\n');
        for _ in 0..trailing_closes {
            if let Some(delta) = indent_stack.pop() {
                visual_depth -= delta;
            }
        }
        for open_idx in 0..line_opens {
            let delta: usize = usize::from(open_idx == 0);
            indent_stack.push(delta);
            visual_depth += delta;
        }
    }
    push_spaces(out, base_indent);
    out.push('}');
}

/// Scans a single trimmed line into stack-counted delimiter deltas outside strings and comments.
///
/// # Arguments
///
/// - `&str` - Trimmed source line.
/// - `bool` - Whether a `/* ... */` block comment was already open on entry.
///
/// # Returns
///
/// - `(usize, usize, usize, bool, Option<usize>)` - `(leading_closes, trailing_closes, net_opens, next_in_block_comment, unclosed_raw_string_hashes)`.
fn scan_line_delimiter_counts(
    line: &str,
    mut in_block_comment: bool,
) -> (usize, usize, usize, bool, Option<usize>) {
    let bytes: &[u8] = line.as_bytes();
    let len: usize = bytes.len();
    let mut item_index: usize = 0;
    let mut leading_closes: usize = 0;
    let mut trailing_closes: usize = 0;
    let mut line_opens: usize = 0;
    let mut seen_open: bool = false;
    while item_index < len {
        if in_block_comment {
            if bytes[item_index] == BYTE_STAR
                && item_index + 1 < len
                && bytes[item_index + 1] == BYTE_SLASH
            {
                in_block_comment = false;
                item_index += 2;
            } else {
                item_index += 1;
            }
            continue;
        }
        if bytes[item_index] == BYTE_SLASH
            && item_index + 1 < len
            && bytes[item_index + 1] == BYTE_SLASH
        {
            break;
        }
        if bytes[item_index] == BYTE_SLASH
            && item_index + 1 < len
            && bytes[item_index + 1] == BYTE_STAR
        {
            in_block_comment = true;
            item_index += 2;
            continue;
        }
        if bytes[item_index] == BYTE_LOWER_R
            && let Some((end_pos, hashes)) = parse_raw_string_on_line(bytes, item_index)
        {
            match end_pos {
                Some(next_i) => {
                    item_index = next_i;
                    continue;
                }
                None => {
                    return (
                        leading_closes,
                        trailing_closes,
                        line_opens,
                        in_block_comment,
                        Some(hashes),
                    );
                }
            }
        }
        if bytes[item_index] == BYTE_DQUOTE {
            item_index += 1;
            while item_index < len {
                if bytes[item_index] == BYTE_BACKSLASH && item_index + 1 < len {
                    item_index += 2;
                    continue;
                }
                if bytes[item_index] == BYTE_DQUOTE {
                    item_index += 1;
                    break;
                }
                item_index += 1;
            }
            continue;
        }
        if bytes[item_index] == BYTE_SQUOTE
            && let Some(next_i) = skip_char_literal(bytes, item_index)
        {
            item_index = next_i;
            continue;
        }
        match bytes[item_index] {
            BYTE_LBRACE | BYTE_LPAREN | BYTE_LBRACKET => {
                seen_open = true;
                line_opens += 1;
            }
            BYTE_RBRACE | BYTE_RPAREN | BYTE_RBRACKET => {
                if !seen_open {
                    leading_closes += 1;
                } else if line_opens > 0 {
                    line_opens -= 1;
                } else {
                    trailing_closes += 1;
                }
            }
            _ => {}
        }
        item_index += 1;
    }
    (
        leading_closes,
        trailing_closes,
        line_opens,
        in_block_comment,
        None,
    )
}

/// Checks if a multi-line raw string literal closes on `line`.
///
/// # Arguments
///
/// - `&str` - Raw line inside an active raw string literal.
/// - `usize` - Number of `#` delimiters required after `"`.
///
/// # Returns
///
/// - `Option<usize>` - `None` if closed on this line, or `Some(hashes)` if still open.
fn scan_raw_string_end(line: &str, hashes: usize) -> Option<usize> {
    let bytes: &[u8] = line.as_bytes();
    let len: usize = bytes.len();
    let mut item_index: usize = 0;
    while item_index < len {
        if bytes[item_index] == BYTE_DQUOTE {
            let mut height_val: usize = 0;
            while item_index + 1 + height_val < len
                && bytes[item_index + 1 + height_val] == BYTE_HASH
                && height_val < hashes
            {
                height_val += 1;
            }
            if height_val == hashes {
                return None;
            }
        }
        item_index += 1;
    }
    Some(hashes)
}

/// Attempts to parse a Rust raw string starting at `bytes[start] == b'r'` within a single line.
///
/// # Arguments
///
/// - `&[u8]` - Line bytes.
/// - `usize` - Index of `'r'`.
///
/// # Returns
///
/// - `Option<(Option<usize>, usize)>` - `Some((end_index_if_closed_on_line, hash_count))` if a raw string starts here.
fn parse_raw_string_on_line(bytes: &[u8], start: usize) -> Option<(Option<usize>, usize)> {
    let len: usize = bytes.len();
    if start > 0 && is_ident_continue(bytes[start - 1]) {
        return None;
    }
    let mut item_index: usize = start + 1;
    let mut hashes: usize = 0;
    while item_index < len && bytes[item_index] == BYTE_HASH {
        hashes += 1;
        item_index += 1;
    }
    if item_index >= len || bytes[item_index] != BYTE_DQUOTE {
        return None;
    }
    item_index += 1;
    while item_index < len {
        if bytes[item_index] == BYTE_DQUOTE {
            let mut height_val: usize = 0;
            while item_index + 1 + height_val < len
                && bytes[item_index + 1 + height_val] == BYTE_HASH
                && height_val < hashes
            {
                height_val += 1;
            }
            if height_val == hashes {
                return Some((Some(item_index + 1 + hashes), hashes));
            }
        }
        item_index += 1;
    }
    Some((None, hashes))
}

/// Skips a string literal, raw string literal, char literal, or comment starting at `idx`.
///
/// # Arguments
///
/// - `&[u8]` - Full Rust source bytes.
/// - `usize` - Current byte offset.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset immediately after the skipped literal or comment.
fn skip_string_or_comment(bytes: &[u8], idx: usize) -> Option<usize> {
    let len: usize = bytes.len();
    if bytes[idx] == BYTE_SLASH && idx + 1 < len && bytes[idx + 1] == BYTE_SLASH {
        let mut item_index: usize = idx + 2;
        while item_index < len && bytes[item_index] != BYTE_NEWLINE {
            item_index += 1;
        }
        return Some(item_index);
    }
    if bytes[idx] == BYTE_SLASH && idx + 1 < len && bytes[idx + 1] == BYTE_STAR {
        let mut outer_index: usize = idx + 2;
        let mut nest: usize = 1;
        while outer_index + 1 < len && nest > 0 {
            if bytes[outer_index] == BYTE_SLASH && bytes[outer_index + 1] == BYTE_STAR {
                nest += 1;
                outer_index += 2;
            } else if bytes[outer_index] == BYTE_STAR && bytes[outer_index + 1] == BYTE_SLASH {
                nest -= 1;
                outer_index += 2;
            } else {
                outer_index += 1;
            }
        }
        return Some(outer_index);
    }
    if bytes[idx] == BYTE_LOWER_R && (idx == 0 || !is_ident_continue(bytes[idx - 1])) {
        let mut step_index: usize = idx + 1;
        let mut hashes: usize = 0;
        while step_index < len && bytes[step_index] == BYTE_HASH {
            hashes += 1;
            step_index += 1;
        }
        if step_index < len && bytes[step_index] == BYTE_DQUOTE {
            step_index += 1;
            while step_index < len {
                if bytes[step_index] == BYTE_DQUOTE {
                    let mut height_val: usize = 0;
                    while step_index + 1 + height_val < len
                        && bytes[step_index + 1 + height_val] == BYTE_HASH
                        && height_val < hashes
                    {
                        height_val += 1;
                    }
                    if height_val == hashes {
                        return Some(step_index + 1 + hashes);
                    }
                }
                step_index += 1;
            }
            return Some(len);
        }
    }
    if bytes[idx] == BYTE_DQUOTE {
        let mut cursor_index: usize = idx + 1;
        while cursor_index < len {
            if bytes[cursor_index] == BYTE_BACKSLASH && cursor_index + 1 < len {
                cursor_index += 2;
                continue;
            }
            if bytes[cursor_index] == BYTE_DQUOTE {
                return Some(cursor_index + 1);
            }
            cursor_index += 1;
        }
        return Some(len);
    }
    if bytes[idx] == BYTE_SQUOTE {
        return skip_char_literal(bytes, idx);
    }
    None
}

/// Skips a Rust character literal (`'a'`, `'\n'`, `'\''`) without confusing lifetimes (`'static`).
///
/// # Arguments
///
/// - `&[u8]` - Source bytes.
/// - `usize` - Offset of opening `'`.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset immediately after closing `'` if a char literal was matched.
fn skip_char_literal(bytes: &[u8], idx: usize) -> Option<usize> {
    let len: usize = bytes.len();
    if idx + 2 >= len {
        return None;
    }
    if bytes[idx + 1] == BYTE_BACKSLASH {
        let mut item_index: usize = idx + 2;
        while item_index < len && item_index <= idx + 10 {
            if bytes[item_index] == BYTE_SQUOTE {
                return Some(item_index + 1);
            }
            item_index += 1;
        }
        return None;
    }
    if bytes[idx + 2] == BYTE_SQUOTE {
        return Some(idx + 3);
    }
    None
}

/// Finds the matching closing `}` for an opening `{` at `open_idx`, skipping nested braces, strings, and comments.
///
/// # Arguments
///
/// - `&[u8]` - Source bytes.
/// - `usize` - Byte offset of the opening `{`.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the matching `}` if balanced.
fn find_matching_brace(bytes: &[u8], open_idx: usize) -> Option<usize> {
    let len: usize = bytes.len();
    let mut item_index: usize = open_idx + 1;
    let mut depth: usize = 1;
    while item_index < len {
        if let Some(next_i) = skip_string_or_comment(bytes, item_index) {
            item_index = next_i;
            continue;
        }
        if bytes[item_index] == BYTE_LBRACE {
            depth += 1;
        } else if bytes[item_index] == BYTE_RBRACE {
            depth -= 1;
            if depth == 0 {
                return Some(item_index);
            }
        }
        item_index += 1;
    }
    None
}

/// Computes the leading space count of the line containing byte offset `pos`.
///
/// # Arguments
///
/// - `&str` - Source text.
/// - `usize` - Byte offset within the line.
///
/// # Returns
///
/// - `usize` - Leading space indentation count.
fn line_leading_spaces(source: &str, pos: usize) -> usize {
    let bytes: &[u8] = source.as_bytes();
    let mut line_start: usize = pos;
    while line_start > 0 && bytes[line_start - 1] != BYTE_NEWLINE {
        line_start -= 1;
    }
    let mut spaces: usize = 0;
    while line_start + spaces < bytes.len() && bytes[line_start + spaces] == BYTE_SPACE {
        spaces += 1;
    }
    spaces
}

/// Returns `true` when `b` can begin a Rust identifier.
///
/// # Arguments
///
/// - `u8` - ASCII byte.
///
/// # Returns
///
/// - `bool` - Whether `b` is alphabetic or `_`.
fn is_ident_start(blue_val: u8) -> bool {
    blue_val.is_ascii_alphabetic() || blue_val == BYTE_UNDERSCORE
}

/// Returns `true` when `b` can continue a Rust identifier.
///
/// # Arguments
///
/// - `u8` - ASCII byte.
///
/// # Returns
///
/// - `bool` - Whether `b` is alphanumeric or `_`.
fn is_ident_continue(blue_val: u8) -> bool {
    blue_val.is_ascii_alphanumeric() || blue_val == BYTE_UNDERSCORE
}
