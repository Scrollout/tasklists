//! CP-1 to CP-4: the properties of `formal/TestContainerCleanup.tla`, checked against the Rust
//! cleanup code on random interleavings of several owners (test processes). The engine is the
//! fake engine; lock files are real, in a temporary directory. Seed and case count are fixed.
#![cfg(feature = "containers")]

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, RngSeed, TestRunner};
use testkit::containers::engine::FakeEngine;
use testkit::containers::{Creation, Owner, PACKAGE_LABEL, Report};

/// Fixed seed: a failing case replays on every run.
const SEED: u64 = 0x5EED_0004;
const CASES: u32 = 256;
/// Test processes in one case.
const OWNERS: usize = 3;
/// Processes that may be killed (the model's `KillRuns`); the others always end by themselves.
const KILLABLE: usize = 2;
/// Most actions in one case.
const MAX_ACTIONS: usize = 40;
/// Most failures the engine gets to inject into one cleanup.
const MAX_REMOVE_FAILURES: u8 = 3;
const PACKAGE: &str = "properties";

#[derive(Clone, Debug)]
struct Cleanup {
    fail_list: bool,
    fail_removes: u8,
}

#[derive(Clone, Debug)]
enum Action {
    /// A test asks for a container: the name is recorded, the engine has not created it yet.
    CreateReq(usize),
    /// The engine finishes a creation.
    Land(usize),
    /// All tests are done: cleanup (passed, failed, or panicked).
    EndTests(usize, Cleanup),
    /// Ctrl-C or SIGTERM: no new creation.
    Interrupt(usize),
    /// After an interrupt, the creations in progress finished: cleanup.
    Drain(usize, Cleanup),
    /// SIGKILL: nothing more runs.
    Kill(usize),
}

fn cleanup() -> impl Strategy<Value = Cleanup> {
    (any::<bool>(), 0..=MAX_REMOVE_FAILURES).prop_map(|(fail_list, fail_removes)| Cleanup {
        fail_list,
        fail_removes,
    })
}

fn action() -> impl Strategy<Value = Action> {
    prop_oneof![
        3 => (0..OWNERS).prop_map(Action::CreateReq),
        3 => (0..OWNERS).prop_map(Action::Land),
        2 => ((0..OWNERS), cleanup()).prop_map(|(r, c)| Action::EndTests(r, c)),
        1 => (0..OWNERS).prop_map(Action::Interrupt),
        2 => ((0..OWNERS), cleanup()).prop_map(|(r, c)| Action::Drain(r, c)),
        1 => (0..KILLABLE).prop_map(Action::Kill),
    ]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Idle,
    Running,
    Draining,
    Done,
    Killed,
}

/// One case: the fake engine, the lock directory, and what each owner did.
struct World {
    engine: Arc<FakeEngine>,
    lock_dir: PathBuf,
    owners: Vec<Option<Owner>>,
    phase: Vec<Phase>,
    /// Creations requested and not landed, per owner.
    pending: Vec<Vec<Creation>>,
    /// Engine failures injected so far.
    failures: u32,
    /// Container names per owner, by their creation.
    names: Vec<HashSet<String>>,
    /// Container IDs per owner, once created.
    ids: Vec<HashSet<String>>,
}

impl World {
    fn new() -> Self {
        let lock_dir = std::env::temp_dir().join(format!(
            "testkit-properties-{}-{}",
            std::process::id(),
            uuid::Uuid::new_v4()
        ));
        Self {
            engine: Arc::new(FakeEngine::new()),
            lock_dir,
            owners: (0..OWNERS).map(|_| None).collect(),
            phase: vec![Phase::Idle; OWNERS],
            pending: vec![Vec::new(); OWNERS],
            failures: 0,
            names: vec![HashSet::new(); OWNERS],
            ids: vec![HashSet::new(); OWNERS],
        }
    }

    fn new_owner(&self) -> Owner {
        Owner::new(self.engine.clone(), self.lock_dir.clone())
    }

    fn in_progress(&self, r: usize) -> bool {
        matches!(self.phase[r], Phase::Running | Phase::Draining)
    }

    /// Containers of owner `r` the engine holds, as names.
    fn held_by(&self, r: usize) -> HashSet<String> {
        let held: HashSet<String> = self.engine.names().into_iter().collect();
        held.intersection(&self.names[r]).cloned().collect()
    }

    fn apply(&mut self, action: &Action) -> Result<(), TestCaseError> {
        match action {
            Action::CreateReq(r) => {
                let r = *r;
                if self.phase[r] == Phase::Idle {
                    self.owners[r] = Some(self.new_owner());
                    self.phase[r] = Phase::Running;
                }
                if self.phase[r] == Phase::Running {
                    let creation = self.owners[r].as_ref().unwrap().begin_creation();
                    let creation = creation
                        .ok_or_else(|| TestCaseError::fail("a running owner refused a creation"))?;
                    self.names[r].insert(creation.name.clone());
                    self.pending[r].push(creation);
                } else if self.phase[r] == Phase::Draining {
                    prop_assert!(
                        self.owners[r].as_ref().unwrap().begin_creation().is_none(),
                        "a closing owner accepted a creation"
                    );
                }
            }
            Action::Land(r) => {
                // The engine finishes a creation, also for a killed process.
                if let Some(creation) = self.pending[*r].pop() {
                    let labels: Vec<(&str, &str)> = creation
                        .labels
                        .iter()
                        .map(|(k, v)| (k.as_str(), v.as_str()))
                        .chain([(PACKAGE_LABEL, PACKAGE)])
                        .collect();
                    let id = self.engine.add(&creation.name, &labels);
                    self.ids[*r].insert(id.clone());
                    if let Some(owner) = &self.owners[*r] {
                        owner.finish_creation(&creation, Some(id));
                    }
                }
            }
            Action::EndTests(r, faults) => {
                if self.phase[*r] == Phase::Running && self.pending[*r].is_empty() {
                    self.owners[*r].as_ref().unwrap().request_close();
                    self.finish(*r, faults)?;
                }
            }
            Action::Interrupt(r) => {
                if self.phase[*r] == Phase::Running {
                    self.owners[*r].as_ref().unwrap().request_close();
                    self.phase[*r] = Phase::Draining;
                }
            }
            Action::Drain(r, faults) => {
                if self.phase[*r] == Phase::Draining && self.pending[*r].is_empty() {
                    self.finish(*r, faults)?;
                }
            }
            Action::Kill(r) => {
                if self.in_progress(*r) {
                    self.owners[*r].take().unwrap().kill();
                    self.phase[*r] = Phase::Killed;
                }
            }
        }
        Ok(())
    }

