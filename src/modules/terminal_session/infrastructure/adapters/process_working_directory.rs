use crate::modules::terminal_session::application::ports::working_directory::WorkingDirectory;
use std::path::{Path, PathBuf};

/// The directory this process runs in, asked of the operating system at every call.
pub(crate) struct ProcessWorkingDirectory;

impl WorkingDirectory for ProcessWorkingDirectory {
    fn current(&self) -> Option<PathBuf> {
        std::env::current_dir().ok()
    }

    fn change_to(&self, directory: &Path) {
        // A directory the wrapper cannot enter (gone since, or a nested shell's on another host) leaves it where it
        // is: new tmux panes then open there, as they did before the wrapper followed the shell.
        let _ = std::env::set_current_dir(directory);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// Set in the copy of the test binary that `should_move_the_process_into_the_directory` starts: a process has one
    /// directory for all its threads, so the move runs there and not under the tests running alongside.
    const CHILD_TARGET: &str = "TABSMITH_TEST_CHANGE_TO";

    #[test]
    fn should_report_the_process_current_directory() {
        let directory = ProcessWorkingDirectory;

        let current = directory.current();

        assert_eq!(current, std::env::current_dir().ok());
    }

    #[test]
    fn should_move_the_process_into_the_directory() {
        if let Some(target) = std::env::var_os(CHILD_TARGET) {
            return move_and_report(Path::new(&target));
        }
        let target = std::env::temp_dir().canonicalize().unwrap();

        let reported = run_in_child("should_move_the_process_into_the_directory", &target);

        assert_eq!(reported, Some(target));
    }

    #[test]
    fn should_stay_where_it_is_when_the_directory_cannot_be_entered() {
        let before = ProcessWorkingDirectory.current();

        ProcessWorkingDirectory
            .change_to(Path::new("/tabsmith-test-directory-that-does-not-exist"));

        assert_eq!(ProcessWorkingDirectory.current(), before);
    }

    fn move_and_report(target: &Path) {
        ProcessWorkingDirectory.change_to(target);
        print!(
            "\ncwd={}\n",
            ProcessWorkingDirectory.current().unwrap().display()
        );
    }

    /// Runs `test` alone in a copy of this test binary told to move into `target`; the directory it then reports.
    fn run_in_child(test: &str, target: &Path) -> Option<PathBuf> {
        let module = module_path!().split_once("::").unwrap().1;
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &format!("{module}::{test}"), "--nocapture"])
            .env(CHILD_TARGET, target)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let reported = stdout.lines().find_map(|line| line.strip_prefix("cwd="))?;
        PathBuf::from(reported).canonicalize().ok()
    }
}
