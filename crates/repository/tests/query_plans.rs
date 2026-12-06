//! Every production query is index-backed (constitution Principle VII). Each file in
//! `queries/` is planned with sequential scans disabled; a `Seq Scan` node left in the plan
//! means no index can serve the query. New query files are picked up automatically; the
//! test-only files in `tests/queries/` are not checked (test counts may scan).

mod common;

use std::path::{Path, PathBuf};
use std::str::FromStr;

use common::{Ids, JsonEncoder, run, shared_db, shared_db_url};
use domain::ports::{NewTask, TaskIdGenerator, TaskListRepository};
use serde_json::Value;
use sqlx::postgres::{PgConnectOptions, PgConnection};
use sqlx::{Connection, Row};
use testkit::{a_list, a_task_title};

/// Lists and tasks per list in the filled database.
const LISTS: usize = 20;
const TASKS_PER_LIST: usize = 5;
/// Plan node type that reads a whole table.
const SEQ_SCAN: &str = "Seq Scan";

/// Fills the shared database through the repository, with testkit builders.
async fn fill() {
    let repo = shared_db().await.task_lists();
    let ids = Ids::seeded(601);
    for _ in 0..LISTS {
        let list = a_list().build_with(&ids.ids);
        repo.create_list(list.clone(), &ids.write(), &JsonEncoder)
            .await
            .unwrap();
        for _ in 0..TASKS_PER_LIST {
            let task = NewTask {
                id: ids.ids.next_task_id(),
                title: a_task_title(),
                created_at: ids.now(),
            };
            repo.add_task(list.id(), task, &ids.write(), &JsonEncoder)
                .await
                .unwrap();
        }
    }
}

/// A connection that plans without sequential scans: a connection setting, not SQL.
async fn no_seqscan_connection() -> PgConnection {
    let options = PgConnectOptions::from_str(&shared_db_url().await)
        .unwrap()
        .options([("enable_seqscan", "off")]);
    PgConnection::connect_with(&options).await.unwrap()
}

fn query_files() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("queries");
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "sql"))
        .collect();
    files.sort();
    files
}

/// Node types anywhere in a JSON plan tree.
fn node_types(plan: &Value, out: &mut Vec<String>) {
    if let Some(node_type) = plan.get("Node Type").and_then(Value::as_str) {
        out.push(node_type.to_owned());
    }
    for child in plan
        .get("Plans")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        node_types(child, out);
    }
}

/// The plan node types of one query file, planned without sequential scans. Panics if the file
/// cannot be read or planned.
async fn plan_node_types(connection: &mut PgConnection, file: &Path) -> Vec<String> {
    let prefix = include_str!("queries/explain_prefix.sql");
    let query =
        std::fs::read_to_string(file).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    // Simple query protocol: GENERIC_PLAN accepts `$n` without bound values.
    let explain = format!("{prefix}{query}");
    let row = sqlx::raw_sql(&explain)
        .fetch_one(&mut *connection)
        .await
        .unwrap_or_else(|error| panic!("{}: {error}", file.display()));
    let plans: Value = row.get(0);
    let mut types = Vec::new();
    for entry in plans.as_array().into_iter().flatten() {
        node_types(&entry["Plan"], &mut types);
    }
    assert!(!types.is_empty(), "{}: empty plan", file.display());
    types
}

#[test]
fn every_query_is_index_backed() {
    run(async {
        fill().await;
        let mut connection = no_seqscan_connection().await;
        let files = query_files();
        assert!(!files.is_empty(), "no query files found");
        let mut scans = Vec::new();
        for file in &files {
            let types = plan_node_types(&mut connection, file).await;
            if types.iter().any(|node| node == SEQ_SCAN) {
                scans.push(format!("{}: {types:?}", file.display()));
            }
        }
        assert!(
            scans.is_empty(),
            "queries with a sequential scan: {scans:#?}"
        );
    });
}

/// 002 FR-006: a status change locks the task row by its primary key before the proved rule
/// decides (research R3); the lock query must exist and use the index.
#[test]
fn locking_a_task_for_a_status_change_is_index_backed() {
    run(async {
        fill().await;
        let mut connection = no_seqscan_connection().await;
        let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("queries/lock_task_for_status.sql");
        let types = plan_node_types(&mut connection, &file).await;
        assert!(
            types.iter().all(|node| node != SEQ_SCAN),
            "{}: {types:?}",
            file.display()
        );
        assert!(
            types.iter().any(|node| node == "LockRows"),
            "{}: no row lock in {types:?}",
            file.display()
        );
    });
}
