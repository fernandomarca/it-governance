use domain::change_management::{
    GmudBusinessApprover, GmudChangeType, GmudDetails, GmudEndTime, GmudEstimatedDuration, GmudEvent, GmudId,
    GmudOwner, GmudOwnerEmail, GmudRequester, GmudRevision, GmudStartTime, GmudTicket, GmudTitle,
};
use uuid::Uuid;

use super::ports::{GmudAuditLog, GmudRepository};
use super::{GmudAuditRecord, GmudOperation, GmudOutput};
use crate::ports::{EventPublisher, UnitOfWork};
use crate::{Actor, ApplicationError};

pub struct UpdateGmudCommand {
    pub id: Uuid,
    pub title: String,
    pub ticket: String,
    pub change_date: jiff::civil::Date,
    pub start_time: String,
    pub end_time: String,
    pub estimated_duration: Option<String>,
    pub impacted_areas: String,
    pub requester: String,
    pub business_approver: Option<String>,
    pub impacted_services: String,
    pub tested_in_staging: bool,
    pub staging_evidence: Option<String>,
    pub tested_by: Option<String>,
    pub owner: String,
    pub owner_email: Option<String>,
    pub change_type: String,
    pub reasons: String,
    pub justification: String,
    pub configuration_items: String,
    pub solution: String,
    pub risks: String,
    pub schedule: String,
    pub validation_plan: String,
    pub communication_plan: String,
    pub execution_evidence: Option<String>,

    /// The version the client last saw; `None` skips the check.
    pub expected_version: Option<u64>,
}

pub struct UpdateGmud<R, A, P, U> {
    gmuds: R,
    audit: A,
    events: P,
    transaction: U,
}

impl<R: GmudRepository, A: GmudAuditLog, P: EventPublisher<GmudEvent>, U: UnitOfWork> UpdateGmud<R, A, P, U> {
    pub fn new(gmuds: R, audit: A, events: P, transaction: U) -> Self {
        Self {
            gmuds,
            audit,
            events,
            transaction,
        }
    }

