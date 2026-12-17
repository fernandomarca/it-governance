use infrastructure::change_management::{GmudAuditLogModel, GmudModel};
use laravel::testing::prelude::*;

fn form(title: &'static str, change_type: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        ("title", title),
        ("ticket", "GLPI 3374"),
        ("change_date", "2026-11-30"),
        ("start_time", "17:00"),
        ("end_time", "20:00"),
        ("estimated_duration", "3h"),
        ("impacted_areas", "Financeiro"),
        ("requester", "Recursos Humanos"),
        ("business_approver", ""),
        ("impacted_services", "ERP (produção)"),
        ("tested_in_staging", "on"),
        ("owner", "Responsável da RDM"),
        ("owner_email", "ti@example.com"),
        ("change_type", change_type),
        ("reasons", "[\"improvement\"]"),
        ("justification", "Sair da planilha"),
        ("configuration_items", "ERP"),
        ("solution", "Nova rotina"),
        ("risks", "[{\"risk\":\"Atraso\",\"impact\":\"Alto\"}]"),
        ("schedule", "[]"),
        ("validation_plan", "[]"),
        ("communication_plan", "[]"),
    ]
}

async fn operations(id: uuid::Uuid) -> Vec<String> {
    GmudAuditLogModel::query()
        .filter(GmudAuditLogModel::gmud_id.eq(id))
        .order_by(GmudAuditLogModel::id.asc())
        .get()
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.operation)
        .collect()
}

#[laravel::test]
async fn a_gmud_is_created_edited_decided_and_removed_without_signing_in(app: Application) {
    app.get("/").await.assert_redirect_to("/gmuds");
    app.get("/gmuds/create")
        .await
        .assert_inertia()
        .component("ChangeManagement/Gmuds/Create");
    app.post("/gmuds")
        .from("/gmuds/create")
        .form(form("Implantação", "normal"))
        .await
        .assert_redirect_to("/gmuds");

    let gmud = GmudModel::query().first().await.unwrap().unwrap();
    assert!(gmud.number.starts_with("GMUD-"));
    assert_eq!(gmud.ccm_decision, None);
    let id = gmud.id;

    let mut changed = form("Implantação revisada", "emergency");
    changed.push(("expected_version", "1"));
    app.put(format!("/gmuds/{id}"))
        .from(&format!("/gmuds/{id}/edit"))
        .form(changed)
        .await
        .assert_redirect_to("/gmuds");

    app.get(format!("/gmuds/{id}/decision"))
        .await
        .assert_inertia()
        .component("ChangeManagement/Gmuds/Decision")
        .equals("gmud.version", 2);
    app.put(format!("/gmuds/{id}/decision"))
        .from(&format!("/gmuds/{id}/decision"))
        .form([
            ("decision", "approved"),
            ("decided_by", "Comitê de mudanças"),
            ("notes", "Executar fora do expediente"),
            ("expected_version", "2"),
        ])
        .await
        .assert_redirect_to("/gmuds");
    app.assert_database_has(
        "gmuds",
        json!({ "id": id, "version": 3, "ccm_decision": "approved", "number": gmud.number }),
    )
    .await;

    app.get(format!("/gmuds/{id}"))
        .await
        .assert_inertia()
        .component("ChangeManagement/Gmuds/Show")
        .equals("gmud.ccm_decision", "approved")
        .has_count("history", 3);
    app.get(format!("/gmuds/{id}/edit"))
        .await
        .assert_inertia()
        .component("ChangeManagement/Gmuds/Edit")
        .has_count("history", 3)
        .equals("history.2.operation", "decided");

    app.delete(format!("/gmuds/{id}")).await.assert_redirect_to("/gmuds");
    assert_eq!(operations(id).await, ["created", "updated", "decided", "deleted"]);
}

