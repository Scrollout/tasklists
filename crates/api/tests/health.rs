//! Health endpoints (constitution Principle VIII).

mod common;

use common::{Injected, TestServer, client, empty_static_dir, start_postgres, state, test_config};

#[tokio::test]
async fn live_is_ok_and_ready_follows_the_database() {
    let postgres = start_postgres().await;
    let dir = empty_static_dir();
    let config = test_config(&postgres.url, dir.path(), &[]);
    let server = TestServer::start(state(config, &Injected::seeded(21))).await;

    let live = client()
        .get(server.url("/health/live"))
        .send()
        .await
        .unwrap();
    assert_eq!(live.status(), 200);
    assert_eq!(
        live.json::<serde_json::Value>().await.unwrap()["status"],
        "ok"
    );

    let ready = client()
        .get(server.url("/health/ready"))
        .send()
        .await
        .unwrap();
    assert_eq!(ready.status(), 200);
    assert_eq!(
        ready.json::<serde_json::Value>().await.unwrap()["status"],
        "ok"
    );

    postgres.container.stop().await.unwrap();

    let ready = client()
        .get(server.url("/health/ready"))
        .send()
        .await
        .unwrap();
    assert_eq!(ready.status(), 503);
    assert_eq!(
        ready.json::<serde_json::Value>().await.unwrap()["status"],
        "unavailable"
    );
    let live = client()
        .get(server.url("/health/live"))
        .send()
        .await
        .unwrap();
    assert_eq!(live.status(), 200);
}
