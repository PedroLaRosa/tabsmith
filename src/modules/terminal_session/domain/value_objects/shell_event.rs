use crate::modules::history::domain::entities::history_entry::HistoryEntry;
use std::path::PathBuf;

/// What the wrapper must react to after a batch.
#[derive(Debug, PartialEq)]
pub(crate) enum ShellEvent {
    /// New prompt: menu error-reset, settings re-check; carries the finished command, if any (SPEC §3.5).
    NewCommand(Option<HistoryEntry>),
    /// New prompt after a command that must not be recorded (`NoHistory`): finished like `NewCommand(Some)`.
    CommandEnded,
    /// A command started: hide menu + ghost, cancel the insertion lock.
    PreExec,
    /// The shell reported a directory other than the last one: the wrapper follows it (SPEC §5.1, `Dir=`).
    DirectoryChanged(PathBuf),
}