    /// The owner cleans up and ends. Checks CP-1, CP-2, and CP-3 around it.
    fn finish(&mut self, r: usize, faults: &Cleanup) -> Result<(), TestCaseError> {
        let alive_before: Vec<(usize, HashSet<String>)> = (0..OWNERS)
            .filter(|q| *q != r && self.in_progress(*q))
            .map(|q| (q, self.held_by(q)))
            .collect();
        let killed_before: HashSet<String> = (0..OWNERS)
            .filter(|q| self.phase[*q] == Phase::Killed)
            .flat_map(|q| self.held_by(q))
            .collect();
        self.inject(faults);
        let report = self.owners[r].take().unwrap().finish_close();
        self.phase[r] = Phase::Done;
        self.check_cleanup(r, &report, &alive_before, &killed_before)
    }

    fn inject(&mut self, faults: &Cleanup) {
        if faults.fail_list {
            self.engine.fail_lists(1);
            self.failures += 1;
        }
        self.engine.fail_removes(u32::from(faults.fail_removes));
        self.failures += u32::from(faults.fail_removes);
    }

    fn check_cleanup(
        &self,
        r: usize,
        report: &Report,
        alive_before: &[(usize, HashSet<String>)],
        killed_before: &HashSet<String>,
    ) -> Result<(), TestCaseError> {
        // CP-1 `NeverRemoveInProgress` (FR-004).
        for (q, before) in alive_before {
            prop_assert_eq!(
                &self.held_by(*q),
                before,
                "a cleanup removed containers of owner {} in progress",
                q
            );
        }
        // CP-2 `OwnContainersGone` (FR-001, FR-002, FR-005): what remains is what the engine
        // failed to remove, and the warning names exactly that.
        let remaining = self.held_by(r);
        let named: HashSet<String> = report.not_removed.iter().cloned().collect();
        let remaining_ids = self.ids_of(&remaining);
        let own_named: HashSet<String> = named.intersection(&self.ids[r]).cloned().collect();
        prop_assert_eq!(
            own_named,
            remaining_ids,
            "the warning does not name exactly the leftovers"
        );
        // CP-3 `NextRunRemovesKilled` (FR-003): with a working listing, a killed owner's
        // containers are gone unless the engine failed their removal.
        if !report.listing_failed {
            let left: HashSet<String> = killed_before
                .iter()
                .filter(|name| self.engine.names().contains(name))
                .cloned()
                .collect();
            let left_ids = self.ids_of(&left);
            prop_assert!(
                left_ids.is_subset(&named),
                "a killed owner's container stayed without a warning: {left:?}"
            );
        }
        Ok(())
    }

    /// Engine IDs of the containers with these names.
    fn ids_of(&self, names: &HashSet<String>) -> HashSet<String> {
        use testkit::containers::engine::Engine;
        self.engine
            .list(PACKAGE_LABEL)
            .unwrap()
            .into_iter()
            .filter(|c| names.contains(&c.name))
            .map(|c| c.id)
            .collect()
    }

    /// CP-4 `LeftoverRemoved` (FR-003, FR-005): after more healthy later cleanups than engine
    /// failures, no container of an ended owner remains.
    fn check_leftovers_removed(&mut self) -> Result<(), TestCaseError> {
        for _ in 0..=self.failures {
            let later = self.new_owner();
            let creation = later.begin_creation().unwrap();
            later.finish_creation(&creation, None);
            later.request_close();
            later.finish_close();
        }
        for r in 0..OWNERS {
            if matches!(self.phase[r], Phase::Done | Phase::Killed) {
                prop_assert_eq!(
                    self.held_by(r),
                    HashSet::new(),
                    "owner {} left a container after later cleanups",
                    r
                );
            }
        }
        Ok(())
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.lock_dir);
    }
}

#[test]
fn cp_1_to_cp_4_hold_on_random_interleavings() {
    let config = Config {
        cases: CASES,
        rng_algorithm: RngAlgorithm::ChaCha,
        rng_seed: RngSeed::Fixed(SEED),
        failure_persistence: None,
        ..Config::default()
    };
    let mut runner = TestRunner::new(config);
    let result = runner.run(
        &proptest::collection::vec(action(), 0..MAX_ACTIONS),
        |actions| {
            let mut world = World::new();
            for action in &actions {
                world.apply(action)?;
            }
            world.check_leftovers_removed()
        },
    );
    if let Err(failure) = result {
        panic!("{failure}\nseed: {SEED:#x}");
    }
}
