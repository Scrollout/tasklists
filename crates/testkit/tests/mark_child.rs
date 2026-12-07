//! R3: a child process must not keep a test process's lock file locked. This test starts a
//! child process, so it has its own test binary (T046, research R15): between fork and exec a
//! child holds a copy of every open file of the test process, and an `flock` lock stays held
//! until all copies are closed (`flock(2)`). In the library test binary, that copy made another
//! test see a released lock as held.
#![cfg(feature = "containers")]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use testkit::containers::mark::{Mark, is_ended};
use uuid::Uuid;

fn lock_dir(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("testkit-mark-{name}-{}", Uuid::new_v4()))
}

/// The std docs say nothing about `O_CLOEXEC`. A child process must not keep the lock when its
/// parent releases it: the child lives while the lock is released.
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
