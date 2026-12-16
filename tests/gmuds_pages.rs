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
    app.assert_database_missing("gmuds", json!({ "id": id })).await;
    assert_eq!(operations(id).await, ["created", "updated", "decided", "deleted"]);
}

#[laravel::test]
async fn editing_does_not_touch_the_ccm_decision(app: Application) {
    app.post("/gmuds").form(form("Implantação", "normal")).await;
    let id = GmudModel::query().first().await.unwrap().unwrap().id;
    app.put(format!("/gmuds/{id}/decision"))
        .form([("decision", "rejected"), ("decided_by", "Comitê")])
        .await;

    let mut changed = form("Implantação revisada", "normal");
    changed.push(("ccm_decision", "approved"));
    app.put(format!("/gmuds/{id}"))
        .form(changed)
        .await
        .assert_redirect_to("/gmuds");

    app.assert_database_has("gmuds", json!({ "id": id, "ccm_decision": "rejected" }))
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
