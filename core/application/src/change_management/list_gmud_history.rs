use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::GmudHistoryEntry;
use super::ports::GmudHistory;
use crate::{Actor, ApplicationError};

pub struct ListGmudHistoryQuery {
    pub id: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ListGmudHistoryOutput {
    pub entries: Vec<GmudHistoryEntry>,
}

/// A auditoria de uma GMUD, do registro mais antigo ao mais novo. Quem pode ler a GMUD pode ler
/// a sua auditoria; uma GMUD removida mantém a sua.
pub struct ListGmudHistory<H> {
    history: H,
}

impl<H: GmudHistory> ListGmudHistory<H> {
    pub fn new(history: H) -> Self {
        Self { history }
    }

    #[tracing::instrument(name = "change_management.list_gmud_history", skip_all, fields(actor = %actor.id, gmud = %query.id), err(Display))]
    pub async fn execute(
        &self,
        actor: &Actor,
        query: ListGmudHistoryQuery,
    ) -> Result<ListGmudHistoryOutput, ApplicationError> {
        Ok(ListGmudHistoryOutput {
            entries: self.history.of(query.id).await?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::change_management::gmud_fakes::InMemoryGmudAudit;
    use crate::change_management::ports::GmudAuditLog;
    use crate::change_management::{GmudAuditRecord, GmudOperation};
    use crate::testing::member;

    #[tokio::test]
    async fn it_lists_only_the_asked_gmud_entries_oldest_first() {
        let (gmud, other) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let audit = InMemoryGmudAudit::default();
        for (gmud_id, operation, version) in [
            (gmud, GmudOperation::Created, 1),
            (other, GmudOperation::Created, 1),
            (gmud, GmudOperation::Deleted, 1),
        ] {
            audit
                .record(GmudAuditRecord {
                    gmud_id,
                    number: "GMUD-2026-000000000001".to_owned(),
                    operation,
                    version,
                })
                .await
                .unwrap();
        }

        let output = ListGmudHistory::new(audit)
            .execute(&member(), ListGmudHistoryQuery { id: gmud })
            .await
            .unwrap();

        let operations: Vec<_> = output.entries.iter().map(|entry| entry.operation.as_str()).collect();
        assert_eq!(operations, ["created", "deleted"]);
    }
}
