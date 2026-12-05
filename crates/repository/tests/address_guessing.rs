//! SC-007: of 1,000,000 random list addresses tried against 10,000 stored lists, none opens a
//! list (FR-022, research R1).

mod common;

use common::{Ids, JsonEncoder, run, shared_db};
use domain::ports::{ListIdGenerator, TaskListRepository};
use testkit::a_list;

const STORED_LISTS: usize = 10_000;
const GUESSES: usize = 1_000_000;
const BATCH: usize = 10_000;
/// Concurrent inserts while storing the lists.
const WRITERS: usize = 16;

#[test]
fn sc007_random_addresses_open_no_list() {
    run(async {
        let db = shared_db().await;
        let repo = db.task_lists();
        let stored = std::sync::Arc::new(Ids::seeded(501));
        let mut writers = Vec::new();
        for _ in 0..WRITERS {
            let repo = repo.clone();
            let stored = stored.clone();
            writers.push(tokio::spawn(async move {
                for _ in 0..STORED_LISTS / WRITERS {
                    let list = a_list().build_with(&stored.ids);
                    repo.create_list(list, &stored.write(), &JsonEncoder)
                        .await
                        .unwrap();
                }
            }));
        }
        for writer in writers {
            writer.await.unwrap();
        }
        let guesses = Ids::seeded(502);
        let mut hits = 0_usize;
        for _ in 0..GUESSES / BATCH {
            let batch: Vec<uuid::Uuid> = (0..BATCH)
                .map(|_| guesses.ids.next_list_id().as_uuid())
                .collect();
            hits += sqlx::query_file!("tests/queries/select_lists_by_ids.sql", &batch)
                .fetch_all(db.pool())
                .await
                .unwrap()
                .len();
        }
        assert_eq!(hits, 0);
    });
}
