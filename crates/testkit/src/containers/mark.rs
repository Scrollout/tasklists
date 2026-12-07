//! The in-progress mark of a test process: a lock file it holds until it exits (R3,
//! `data-model.md` "Lock file"). The kernel drops the lock when the process ends, also by
//! SIGKILL, so another process can tell an ended owner from a live one.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use uuid::Uuid;

const LOCK_DIR_NAME: &str = "tasklists-test-locks";
const LOCK_EXTENSION: &str = "lock";

/// `$XDG_RUNTIME_DIR/tasklists-test-locks`, else `/tmp/tasklists-test-locks-<uid>`.
#[must_use]
pub fn default_lock_dir() -> PathBuf {
    if let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR").filter(|dir| !dir.is_empty()) {
        return PathBuf::from(runtime_dir).join(LOCK_DIR_NAME);
    }
    // The owner of `/proc/self` is the user of this process; std has no `getuid`.
    let uid = fs::metadata("/proc/self").map_or(0, |meta| meta.uid());
    PathBuf::from("/tmp").join(format!("{LOCK_DIR_NAME}-{uid}"))
}

fn lock_path(lock_dir: &Path, token: &str) -> PathBuf {
    lock_dir.join(format!("{token}.{LOCK_EXTENSION}"))
}

/// A held lock file. Dropping it releases the lock and leaves the file (as a kill does);
/// [`Mark::delete`] removes the file too.
pub struct Mark {
    token: String,
    path: PathBuf,
    // Held to keep the lock; closed when the process exits.
    _file: File,
}

impl Mark {
    /// Creates a lock file under a fresh token, locks it, then checks that the path still
    /// names the file it locked. A cleanup can delete the file in between (the lock then
    /// protects nothing): start again with a new token.
    ///
    /// # Errors
    /// If the lock directory or the file cannot be created or locked.
    pub fn acquire(lock_dir: &Path) -> io::Result<Self> {
        fs::create_dir_all(lock_dir)?;
        loop {
            let token = Uuid::new_v4().to_string();
            let path = lock_path(lock_dir, &token);
            let file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;
            file.lock()?;
            let locked = file.metadata()?;
            let on_path = fs::metadata(&path);
            if on_path.is_ok_and(|meta| meta.dev() == locked.dev() && meta.ino() == locked.ino()) {
                return Ok(Self {
                    token,
                    path,
                    _file: file,
                });
            }
        }
    }

    #[must_use]
    pub fn token(&self) -> &str {
        &self.token
    }

    /// Removes the lock file and releases the lock (the process is done).
    pub fn delete(self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// An owner has ended if its lock file is gone, or no one holds the lock. Then its lock file
/// is deleted. A lock file that cannot be checked counts as alive.
#[must_use]
pub fn is_ended(lock_dir: &Path, token: &str) -> bool {
    let path = lock_path(lock_dir, token);
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) => return error.kind() == io::ErrorKind::NotFound,
    };
    match file.try_lock() {
        Ok(()) => {
            let _ = fs::remove_file(&path);
            true
        }
        Err(TryLockError::WouldBlock | TryLockError::Error(_)) => false,
    }
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Stdio};

    use super::*;

    fn lock_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("testkit-mark-{name}-{}", Uuid::new_v4()))
    }

    #[test]
    fn a_held_lock_file_is_alive_and_a_released_one_is_ended() {
        let dir = lock_dir("held");
        let mark = Mark::acquire(&dir).unwrap();
        let token = mark.token().to_owned();
        assert!(!is_ended(&dir, &token), "a held lock must count as alive");
        drop(mark);
        assert!(
            is_ended(&dir, &token),
            "a released lock must count as ended"
        );
        assert!(
            !lock_path(&dir, &token).exists(),
            "an ended owner's lock file must be deleted"
        );
        assert!(
            is_ended(&dir, &token),
            "a missing lock file must count as ended"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn delete_removes_the_lock_file() {
        let dir = lock_dir("delete");
        let mark = Mark::acquire(&dir).unwrap();
        let path = lock_path(&dir, mark.token());
        mark.delete();
        assert!(!path.exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    /// R3: the std docs say nothing about `O_CLOEXEC`. A child process must not keep the lock
    /// when its parent releases it: the child lives while the lock is released.
    #[test]
    fn a_child_process_does_not_inherit_the_lock() {
        let dir = lock_dir("inherit");
        let mark = Mark::acquire(&dir).unwrap();
        let token = mark.token().to_owned();
        // `cat` waits for input on its stdin pipe, so it lives until the test closes the pipe.
        let mut child = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        drop(mark);
        assert!(
            is_ended(&dir, &token),
            "the child process kept the lock after the owner released it"
        );
        drop(child.stdin.take());
        child.wait().unwrap();
        fs::remove_dir_all(&dir).unwrap();
    }
}
