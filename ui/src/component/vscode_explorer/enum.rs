use super::*;

/// Git decoration status attached to a file or propagated up to a directory in `EuvVscodeExplorer`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum VscodeGitStatus {
    /// Clean tracked resource with no uncommitted changes.
    #[default]
    Clean,
    /// Resource ignored by `.gitignore` (rendered dimmed like `.euv-updates`, `dist`, `target`).
    Ignored,
    /// Untracked new file (`??` / `U` badge).
    Untracked,
    /// Staged newly added file (`A` badge).
    Added,
    /// Unstaged working-tree modification (`M` badge, violet in Eva Light/Dark Bold).
    Modified,
    /// Staged index modification (`M` badge, magenta in Eva Light/Dark Bold).
    StagedModified,
    /// Renamed file (`R` badge).
    Renamed,
    /// Deleted file (`D` badge).
    Deleted,
    /// Merge conflict (`!` badge).
    Conflicting,
    /// Caller-defined custom status specifying explicit label foreground `Color` and badge text.
    Custom(Color, &'static str),
}
