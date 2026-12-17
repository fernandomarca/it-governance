use domain::change_management::{GmudCcmDecidedBy, GmudCcmDecision, GmudEvent, GmudId};
use uuid::Uuid;

use super::ports::{GmudAuditLog, GmudRepository};
use super::{GmudAuditRecord, GmudOperation, GmudOutput};
use crate::ports::{EventPublisher, UnitOfWork};
use crate::{Actor, ApplicationError};

pub struct DecideGmudCommand {
    pub id: Uuid,
    /// `approved` ou `rejected`.
    pub decision: String,
    /// Quem registra a decisão do CCM, enquanto não houver autenticação.
    pub decided_by: String,
    pub notes: Option<String>,
    /// A versão que o cliente viu por último; `None` dispensa a verificação.
    pub expected_version: Option<u64>,
}

/// Registra a decisão do CCM sobre uma GMUD já criada. A aprovação acontece em outro momento que
/// a criação, por outras pessoas; por isso é um caso de uso (e uma tela) à parte. A decisão é
/// definitiva: uma segunda é recusada (`change_management.gmud_already_decided`, `409`).
pub struct DecideGmud<R, A, P, U> {
    gmuds: R,
    audit: A,
    events: P,
    transaction: U,
}

impl<R: GmudRepository, A: GmudAuditLog, P: EventPublisher<GmudEvent>, U: UnitOfWork> DecideGmud<R, A, P, U> {
    pub fn new(gmuds: R, audit: A, events: P, transaction: U) -> Self {
        Self {
            gmuds,
            audit,
            events,
            transaction,
        }
    }

    #[tracing::instrument(name = "change_management.decide_gmud", skip_all, fields(actor = %actor.id, gmud = %command.id), err(Display))]
    pub async fn execute(&self, actor: &Actor, command: DecideGmudCommand) -> Result<GmudOutput, ApplicationError> {
        let decision = GmudCcmDecision::parse(&command.decision)?;
        let decided_by = GmudCcmDecidedBy::parse(&command.decided_by)?;
        let notes = command.notes.filter(|notes| !notes.trim().is_empty());

        self.transaction
            .run(Box::pin(async move {
                let mut gmud = self
                    .gmuds
                    .find(GmudId::new(command.id))
                    .await?
                    .ok_or(ApplicationError::NotFound)?;
                if command
                    .expected_version
                    .is_some_and(|expected| expected != gmud.version())
                {
                    return Err(ApplicationError::Conflict);
                }

                gmud.decide(decision, decided_by, notes)?;
                let version = self.gmuds.save(&gmud).await?;
                self.audit
                    .record(GmudAuditRecord {
                        gmud_id: command.id,
                        number: gmud.number().as_str().to_owned(),
                        operation: GmudOperation::Decided,
                        version,
                    })
                    .await?;
                self.events.publish(gmud.pull_events()).await?;

                Ok(GmudOutput::new(&gmud, version))
            }))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::change_management::gmud_fakes::{InMemoryGmudAudit, stored_gmud};
    use crate::testing::{InlineTransaction, RecordedEvents, member};

    fn command(id: Uuid, decision: &str, expected_version: Option<u64>) -> DecideGmudCommand {
        DecideGmudCommand {
            id,
            decision: decision.to_owned(),
            decided_by: "Comitê de mudanças".to_owned(),
            notes: Some("Executar fora do expediente".to_owned()),
            expected_version,
        }
    }

    #[tokio::test]
    async fn the_ccm_decision_is_saved_audited_and_announced() {
        let (gmuds, id) = stored_gmud().await;
        let (audit, events) = (InMemoryGmudAudit::default(), RecordedEvents::default());
        let decide = DecideGmud::new(gmuds, audit.clone(), events.clone(), InlineTransaction::default());

        let output = decide
            .execute(&member(), command(id, "approved", Some(1)))
            .await
            .unwrap();

        assert_eq!(output.version, 2);
        assert_eq!(output.ccm_decision.as_deref(), Some("approved"));
        assert_eq!(output.ccm_decided_by.as_deref(), Some("Comitê de mudanças"));
        assert_eq!(output.ccm_notes.as_deref(), Some("Executar fora do expediente"));
        assert_eq!(audit.operations(id), ["decided"]);
        assert_eq!(events.all(), [GmudEvent::Decided { id: GmudId::new(id) }]);
    }

    #[tokio::test]
    async fn an_unknown_decision_a_stale_version_or_a_missing_gmud_is_refused() {
        let (gmuds, id) = stored_gmud().await;
        let decide = DecideGmud::new(
            gmuds,
            InMemoryGmudAudit::default(),
            RecordedEvents::default(),
            InlineTransaction::default(),
        );

        let unknown = decide.execute(&member(), command(id, "maybe", None)).await;
        let stale = decide.execute(&member(), command(id, "approved", Some(7))).await;
        let missing = decide
            .execute(&member(), command(Uuid::from_u128(99), "approved", None))
            .await;

        assert_eq!(
            unknown.unwrap_err().code(),
            "change_management.invalid_gmud_ccm_decision"
        );
        assert!(matches!(stale, Err(ApplicationError::Conflict)));
        assert!(matches!(missing, Err(ApplicationError::NotFound)));
    }

    #[tokio::test]
    async fn a_decided_gmud_cannot_be_decided_again() {
        let (gmuds, id) = stored_gmud().await;
        let audit = InMemoryGmudAudit::default();
        let decide = DecideGmud::new(
            gmuds,
            audit.clone(),
            RecordedEvents::default(),
            InlineTransaction::default(),
        );
        decide.execute(&member(), command(id, "approved", None)).await.unwrap();

        let again = decide.execute(&member(), command(id, "rejected", None)).await;

        assert_eq!(again.unwrap_err().code(), "change_management.gmud_already_decided");
        assert_eq!(audit.operations(id), ["decided"]);
    }
}
