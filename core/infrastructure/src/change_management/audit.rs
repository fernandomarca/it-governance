use application::change_management::ports::{GmudAuditLog, GmudHistory};
use application::change_management::{GmudAuditRecord, GmudHistoryEntry};
use application::ports::Result;
use laravel::model::{create, model};
use laravel::time::Timestamp;
use uuid::Uuid;

use crate::shared::infrastructure;

/// Um registro de `gmud_audit_logs`. `db_user` e `performed_at` vêm dos defaults do banco.
#[model(table = "gmud_audit_logs")]
pub struct GmudAuditLogModel {
    pub id: i64,
    pub gmud_id: Uuid,
    pub number: String,
    pub operation: String,
    pub version: i64,
    #[default]
    pub db_user: String,
    #[default]
    pub performed_at: Timestamp,
}

/// Grava e lê a auditoria das GMUDs; a gravação acontece na transação da alteração.
pub struct LaravelGmudAuditLog;

impl GmudAuditLog for LaravelGmudAuditLog {
    async fn record(&self, record: GmudAuditRecord) -> Result<()> {
        create!(GmudAuditLogModel {
            gmud_id: record.gmud_id,
            number: record.number.as_str(),
            operation: record.operation.as_str(),
            version: record.version as i64,
        })
        .await
        .map_err(infrastructure)?;

        Ok(())
    }
}

impl GmudHistory for LaravelGmudAuditLog {
    async fn of(&self, gmud_id: Uuid) -> Result<Vec<GmudHistoryEntry>> {
        let rows = GmudAuditLogModel::query()
            .filter(GmudAuditLogModel::gmud_id.eq(gmud_id))
            .order_by(GmudAuditLogModel::id.asc())
            .get()
            .await
            .map_err(infrastructure)?;

        Ok(rows
            .into_iter()
            .map(|row| GmudHistoryEntry {
                id: row.id,
                operation: row.operation,
                version: row.version as u64,
                db_user: row.db_user,
                performed_at: row.performed_at,
            })
            .collect())
    }
}
