use domain::change_management::{GmudEvent, GmudId};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::ports::{GmudAuditLog, GmudRepository};
use super::{GmudAuditRecord, GmudOperation};
use crate::ports::{EventPublisher, UnitOfWork};
use crate::{Actor, ApplicationError};

pub struct DeleteGmudCommand {
    pub id: Uuid,
    /// The version the client last saw; `None` skips the check.
    pub expected_version: Option<u64>,
}

/// The gmud that was deleted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct DeleteGmudOutput {
    pub id: Uuid,
}

pub struct DeleteGmud<R, A, P, U> {
    gmuds: R,
    audit: A,
    events: P,
    transaction: U,
}

impl<R: GmudRepository, A: GmudAuditLog, P: EventPublisher<GmudEvent>, U: UnitOfWork> DeleteGmud<R, A, P, U> {
    pub fn new(gmuds: R, audit: A, events: P, transaction: U) -> Self {
        Self {
            gmuds,
            audit,
            events,
            transaction,
        }
    }

    /// Remove a GMUD; a auditoria guarda a remoção. Qualquer ator pode remover enquanto não houver
    /// autenticação.
    #[tracing::instrument(name = "change_management.delete_gmud", skip_all, fields(actor = %actor.id, gmud = %command.id), err(Display))]
    pub async fn execute(
        &self,
        actor: &Actor,
        command: DeleteGmudCommand,
    ) -> Result<DeleteGmudOutput, ApplicationError> {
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

                gmud.remove();
                self.gmuds.remove(&gmud).await?;
                self.audit
                    .record(GmudAuditRecord {
                        gmud_id: command.id,
                        number: gmud.number().as_str().to_owned(),
                        operation: GmudOperation::Deleted,
                        version: gmud.version(),
                    })
                    .await?;
                self.events.publish(gmud.pull_events()).await?;

                Ok(DeleteGmudOutput { id: command.id })
            }))
            .await
    }
}

#[cfg(test)]
mod tests {
    use domain::change_management::{
        Gmud, GmudBusinessApprover, GmudCcmDecidedBy, GmudCcmDecision, GmudChangeType, GmudDetails, GmudEndTime,
        GmudEstimatedDuration, GmudNumber, GmudOwner, GmudOwnerEmail, GmudRequester, GmudStartTime, GmudTicket,
        GmudTitle,
    };

    use super::*;
    use crate::change_management::gmud_fakes::{InMemoryGmudAudit, InMemoryGmuds};
    use crate::testing::{InlineTransaction, RecordedEvents, member};

    #[tokio::test]
    async fn it_deletes_the_gmud_and_publishes_its_removal() {
        let gmuds = InMemoryGmuds::default();
        let id = Uuid::from_u128(1);
        gmuds
            .add(&Gmud::create(
                GmudId::new(id),
                GmudDetails {
                    number: GmudNumber::parse("GMUD-2026-0123456789ab").unwrap(),
                    title: GmudTitle::parse("Example").unwrap(),
                    ticket: GmudTicket::parse("Example").unwrap(),
                    change_date: jiff::civil::date(2026, 1, 31),
                    start_time: GmudStartTime::parse("17:00").unwrap(),
                    end_time: GmudEndTime::parse("20:00").unwrap(),
                    estimated_duration: Some(GmudEstimatedDuration::parse("Example").unwrap()),
                    impacted_areas: "Example text".to_owned(),
                    requester: GmudRequester::parse("Example").unwrap(),
                    business_approver: Some(GmudBusinessApprover::parse("Example").unwrap()),
                    impacted_services: "Example text".to_owned(),
                    tested_in_staging: true,
                    staging_evidence: Some("Example text".to_owned()),
                    tested_by: Some("Example text".to_owned()),
                    owner: GmudOwner::parse("Example").unwrap(),
                    owner_email: Some(GmudOwnerEmail::parse("ti@example.com").unwrap()),
                    change_type: GmudChangeType::parse("normal").unwrap(),
                    reasons: "Example text".to_owned(),
                    justification: "Example text".to_owned(),
                    configuration_items: "Example text".to_owned(),
                    solution: "Example text".to_owned(),
                    risks: "Example text".to_owned(),
                    schedule: "Example text".to_owned(),
                    validation_plan: "Example text".to_owned(),
                    communication_plan: "Example text".to_owned(),
                    execution_evidence: Some("Example text".to_owned()),
                    ccm_decision: Some(GmudCcmDecision::parse("approved").unwrap()),
                    ccm_decided_by: Some(GmudCcmDecidedBy::parse("Example").unwrap()),
                    ccm_notes: Some("Example text".to_owned()),
                },
            ))
            .await
            .unwrap();
        let events = RecordedEvents::default();
        let audit = InMemoryGmudAudit::default();
        let delete = DeleteGmud::new(
            gmuds.clone(),
            audit.clone(),
            events.clone(),
            InlineTransaction::default(),
        );

        assert!(matches!(
            delete
                .execute(
                    &member(),
                    DeleteGmudCommand {
                        id,
                        expected_version: Some(9)
                    }
                )
                .await,
            Err(ApplicationError::Conflict)
        ));
        delete
            .execute(
                &member(),
                DeleteGmudCommand {
                    id,
                    expected_version: Some(1),
                },
            )
            .await
            .unwrap();

        assert!(gmuds.find(GmudId::new(id)).await.unwrap().is_none());
        assert_eq!(events.all(), [GmudEvent::Removed { id: GmudId::new(id) }]);
        assert_eq!(audit.operations(id), ["deleted"]);
    }
}
