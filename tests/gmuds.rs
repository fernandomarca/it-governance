use infrastructure::identity::UserModel;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;
use uuid::Uuid;

async fn member() -> UserModel {
    create!(UserModel::factory() { email: "member@example.test" })
        .await
        .unwrap()
}

fn gmud(title: &str) -> Value {
    json!({
        "title": title,
        "ticket": "GLPI 3374",
        "change_date": "2026-11-30",
        "start_time": "17:00",
        "end_time": "20:00",
        "estimated_duration": "3h",
        "impacted_areas": "Financeiro",
        "requester": "Recursos Humanos",
        "business_approver": null,
        "impacted_services": "ERP (produção)",
        "tested_in_staging": true,
        "owner": "Responsável da RDM",
        "owner_email": "ti@example.com",
        "change_type": "normal",
        "reasons": "[\"improvement\"]",
        "justification": "Sair da planilha",
        "configuration_items": "ERP",
        "solution": "Nova rotina",
        "risks": "[]",
        "schedule": "[]",
        "validation_plan": "[]",
        "communication_plan": "[]"
    })
}

async fn created(app: &Application, user: &UserModel) -> Value {
    let response: TestResponse = app.post("/api/gmuds").acting_as(user).json(gmud("Implantação")).await;
    response.assert_created();

    response.json()
}

#[laravel::test]
async fn gmuds_go_through_create_list_show_update_and_delete(app: Application) {
    let user = member().await;

    let gmud_created = created(&app, &user).await;
    let id = gmud_created["id"].as_str().unwrap().to_owned();
    let number = gmud_created["number"].as_str().unwrap().to_owned();
    assert_eq!(gmud_created["ccm_decision"], Value::Null);

    app.get("/api/gmuds")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("total", 1)
        .assert_json_path("data.0.id", id.as_str());

    let mut changed = gmud("Implantação revisada");
    changed["expected_version"] = json!(1);
    app.put(format!("/api/gmuds/{id}"))
        .acting_as(&user)
        .json(changed)
        .await
        .assert_ok()
        .assert_json_path("title", "Implantação revisada")
        .assert_json_path("number", number.as_str())
        .assert_json_path("version", 2);
    app.delete(format!("/api/gmuds/{id}?expected_version=2"))
        .acting_as(&user)
        .await
        .assert_no_content();
    app.get(format!("/api/gmuds/{id}"))
        .acting_as(&user)
        .await
        .assert_not_found();
}

#[laravel::test]
async fn the_number_is_the_year_and_the_end_of_the_id(app: Application) {
    let user = member().await;

    let gmud = created(&app, &user).await;
    let (id, number) = (gmud["id"].as_str().unwrap(), gmud["number"].as_str().unwrap());

    let simple = Uuid::parse_str(id).unwrap().simple().to_string();
    assert!(number.starts_with("GMUD-20"), "{number}");
    assert!(number.ends_with(&simple[20..]), "{number} / {id}");
    assert_eq!(number.len(), "GMUD-2026-b2456c376b39".len());
}

#[laravel::test]
async fn a_stale_version_is_refused_with_a_conflict(app: Application) {
    let user = member().await;
    let id = created(&app, &user).await["id"].as_str().unwrap().to_owned();

    let mut changed = gmud("Implantação revisada");
    changed["expected_version"] = json!(7);
    app.put(format!("/api/gmuds/{id}"))
        .acting_as(&user)
        .json(changed)
        .await
        .assert_status(409)
        .assert_json_path("code", "conflict.stale_version");
}

#[laravel::test]
async fn an_unknown_gmud_is_not_found(app: Application) {
    let user = member().await;

    app.get(format!("/api/gmuds/{}", Uuid::from_u128(1)))
        .acting_as(&user)
        .await
        .assert_not_found()
        .assert_json_path("code", "not_found");
}

#[laravel::test]
async fn missing_fields_are_refused(app: Application) {
    let user = member().await;

    app.post("/api/gmuds")
        .acting_as(&user)
        .json(json!({}))
        .await
        .assert_invalid(&[
            "title",
            "ticket",
            "change_date",
            "start_time",
            "end_time",
            "impacted_areas",
            "requester",
            "impacted_services",
            "owner",
            "change_type",
            "reasons",
            "justification",
            "configuration_items",
            "solution",
            "risks",
            "schedule",
            "validation_plan",
            "communication_plan",
        ]);
}

#[laravel::test]
async fn domain_rules_are_reported_on_their_field(app: Application) {
    let user = member().await;
    let mut wrong = gmud("Implantação");
    wrong["start_time"] = json!("5h");

    app.post("/api/gmuds")
        .acting_as(&user)
        .json(wrong)
        .await
        .assert_invalid(&["start_time"]);
}

#[laravel::test]
async fn the_api_still_asks_for_a_token(app: Application) {
    app.get("/api/gmuds").await.assert_unauthorized();
}
