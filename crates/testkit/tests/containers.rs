//! US1: test processes leave no database container behind. Each scenario runs the
//! `container-child` binary (a stand-in for a test process) against Docker and counts the
//! containers carrying the scenario's own package label, so scenarios do not disturb each
//! other. Needs Docker (rootless: `DOCKER_HOST=unix:///run/user/1000/docker.sock`).
#![cfg(feature = "containers")]

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Output, Stdio};

use testkit::containers::PACKAGE_LABEL;
use testkit::containers::engine::{DockerEngine, Engine, Listed};

const CHILD: &str = env!("CARGO_BIN_EXE_container-child");
/// The exit code of a Rust process that panicked in `main`.
const PANIC_EXIT_CODE: i32 = 101;
/// An exit code no other failure uses.
const CHILD_EXIT_CODE: i32 = 7;

/// One scenario: its package label, and removal of whatever it leaves, even if it fails.
struct Scenario {
    package: String,
}

impl Scenario {
    fn new(name: &str) -> Self {
        Self {
            package: format!("testkit-{name}-{}", std::process::id()),
        }
    }

    fn command(&self, mode: &str, code: Option<i32>) -> Command {
        let mut command = Command::new(CHILD);
        command.arg(mode).arg(&self.package);
        command.args(code.map(|c| c.to_string()));
        command
    }

    /// Runs the child to its end.
    fn run(&self, mode: &str, code: Option<i32>) -> Output {
        self.command(mode, code).output().unwrap()
    }

    /// Starts the child and waits until it prints `line`.
    fn spawn_until(&self, mode: &str, line: &str) -> (Child, BufReader<std::process::ChildStdout>) {
        let mut child = self
            .command(mode, None)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        wait_for_line(&mut stdout, line);
        (child, stdout)
    }

    /// The containers of this scenario that exist now.
    fn containers(&self) -> Vec<Listed> {
        DockerEngine::new()
            .list(PACKAGE_LABEL)
            .unwrap()
            .into_iter()
            .filter(|c| c.labels.get(PACKAGE_LABEL) == Some(&self.package))
            .collect()
    }
}

impl Drop for Scenario {
    fn drop(&mut self) {
        let engine = DockerEngine::new();
        for container in self.containers() {
            let _ = engine.remove(&container.id);
        }
    }
}

fn wait_for_line(stdout: &mut impl BufRead, wanted: &str) {
    let mut line = String::new();
    loop {
        line.clear();
        assert!(
            stdout.read_line(&mut line).unwrap() > 0,
            "child ended before it printed {wanted:?}"
        );
        if line.trim() == wanted {
            return;
        }
    }
}

#[test]
fn us1_01_passing_run_leaves_no_container() {
    let scenario = Scenario::new("us1_01");
    let output = scenario.run("pass", None);
    assert!(output.status.success(), "child failed: {output:?}");
    assert_eq!(scenario.containers(), [], "containers left behind");
}

#[test]
fn us1_03_failing_run_leaves_no_container_and_keeps_exit_code() {
    let scenario = Scenario::new("us1_03");
    let output = scenario.run("panic", None);
    assert_eq!(output.status.code(), Some(PANIC_EXIT_CODE));
    assert_eq!(scenario.containers(), [], "containers left behind");
}

#[test]
fn us1_04_interrupt_during_creation_removes_all() {
    let scenario = Scenario::new("us1_04");
    let (mut child, _stdout) = {
        let mut child = scenario
            .command("wait", None)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        wait_for_line(&mut stdout, "creating");
        (child, stdout)
    };
    let pid = child.id().to_string();
    let sent = Command::new("kill").args(["-INT", &pid]).status().unwrap();
    assert!(sent.success(), "kill -INT failed");
    // Waits on the child's end, not on time.
    child.wait().unwrap();
    assert_eq!(scenario.containers(), [], "containers left behind");
}

#[test]
fn us1_05_next_run_removes_killed_runs_containers() {
    let killed = Scenario::new("us1_05_killed");
    let next = Scenario::new("us1_05_next");
    let (mut child, _stdout) = killed.spawn_until("wait", "ready");
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(
        !killed.containers().is_empty(),
        "a killed run leaves its container until the next run"
    );
    let output = next.run("pass", None);
    assert!(output.status.success(), "child failed: {output:?}");
    assert_eq!(
        killed.containers(),
        [],
        "the next run left the killed run's containers"
    );
}

#[test]
fn us1_06_other_runs_containers_keep_running() {
    let running = Scenario::new("us1_06_running");
    let other = Scenario::new("us1_06_other");
    let (mut child, _stdout) = running.spawn_until("wait", "ready");
    let output = other.run("pass", None);
    assert!(output.status.success(), "child failed: {output:?}");
    let containers = running.containers();
    assert!(
        !containers.is_empty(),
        "the running run lost its containers"
    );
    assert!(
        containers.iter().all(|c| c.running),
        "a container of the running run stopped"
    );
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn edge_isolated_database_removed() {
    let scenario = Scenario::new("edge_isolated");
    let output = scenario.run("isolated", None);
    assert!(output.status.success(), "child failed: {output:?}");
    assert_eq!(scenario.containers(), [], "containers left behind");
}

#[test]
fn edge_engine_failure_keeps_exit_code_and_warns() {
    let scenario = Scenario::new("edge_engine_failure");
    let output = scenario.run("engine-failure", Some(CHILD_EXIT_CODE));
    assert_eq!(output.status.code(), Some(CHILD_EXIT_CODE));
    let stderr = String::from_utf8_lossy(&output.stderr);
    let left = scenario.containers();
    assert!(!left.is_empty(), "a failing engine removes nothing");
    for container in left {
        assert!(
            stderr.contains(&container.id) || stderr.contains(&container.name),
            "the warning does not name {} ({}): {stderr}",
            container.id,
            container.name
        );
    }
}

/// Two cleanups can remove the same container at once (e.g. the containers of a killed run).
/// Both removals succeed, and neither returns before the container is gone (T044, R13).
#[test]
fn edge_two_removals_of_one_container_both_succeed() {
    let killed = Scenario::new("edge_two_removals");
    let (mut child, _stdout) = killed.spawn_until("wait", "ready");
    child.kill().unwrap();
    child.wait().unwrap();
    let left = killed.containers();
    assert!(!left.is_empty(), "a killed run leaves its container");
    let start = std::sync::Barrier::new(2);
    let results: Vec<_> = std::thread::scope(|scope| {
        let removals: Vec<_> = (0..2)
            .map(|_| {
                scope.spawn(|| {
                    let engine = DockerEngine::new();
                    start.wait();
                    left.iter()
                        .map(|container| engine.remove(&container.id))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        removals
            .into_iter()
            .flat_map(|removal| removal.join().unwrap())
            .collect()
    });
    assert!(
        results.iter().all(Result::is_ok),
        "a removal failed: {results:?}"
    );
    assert_eq!(
        killed.containers(),
        [],
        "a removal returned before the container was gone"
    );
}
