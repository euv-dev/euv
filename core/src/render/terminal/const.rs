/// ANSI escape sequence entering the alternate screen buffer.
pub const ANSI_ENTER_ALT_SCREEN: &str = "\x1b[?1049h";
/// ANSI escape sequence leaving the alternate screen buffer.
pub const ANSI_LEAVE_ALT_SCREEN: &str = "\x1b[?1049l";
/// ANSI escape sequence hiding the terminal cursor.
pub const ANSI_HIDE_CURSOR: &str = "\x1b[?25l";
/// ANSI escape sequence restoring terminal cursor visibility.
pub const ANSI_SHOW_CURSOR: &str = "\x1b[?25h";
/// ANSI escape sequence resetting all SGR visual attributes.
pub const ANSI_RESET_STYLE: &str = "\x1b[0m";
/// ANSI escape sequence clearing the entire screen and homing the cursor.
pub const ANSI_CLEAR_AND_HOME: &str = "\x1b[2J\x1b[H";
/// ANSI escape sequence enabling raw bracketed paste tracking.
pub const ANSI_ENTER_RAW_MODES: &str = "\x1b[?2004h";
/// ANSI escape sequence disabling raw bracketed paste and mouse tracking.
pub const ANSI_LEAVE_RAW_MODES: &str = "\x1b[?2004l\x1b[?1000l";
/// DEC Mode 2026 begin synchronized update sequence preventing partial-frame tearing.
pub const ANSI_SYNC_UPDATE_BEGIN: &str = "\x1b[?2026h";
/// DEC Mode 2026 end synchronized update sequence committing the batched frame atomically.
pub const ANSI_SYNC_UPDATE_END: &str = "\x1b[?2026l";
/// Maximum inline UTF-8 tail bytes retained per `TerminalCell` for Extended Grapheme Clusters.
pub const TERMINAL_CELL_TAIL_CAPACITY: usize = 28;

pub(crate) const ANSI_CSI_PREFIX: &str = "\x1b[";
pub(crate) const ANSI_CURSOR_HOME: &str = "\x1b[H";
pub(crate) const ANSI_CURSOR_RIGHT_ONE: &str = "\x1b[C";
pub(crate) const ANSI_BOLD_CODE: &str = ";1";
pub(crate) const ANSI_REVERSE_CODE: &str = ";7";
pub(crate) const ANSI_UNDERLINE_CODE: &str = ";4";
pub(crate) const ANSI_FG_TRUECOLOR_PREFIX: &str = ";38;2;";
pub(crate) const ANSI_BG_TRUECOLOR_PREFIX: &str = ";48;2;";
pub(crate) const ANSI_FG_TRUECOLOR_HEAD: &str = "38;2;";
pub(crate) const ANSI_BG_TRUECOLOR_HEAD: &str = "48;2;";
pub(crate) const TERMINAL_CANVAS_FALLBACK: &str = "[Canvas/Viewport]";
pub(crate) const TERMINAL_IMAGE_FALLBACK_PREFIX: &str = "[Image: ";
pub(crate) const TERMINAL_CANVAS_FALLBACK_PREFIX: &str = "[Canvas: ";
pub(crate) const TERMINAL_IMAGE_DIM_PREFIX: &str = "[Image ";
pub(crate) const TERMINAL_BOX_TOP_LEFT: char = '┌';
pub(crate) const TERMINAL_BOX_TOP_RIGHT: char = '┐';
pub(crate) const TERMINAL_BOX_BOTTOM_LEFT: char = '└';
pub(crate) const TERMINAL_BOX_BOTTOM_RIGHT: char = '┘';
pub(crate) const TERMINAL_BOX_HORIZONTAL: char = '─';
pub(crate) const TERMINAL_BOX_VERTICAL: char = '│';
pub(crate) const TERMINAL_SCROLL_THUMB: char = '█';
pub(crate) const TERMINAL_SCROLL_TRACK: char = '│';
pub(crate) const TERMINAL_MIN_COLS: u16 = 1;
pub(crate) const TERMINAL_MIN_ROWS: u16 = 1;
pub(crate) const TERMINAL_ROW_GAP: u16 = 1;
pub(crate) const TERMINAL_SCROLL_STEP_PX: f32 = 24.0;
pub(crate) const TERMINAL_COALESCE_GAP_MAX: u16 = 2;
pub(crate) const TERMINAL_FNV_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;
pub(crate) const TERMINAL_FNV_PRIME: u64 = 0x0000_0100_0000_01B3;
pub(crate) const TERMINAL_ASCII_ZERO: u8 = b'0';
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TERMINAL_NEWLINE_BYTES: &[u8] = b"\n";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const TERMINAL_BACKPRESSURE_MAX_RETRIES: usize = 16;
pub(crate) const TERMINAL_CLI_DEFAULT_BATCH_LIMIT: usize = 65_536;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_TERMINAL_WRITE_ZERO: &str = "terminal writer accepted zero bytes";
