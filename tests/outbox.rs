use infrastructure::outbox::{self, MAX_ATTEMPTS, OutboxMessageModel};
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use uuid::Uuid;

fn gmud(start_time: &str) -> serde_json::Value {
    json!({
        "title": "Implantação", "ticket": "GLPI 1", "change_date": "2026-11-30",
        "start_time": start_time, "end_time": "20:00", "impacted_areas": "Financeiro",
        "requester": "RH", "impacted_services": "ERP", "tested_in_staging": true, "owner": "TI",
        "change_type": "normal", "reasons": "[]", "justification": "Sair da planilha",
        "configuration_items": "ERP", "solution": "Nova rotina", "risks": "[]", "schedule": "[]",
        "validation_plan": "[]", "communication_plan": "[]"
    })
}

#[laravel::test]
async fn events_are_recorded_with_the_aggregate_and_delivered_after_the_commit(app: Application) {
    app.post("/api/gmuds").json(gmud("17:00")).await.assert_created();

    app.assert_database_has(
        "outbox_messages",
        json!({ "event_type": "change_management.gmud_created", "event_version": 1 }),
    )
    .await;
    app.assert_database_missing("outbox_messages", json!({ "published_at": null }))
        .await;
}

#[laravel::test]
async fn a_rejected_write_records_no_event(app: Application) {
    app.post("/api/gmuds")
        .json(gmud("5h"))
        .await
        .assert_invalid(&["start_time"]);

    app.assert_database_count("outbox_messages", 0).await;
}

#[laravel::test]
async fn the_relay_delivers_messages_left_pending(app: Application) {
    let queue = queue::fake();
    app.post("/api/gmuds").json(gmud("17:00")).await.assert_created();
    app.assert_database_has("outbox_messages", json!({ "published_at": null }))
        .await;

    drop(queue);
    let delivered = outbox::relay(10).await.unwrap();

    assert_eq!(delivered, 1);
    app.assert_database_missing("outbox_messages", json!({ "published_at": null }))
        .await;
}

#[laravel::test]
async fn messages_carry_the_requests_correlation_id(app: Application) {
    app.post("/api/gmuds")
        .header("x-request-id", "req-correlation-1")
        .json(gmud("17:00"))
        .await
        .assert_created()
        .assert_header("x-request-id", "req-correlation-1");

    app.assert_database_has("outbox_messages", json!({ "correlation_id": "req-correlation-1" }))
        .await;
}

async fn stored(event_type: &str, attempts: i32, published_at: Option<Timestamp>) -> OutboxMessageModel {
    create!(OutboxMessageModel {
        event_type,
        event_version: 1,
        aggregate_id: Uuid::from_u128(1),
        payload: json!({}),
        correlation_id: None::<String>,
        attempts,
        last_error: None::<String>,
        published_at,
        failed_at: None::<Timestamp>,
    })
    .await
    .unwrap()
}

#[laravel::test]
async fn a_message_that_keeps_failing_is_set_aside_until_retried(app: Application) {
    let _queue = queue::fake();
    let message = stored("no-such-context.event_sent", MAX_ATTEMPTS - 1, None).await;

    assert_eq!(outbox::relay(10).await.unwrap(), 0);
    app.assert_database_has(
        "outbox_messages",
        json!({ "id": message.id, "attempts": MAX_ATTEMPTS, "last_error": "no context delivers `no-such-context.event_sent`" }),
    )
    .await;
    app.assert_database_missing("outbox_messages", json!({ "failed_at": null }))
        .await;

    outbox::relay(10).await.unwrap();
    app.assert_database_has("outbox_messages", json!({ "attempts": MAX_ATTEMPTS }))
        .await;

    assert_eq!(outbox::retry(Some(message.id)).await.unwrap(), 1);
    app.assert_database_has(
        "outbox_messages",
        json!({ "id": message.id, "attempts": 0, "failed_at": null }),
    )
    .await;
}

#[laravel::test]
async fn a_failed_delivery_is_retried_until_the_limit(app: Application) {
    stored("no-such-context.event_sent", 0, None).await;

    outbox::relay(10).await.unwrap();

    app.assert_database_has("outbox_messages", json!({ "attempts": 1, "failed_at": null }))
        .await;
}

#[laravel::test]
async fn pruning_deletes_only_messages_delivered_before_the_cutoff(app: Application) {
    let now: Timestamp = laravel::now().into();
    let old = stored("change_management.gmud_created", 0, Some(now - 240.hours())).await;
    let recent = stored("change_management.gmud_created", 0, Some(now - 24.hours())).await;
    let pending = stored("change_management.gmud_created", 0, None).await;

    assert_eq!(outbox::prune(now - 168.hours()).await.unwrap(), 1);

    app.assert_database_missing("outbox_messages", json!({ "id": old.id }))
        .await;
    app.assert_database_has("outbox_messages", json!({ "id": recent.id }))
        .await;
    app.assert_database_has("outbox_messages", json!({ "id": pending.id }))
        .await;
}