    /// Edita o conteúdo da GMUD; o número não muda. Aprovada não pode ser editada
    /// (`change_management.gmud_approved_locked`, `409`); rejeitada volta a aguardar o CCM
    /// (`resubmitted` na auditoria). Qualquer ator pode editar enquanto não houver autenticação.
    #[tracing::instrument(name = "change_management.update_gmud", skip_all, fields(actor = %actor.id, gmud = %command.id), err(Display))]
    pub async fn execute(&self, actor: &Actor, command: UpdateGmudCommand) -> Result<GmudOutput, ApplicationError> {
        let (id, expected_version) = (GmudId::new(command.id), command.expected_version);

        self.transaction
            .run(Box::pin(async move {
                let mut gmud = self.gmuds.find(id).await?.ok_or(ApplicationError::NotFound)?;
                if expected_version.is_some_and(|expected| expected != gmud.version()) {
                    return Err(ApplicationError::Conflict);
                }

                let details = GmudDetails {
                    number: gmud.number().clone(),
                    title: GmudTitle::parse(&command.title)?,
                    ticket: GmudTicket::parse(&command.ticket)?,
                    change_date: command.change_date,
                    start_time: GmudStartTime::parse(&command.start_time)?,
                    end_time: GmudEndTime::parse(&command.end_time)?,
                    estimated_duration: command
                        .estimated_duration
                        .as_deref()
                        .map(GmudEstimatedDuration::parse)
                        .transpose()?,
                    impacted_areas: command.impacted_areas,
                    requester: GmudRequester::parse(&command.requester)?,
                    business_approver: command
                        .business_approver
                        .as_deref()
                        .map(GmudBusinessApprover::parse)
                        .transpose()?,
                    impacted_services: command.impacted_services,
                    tested_in_staging: command.tested_in_staging,
                    staging_evidence: command.staging_evidence,
                    tested_by: command.tested_by,
                    owner: GmudOwner::parse(&command.owner)?,
                    owner_email: command.owner_email.as_deref().map(GmudOwnerEmail::parse).transpose()?,
                    change_type: GmudChangeType::parse(&command.change_type)?,
                    reasons: command.reasons,
                    justification: command.justification,
                    configuration_items: command.configuration_items,
                    solution: command.solution,
                    risks: command.risks,
                    schedule: command.schedule,
                    validation_plan: command.validation_plan,
                    communication_plan: command.communication_plan,
                    execution_evidence: command.execution_evidence,
                    ccm_decision: None,
                    ccm_decided_by: None,
                    ccm_notes: None,
                };
                let operation = match gmud.update(details)? {
                    GmudRevision::Edited => GmudOperation::Updated,
                    GmudRevision::Resubmitted => GmudOperation::Resubmitted,
                };
                let version = self.gmuds.save(&gmud).await?;
                self.audit
                    .record(GmudAuditRecord {
                        gmud_id: gmud.id().value(),
                        number: gmud.number().as_str().to_owned(),
                        operation,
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
    use domain::change_management::{Gmud, GmudNumber};

    use super::*;
    use crate::change_management::gmud_fakes::{InMemoryGmudAudit, InMemoryGmuds, stored_gmud};
    use crate::change_management::{DecideGmud, DecideGmudCommand};
    use crate::testing::{InlineTransaction, RecordedEvents, member};

    async fn stored() -> (InMemoryGmuds, Uuid) {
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
                    ccm_decision: None,
                    ccm_decided_by: None,
                    ccm_notes: None,
                },
            ))
            .await
            .unwrap();
        (gmuds, id)
    }

    fn command(id: Uuid, expected_version: Option<u64>) -> UpdateGmudCommand {
        UpdateGmudCommand {
            id,
            title: "Changed".to_owned(),
            ticket: "Changed".to_owned(),
            change_date: jiff::civil::date(2026, 2, 28),
            start_time: "18:00".to_owned(),
            end_time: "21:30".to_owned(),
            estimated_duration: Some("Changed".to_owned()),
            impacted_areas: "Changed text".to_owned(),
            requester: "Changed".to_owned(),
            business_approver: Some("Changed".to_owned()),
            impacted_services: "Changed text".to_owned(),
            tested_in_staging: false,
            staging_evidence: Some("Changed text".to_owned()),
            tested_by: Some("Changed text".to_owned()),
            owner: "Changed".to_owned(),
            owner_email: Some("mudancas@example.com".to_owned()),
            change_type: "emergency".to_owned(),
            reasons: "Changed text".to_owned(),
            justification: "Changed text".to_owned(),
            configuration_items: "Changed text".to_owned(),
            solution: "Changed text".to_owned(),
            risks: "Changed text".to_owned(),
            schedule: "Changed text".to_owned(),
            validation_plan: "Changed text".to_owned(),
            communication_plan: "Changed text".to_owned(),
            execution_evidence: Some("Changed text".to_owned()),
            expected_version,
        }
    }

    #[tokio::test]
    async fn it_updates_a_pending_gmud_keeping_its_number_and_audits_it() {
        let (gmuds, id) = stored().await;
        let events = RecordedEvents::default();
        let audit = InMemoryGmudAudit::default();
        let update = UpdateGmud::new(
            gmuds.clone(),
            audit.clone(),
            events.clone(),
            InlineTransaction::default(),
        );

        let output = update.execute(&member(), command(id, Some(1))).await.unwrap();

        assert_eq!(output.version, 2);
        let stored = gmuds.find(GmudId::new(id)).await.unwrap().unwrap();
        assert_eq!(
            stored.details(),
            &GmudDetails {
                number: GmudNumber::parse("GMUD-2026-0123456789ab").unwrap(),
                title: GmudTitle::parse("Changed").unwrap(),
                ticket: GmudTicket::parse("Changed").unwrap(),
                change_date: jiff::civil::date(2026, 2, 28),
                start_time: GmudStartTime::parse("18:00").unwrap(),
                end_time: GmudEndTime::parse("21:30").unwrap(),
                estimated_duration: Some(GmudEstimatedDuration::parse("Changed").unwrap()),
                impacted_areas: "Changed text".to_owned(),
                requester: GmudRequester::parse("Changed").unwrap(),
                business_approver: Some(GmudBusinessApprover::parse("Changed").unwrap()),
                impacted_services: "Changed text".to_owned(),
                tested_in_staging: false,
                staging_evidence: Some("Changed text".to_owned()),
                tested_by: Some("Changed text".to_owned()),
                owner: GmudOwner::parse("Changed").unwrap(),
                owner_email: Some(GmudOwnerEmail::parse("mudancas@example.com").unwrap()),
                change_type: GmudChangeType::parse("emergency").unwrap(),
                reasons: "Changed text".to_owned(),
                justification: "Changed text".to_owned(),
                configuration_items: "Changed text".to_owned(),
                solution: "Changed text".to_owned(),
                risks: "Changed text".to_owned(),
                schedule: "Changed text".to_owned(),
                validation_plan: "Changed text".to_owned(),
                communication_plan: "Changed text".to_owned(),
                execution_evidence: Some("Changed text".to_owned()),
                ccm_decision: None,
                ccm_decided_by: None,
                ccm_notes: None
            }
        );
        assert_eq!(events.all(), [GmudEvent::Updated { id: GmudId::new(id) }]);
        assert_eq!(audit.operations(id), ["updated"]);
    }

    #[tokio::test]
    async fn a_stale_version_or_a_missing_gmud_is_refused() {
        let (gmuds, id) = stored().await;
        let update = UpdateGmud::new(
            gmuds,
            InMemoryGmudAudit::default(),
            RecordedEvents::default(),
            InlineTransaction::default(),
        );

        let stale = update.execute(&member(), command(id, Some(7))).await;
        let missing = update.execute(&member(), command(Uuid::from_u128(2), None)).await;

        assert!(matches!(stale, Err(ApplicationError::Conflict)));
        assert!(matches!(missing, Err(ApplicationError::NotFound)));
    }

    async fn decided(decision: &str) -> (InMemoryGmuds, Uuid) {
        let (gmuds, id) = stored_gmud().await;
        DecideGmud::new(
            gmuds.clone(),
            InMemoryGmudAudit::default(),
            RecordedEvents::default(),
            InlineTransaction::default(),
        )
        .execute(
            &member(),
            DecideGmudCommand {
                id,
                decision: decision.to_owned(),
                decided_by: "Comitê".to_owned(),
                notes: None,
                expected_version: None,
            },
        )
        .await
        .unwrap();
        (gmuds, id)
    }

    #[tokio::test]
    async fn an_approved_gmud_cannot_be_edited() {
        let (gmuds, id) = decided("approved").await;
        let audit = InMemoryGmudAudit::default();
        let update = UpdateGmud::new(
            gmuds,
            audit.clone(),
            RecordedEvents::default(),
            InlineTransaction::default(),
        );

        let result = update.execute(&member(), command(id, None)).await;

        assert_eq!(result.unwrap_err().code(), "change_management.gmud_approved_locked");
        assert!(audit.operations(id).is_empty());
    }

    #[tokio::test]
    async fn editing_a_rejected_gmud_sends_it_back_to_the_ccm() {
        let (gmuds, id) = decided("rejected").await;
        let audit = InMemoryGmudAudit::default();
        let update = UpdateGmud::new(
            gmuds,
            audit.clone(),
            RecordedEvents::default(),
            InlineTransaction::default(),
        );

        let output = update.execute(&member(), command(id, None)).await.unwrap();

        assert_eq!(output.ccm_decision, None);
        assert_eq!(output.version, 3);
        assert_eq!(audit.operations(id), ["resubmitted"]);
    }
}
