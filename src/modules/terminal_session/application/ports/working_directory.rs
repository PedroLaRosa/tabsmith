#[cfg(test)]
use std::cell::RefCell;
use std::path::{Path, PathBuf};

/// The directory the wrapper itself runs in. Asked at every request: it can change, or vanish, while the session
/// runs.
pub(crate) trait WorkingDirectory {
    fn current(&self) -> Option<PathBuf>;

    /// Moves the wrapper into the shell's directory: tmux and terminals read the directory of the process in the
    /// foreground of their pty, and that process is the wrapper, not the shell.
    fn change_to(&self, directory: &Path);
}

/// Test double: the directory it was given, until it is changed.
#[cfg(test)]
pub(crate) struct InMemoryWorkingDirectory {
    directory: RefCell<Option<PathBuf>>,
}

#[cfg(test)]
impl InMemoryWorkingDirectory {
    pub(crate) fn new(directory: Option<PathBuf>) -> Self {
        InMemoryWorkingDirectory {
            directory: RefCell::new(directory),
        }
    }
}

#[cfg(test)]
impl WorkingDirectory for InMemoryWorkingDirectory {
    fn current(&self) -> Option<PathBuf> {
        self.directory.borrow().clone()
    }

    fn change_to(&self, directory: &Path) {
        *self.directory.borrow_mut() = Some(directory.to_path_buf());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_report_the_directory_it_was_given() {
        let directory = InMemoryWorkingDirectory::new(Some(PathBuf::from("/work")));

        let current = directory.current();

        assert_eq!(current, Some(PathBuf::from("/work")));
    }

    #[test]
    fn should_report_none_when_it_has_none() {
        let directory = InMemoryWorkingDirectory::new(None);

        let current = directory.current();

        assert_eq!(current, None);
    }
}