#[laravel::test]
async fn removing_is_logical_the_row_stays_in_the_database(app: Application) {
    app.post("/gmuds").form(form("Implantação", "normal")).await;
    let id = GmudModel::query().first().await.unwrap().unwrap().id;

    app.delete(format!("/gmuds/{id}")).await.assert_redirect_to("/gmuds");

    let row = GmudModel::find(id).await.unwrap().expect("a linha continua no banco");
    assert!(row.deleted_at.is_some());
    app.get("/gmuds").await.assert_inertia().has_count("gmuds.data", 0);
    app.get(format!("/gmuds/{id}")).await.assert_not_found();
    app.get(format!("/gmuds/{id}/edit")).await.assert_not_found();
    app.delete(format!("/gmuds/{id}")).await.assert_not_found();
}

#[laravel::test]
async fn the_ccm_decision_is_final(app: Application) {
    app.post("/gmuds").form(form("Implantação", "normal")).await;
    let id = GmudModel::query().first().await.unwrap().unwrap().id;
    app.put(format!("/gmuds/{id}/decision"))
        .form([("decision", "approved"), ("decided_by", "Comitê")])
        .await
        .assert_redirect_to("/gmuds");

    app.put(format!("/gmuds/{id}/decision"))
        .header("accept", "application/json")
        .form([("decision", "rejected"), ("decided_by", "Comitê")])
        .await
        .assert_status(409)
        .assert_json_path("code", "change_management.gmud_already_decided");

    app.assert_database_has("gmuds", json!({ "id": id, "ccm_decision": "approved", "version": 2 }))
        .await;
    assert_eq!(operations(id).await, ["created", "decided"]);
}

#[laravel::test]
async fn editing_a_rejected_gmud_sends_it_back_to_the_ccm(app: Application) {
    app.post("/gmuds").form(form("Implantação", "normal")).await;
    let id = GmudModel::query().first().await.unwrap().unwrap().id;
    app.put(format!("/gmuds/{id}/decision"))
        .form([
            ("decision", "rejected"),
            ("decided_by", "Comitê"),
            ("notes", "Falta plano de retorno"),
        ])
        .await;

    app.put(format!("/gmuds/{id}"))
        .form(form("Implantação com plano de retorno", "normal"))
        .await
        .assert_redirect_to("/gmuds");

    app.assert_database_has(
        "gmuds",
        json!({ "id": id, "ccm_decision": null, "ccm_decided_by": null, "ccm_notes": null, "version": 3 }),
    )
    .await;
    app.put(format!("/gmuds/{id}/decision"))
        .form([("decision", "approved"), ("decided_by", "Comitê")])
        .await
        .assert_redirect_to("/gmuds");
    assert_eq!(operations(id).await, ["created", "decided", "resubmitted", "decided"]);
}

#[laravel::test]
async fn an_approved_gmud_cannot_be_edited(app: Application) {
    app.post("/gmuds").form(form("Implantação", "normal")).await;
    let id = GmudModel::query().first().await.unwrap().unwrap().id;
    app.put(format!("/gmuds/{id}/decision"))
        .form([("decision", "approved"), ("decided_by", "Comitê")])
        .await;

    app.put(format!("/gmuds/{id}"))
        .header("accept", "application/json")
        .form(form("Outro título", "normal"))
        .await
        .assert_status(409)
        .assert_json_path("code", "change_management.gmud_approved_locked");

    app.assert_database_has("gmuds", json!({ "id": id, "title": "Implantação", "version": 2 }))
        .await;
}

#[laravel::test]
async fn invalid_forms_are_sent_back_with_their_errors(app: Application) {
    app.post("/gmuds")
        .from("/gmuds/create")
        .form(form("Implantação", "urgent"))
        .await
        .assert_redirect_back_with_errors(&["change_type"]);
    assert!(GmudModel::query().first().await.unwrap().is_none());

    app.post("/gmuds").form(form("Implantação", "normal")).await;
    let id = GmudModel::query().first().await.unwrap().unwrap().id;
    app.put(format!("/gmuds/{id}/decision"))
        .from(&format!("/gmuds/{id}/decision"))
        .form([("decision", "maybe"), ("decided_by", "")])
        .await
        .assert_redirect_back_with_errors(&["decided_by"]);
}
