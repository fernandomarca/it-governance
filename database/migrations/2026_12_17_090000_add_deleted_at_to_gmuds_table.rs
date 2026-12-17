use laravel::db::Transaction;

/// Remoção lógica das GMUDs (remover passa a preencher `deleted_at`, e a linha continua no banco)
/// e a nova operação de auditoria `resubmitted`.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("gmuds", |table| {
            table
                .timestamp("deleted_at")
                .nullable()
                .index()
                .comment("Remoção lógica: quando a GMUD foi removida (UTC); nula enquanto ativa.");
        })
        .await?;

    tx.schema()
        .alter("gmud_audit_logs", |table| {
            table
                .string("operation")
                .length(20)
                .comment("Operação: created, updated, resubmitted, decided ou deleted.")
                .change();
        })
        .await
}
