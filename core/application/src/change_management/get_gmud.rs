use domain::change_management::GmudId;
use uuid::Uuid;

use super::GmudOutput;
use super::ports::GmudRepository;
use crate::{Actor, ApplicationError};

pub struct GetGmudQuery {
    pub id: Uuid,
}

pub struct GetGmud<R> {
    gmuds: R,
}

impl<R: GmudRepository> GetGmud<R> {
    pub fn new(gmuds: R) -> Self {
        Self { gmuds }
    }

    /// Every signed-in actor may read a gmud; restrict it here when your rules say so.
    #[tracing::instrument(name = "change_management.get_gmud", skip_all, fields(actor = %actor.id, gmud = %query.id), err(Display))]
    pub async fn execute(&self, actor: &Actor, query: GetGmudQuery) -> Result<GmudOutput, ApplicationError> {
        let gmud = self
            .gmuds
            .find(GmudId::new(query.id))
            .await?
            .ok_or(ApplicationError::NotFound)?;

        Ok(GmudOutput::new(&gmud, gmud.version()))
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
    use crate::change_management::gmud_fakes::InMemoryGmuds;
    use crate::change_management::ports::GmudRepository;
    use crate::testing::member;

    #[tokio::test]
    async fn it_shows_a_stored_gmud_and_reports_a_missing_one() {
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
        let get = GetGmud::new(gmuds);

        let output = get.execute(&member(), GetGmudQuery { id }).await.unwrap();
        assert_eq!((output.id, output.version), (id, 1));

        let missing = get.execute(&member(), GetGmudQuery { id: Uuid::from_u128(2) }).await;
        assert!(matches!(missing, Err(ApplicationError::NotFound)));
    }
}
