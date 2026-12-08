//! Cleanup: removes a process's own containers and those of owners that ended (FR-001,
//! FR-003, FR-004), and warns when the engine fails (FR-005).

use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::engine::Engine;
use super::mark::is_ended;
use super::{OWNER_LABEL, PACKAGE_LABEL};

/// A container a process asked the engine for. The name is recorded before the request (R4),
/// the ID when the engine answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recorded {
    pub name: String,
    pub id: Option<String>,
}

/// What a cleanup could not do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Containers the engine failed to remove: the recorded or listed ID, else the name.
    pub not_removed: Vec<String>,
    /// The engine failed the listing; only the recorded containers were removed.
    pub listing_failed: bool,
}

impl Report {
    /// The FR-005 warning, if the engine failed anywhere.
    #[must_use]
    pub fn warning(&self) -> Option<String> {
        if self.not_removed.is_empty() && !self.listing_failed {
            return None;
        }
        let listing = if self.listing_failed {
            " The engine failed the container listing."
        } else {
            ""
        };
        Some(format!(
            "warning: test container cleanup incomplete.{listing} Not removed: {}. \
             The next test run removes them.",
            if self.not_removed.is_empty() {
                "(none known)".to_owned()
            } else {
                self.not_removed.join(", ")
            }
        ))
    }
}

/// Removes the containers in `recorded`, and the listed containers of `own_token` and of every
/// owner that ended (its lock file is missing or unlocked; that lock file is deleted). If the
/// listing fails, only the recorded containers. Prints the warning on stderr.
#[must_use]
pub fn run(
    engine: &dyn Engine,
    lock_dir: &Path,
    own_token: Option<&str>,
    recorded: &[Recorded],
) -> Report {
    let mut targets: Vec<(String, String)> = recorded
        .iter()
        .map(|r| {
            (
                r.name.clone(),
                r.id.clone().unwrap_or_else(|| r.name.clone()),
            )
        })
        .collect();
    let mut report = Report::default();
    match engine.list(PACKAGE_LABEL) {
        Ok(listed) => {
            let mut ended: HashMap<String, bool> = HashMap::new();
            for container in listed {
                let Some(owner) = container.labels.get(OWNER_LABEL) else {
                    continue;
                };
                let take = own_token == Some(owner.as_str())
                    || *ended
                        .entry(owner.clone())
                        .or_insert_with(|| is_ended(lock_dir, owner));
                if take {
                    targets.push((container.name, container.id));
                }
            }
            delete_ended_lock_files(lock_dir, own_token);
        }
        Err(_) => report.listing_failed = true,
    }
    let mut seen = HashSet::new();
    for (name, reference) in targets {
        // A listed container is also recorded: remove it once, by the first reference.
        if seen.insert(name) && engine.remove(&reference).is_err() {
            report.not_removed.push(reference);
        }
    }
    if let Some(warning) = report.warning() {
        eprintln!("{warning}");
    }
    report
}

/// Deletes the lock file of every owner that ended, also one that left no container (the model's
/// `Observe` step). A file that is not alive is deleted by [`is_ended`].
fn delete_ended_lock_files(lock_dir: &Path, own_token: Option<&str>) {
    let Ok(entries) = std::fs::read_dir(lock_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let token = path.file_stem().and_then(|stem| stem.to_str());
        if let Some(token) =
            token.filter(|t| path.extension().is_some_and(|e| e == "lock") && Some(*t) != own_token)
        {
            let _ = is_ended(lock_dir, token);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Recorded, run};
    use crate::containers::engine::FakeEngine;

    /// FR-005: when the engine fails the listing and every removal, the warning names each
    /// recorded container by its ID, else by its name (R4).
    #[test]
    fn edge_engine_failure_warns_with_recorded_ids() {
        let recorded = [
            Recorded {
                name: "tasklists-test-token-1".to_owned(),
                id: Some("0123abcd".to_owned()),
            },
            Recorded {
                name: "tasklists-test-token-2".to_owned(),
                id: None,
            },
        ];
        let report = run(
            &FakeEngine::failing(),
            Path::new("/nonexistent-lock-dir"),
            Some("token"),
            &recorded,
        );
        assert!(report.listing_failed);
        assert_eq!(report.not_removed, ["0123abcd", "tasklists-test-token-2"]);
        let warning = report.warning().unwrap();
        assert!(warning.contains("0123abcd"), "{warning}");
        assert!(warning.contains("tasklists-test-token-2"), "{warning}");
    }
}
