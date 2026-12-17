use std::io::Write;
use std::sync::{Arc, Mutex};

use laravel::testing::prelude::*;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// O job que entrega o outbox e a entrega do contexto change_management ficam no crate
/// `infrastructure`: só rodam se o app o descobrir (`services.discover("infrastructure")`).
#[laravel::test]
async fn jobs_from_the_infrastructure_crate_are_discovered(app: Application) {
    let logs = Captured::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || writer.clone())
        .with_ansi(false)
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    app.post("/api/gmuds").json(gmud()).await.assert_created();

    let output = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(
        output.contains("change_management event delivered"),
        "a entrega não rodou:\n{output}"
    );
}

pub fn gmud() -> serde_json::Value {
    json!({
        "title": "Implantação", "ticket": "GLPI 1", "change_date": "2026-11-30",
        "start_time": "17:00", "end_time": "20:00", "impacted_areas": "Financeiro",
        "requester": "RH", "impacted_services": "ERP", "tested_in_staging": true, "owner": "TI",
        "change_type": "normal", "reasons": "[]", "justification": "Sair da planilha",
        "configuration_items": "ERP", "solution": "Nova rotina", "risks": "[]", "schedule": "[]",
        "validation_plan": "[]", "communication_plan": "[]"
    })
}
