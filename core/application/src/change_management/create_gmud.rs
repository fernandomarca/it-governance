use domain::change_management::{
    Gmud, GmudBusinessApprover, GmudChangeType, GmudDetails, GmudEndTime, GmudEstimatedDuration, GmudEvent, GmudId,
    GmudNumber, GmudOwner, GmudOwnerEmail, GmudRequester, GmudStartTime, GmudTicket, GmudTitle,
};
use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

use super::ports::{GmudAuditLog, GmudRepository};
use super::{GmudAuditRecord, GmudOperation};
use crate::ports::{Clock, EventPublisher, IdGenerator, UnitOfWork};
use crate::{Actor, ApplicationError};

pub struct CreateGmudCommand {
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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct GmudOutput {
    pub id: Uuid,
    pub number: String,
    pub title: String,
    pub ticket: String,
    #[schema(value_type = String, format = Date)]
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
    pub ccm_decision: Option<String>,
    pub ccm_decided_by: Option<String>,
    pub ccm_notes: Option<String>,

    pub version: u64,
}

impl GmudOutput {
    /// The output of `gmud` as stored at `version`.
    pub fn new(gmud: &Gmud, version: u64) -> Self {
        Self {
            id: gmud.id().value(),
            number: gmud.number().as_str().to_owned(),
            title: gmud.title().as_str().to_owned(),
            ticket: gmud.ticket().as_str().to_owned(),
            change_date: gmud.change_date(),
            start_time: gmud.start_time().as_str().to_owned(),
            end_time: gmud.end_time().as_str().to_owned(),
            estimated_duration: gmud.estimated_duration().map(|value| value.as_str().to_owned()),
            impacted_areas: gmud.impacted_areas().to_owned(),
            requester: gmud.requester().as_str().to_owned(),
            business_approver: gmud.business_approver().map(|value| value.as_str().to_owned()),
            impacted_services: gmud.impacted_services().to_owned(),
            tested_in_staging: gmud.tested_in_staging(),
            staging_evidence: gmud.staging_evidence().map(str::to_owned),
            tested_by: gmud.tested_by().map(str::to_owned),
            owner: gmud.owner().as_str().to_owned(),
            owner_email: gmud.owner_email().map(|value| value.as_str().to_owned()),
            change_type: gmud.change_type().as_str().to_owned(),
            reasons: gmud.reasons().to_owned(),
            justification: gmud.justification().to_owned(),
            configuration_items: gmud.configuration_items().to_owned(),
            solution: gmud.solution().to_owned(),
            risks: gmud.risks().to_owned(),
            schedule: gmud.schedule().to_owned(),
            validation_plan: gmud.validation_plan().to_owned(),
            communication_plan: gmud.communication_plan().to_owned(),
            execution_evidence: gmud.execution_evidence().map(str::to_owned),
            ccm_decision: gmud.ccm_decision().map(|value| value.as_str().to_owned()),
            ccm_decided_by: gmud.ccm_decided_by().map(|value| value.as_str().to_owned()),
            ccm_notes: gmud.ccm_notes().map(str::to_owned),
            version,
        }
    }
}

/// Fuso usado para o ano do número da GMUD: o horário de Brasília, sem horário de verão.
const BRASILIA: jiff::tz::Offset = jiff::tz::offset(-3);

/// Cria uma GMUD sem decisão do CCM, que vem depois por `DecideGmud`. O número é atribuído aqui.
pub struct CreateGmud<R, I, C, A, P, U> {
    gmuds: R,
    ids: I,
    clock: C,
    audit: A,
    events: P,
    transaction: U,
}

impl<R, I, C, A, P, U> CreateGmud<R, I, C, A, P, U>
where
    R: GmudRepository,
    I: IdGenerator,
    C: Clock,
    A: GmudAuditLog,
    P: EventPublisher<GmudEvent>,
    U: UnitOfWork,
{
    pub fn new(gmuds: R, ids: I, clock: C, audit: A, events: P, transaction: U) -> Self {
        Self {
            gmuds,
            ids,
            clock,
            audit,
            events,
            transaction,
        }
    }

    #[tracing::instrument(name = "change_management.create_gmud", skip_all, fields(actor = %actor.id), err(Display))]
    pub async fn execute(&self, actor: &Actor, command: CreateGmudCommand) -> Result<GmudOutput, ApplicationError> {
        let id = GmudId::new(self.ids.next());
        let year = self
            .clock
            .now()
            .to_zoned_datetime(jiff::tz::TimeZone::fixed(BRASILIA))
            .year();
        let details = GmudDetails {
            number: GmudNumber::assign(id, year),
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
        let mut gmud = Gmud::create(id, details);

        self.transaction
            .run(Box::pin(async move {
                let version = self.gmuds.add(&gmud).await?;
                self.audit
                    .record(GmudAuditRecord {
                        gmud_id: gmud.id().value(),
                        number: gmud.number().as_str().to_owned(),
                        operation: GmudOperation::Created,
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
    use crate::change_management::gmud_fakes::{InMemoryGmudAudit, InMemoryGmuds};
    use crate::testing::{FixedClock, InlineTransaction, RecordedEvents, SequentialIds, member};

    #[tokio::test]
    async fn it_stores_the_gmud_numbered_audited_and_publishes_its_creation() {
        let gmuds = InMemoryGmuds::default();
        let audit = InMemoryGmudAudit::default();
        let events = RecordedEvents::default();
        let create = CreateGmud::new(
            gmuds.clone(),
            SequentialIds::default(),
            FixedClock::default(),
            audit.clone(),
            events.clone(),
            InlineTransaction::default(),
        );

        let output = create
            .execute(
                &member(),
                CreateGmudCommand {
                    title: "Example".to_owned(),
                    ticket: "Example".to_owned(),
                    change_date: jiff::civil::date(2026, 1, 31),
                    start_time: "17:00".to_owned(),
                    end_time: "20:00".to_owned(),
                    estimated_duration: Some("Example".to_owned()),
                    impacted_areas: "Example text".to_owned(),
                    requester: "Example".to_owned(),
                    business_approver: Some("Example".to_owned()),
                    impacted_services: "Example text".to_owned(),
                    tested_in_staging: true,
                    staging_evidence: Some("Example text".to_owned()),
                    tested_by: Some("Example text".to_owned()),
                    owner: "Example".to_owned(),
                    owner_email: Some("ti@example.com".to_owned()),
                    change_type: "normal".to_owned(),
                    reasons: "Example text".to_owned(),
                    justification: "Example text".to_owned(),
                    configuration_items: "Example text".to_owned(),
                    solution: "Example text".to_owned(),
                    risks: "Example text".to_owned(),
                    schedule: "Example text".to_owned(),
                    validation_plan: "Example text".to_owned(),
                    communication_plan: "Example text".to_owned(),
                    execution_evidence: Some("Example text".to_owned()),
                },
            )
            .await
            .unwrap();

        assert_eq!(output.version, 1);
        // FixedClock: 2027-01-15 em Brasília; SequentialIds: ...0001.
        assert_eq!(output.number, "GMUD-2027-000000000001");
        assert_eq!(output.ccm_decision, None);
        assert_eq!(audit.operations(output.id), ["created"]);
        assert!(gmuds.find(GmudId::new(output.id)).await.unwrap().is_some());
        assert_eq!(
            events.all(),
            [GmudEvent::Created {
                id: GmudId::new(output.id)
            }]
        );
    }

    #[tokio::test]
    async fn invalid_input_breaks_a_domain_rule() {
        let audit = InMemoryGmudAudit::default();
        let create = CreateGmud::new(
            InMemoryGmuds::default(),
            SequentialIds::default(),
            FixedClock::default(),
            audit.clone(),
            RecordedEvents::default(),
            InlineTransaction::default(),
        );

        let result = create
            .execute(
                &member(),
                CreateGmudCommand {
                    title: " ".to_owned(),
                    ticket: "Example".to_owned(),
                    change_date: jiff::civil::date(2026, 1, 31),
                    start_time: "17:00".to_owned(),
                    end_time: "20:00".to_owned(),
                    estimated_duration: Some("Example".to_owned()),
                    impacted_areas: "Example text".to_owned(),
                    requester: "Example".to_owned(),
                    business_approver: Some("Example".to_owned()),
                    impacted_services: "Example text".to_owned(),
                    tested_in_staging: true,
                    staging_evidence: Some("Example text".to_owned()),
                    tested_by: Some("Example text".to_owned()),
                    owner: "Example".to_owned(),
                    owner_email: Some("ti@example.com".to_owned()),
                    change_type: "normal".to_owned(),
                    reasons: "Example text".to_owned(),
                    justification: "Example text".to_owned(),
                    configuration_items: "Example text".to_owned(),
                    solution: "Example text".to_owned(),
                    risks: "Example text".to_owned(),
                    schedule: "Example text".to_owned(),
                    validation_plan: "Example text".to_owned(),
                    communication_plan: "Example text".to_owned(),
                    execution_evidence: Some("Example text".to_owned()),
                },
            )
            .await;

        assert_eq!(result.unwrap_err().code(), "change_management.invalid_gmud_title");
    }
}
