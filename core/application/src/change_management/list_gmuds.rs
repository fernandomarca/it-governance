use super::GmudOutput;
use super::ports::GmudQueries;
use crate::{Actor, ApplicationError, Page};

pub struct ListGmudsQuery {
    pub page: u64,
    pub per_page: u64,
}

pub struct ListGmuds<Q> {
    gmuds: Q,
}

impl<Q: GmudQueries> ListGmuds<Q> {
    pub fn new(gmuds: Q) -> Self {
        Self { gmuds }
    }

    /// Every signed-in actor may list gmuds; restrict it here when your rules say so.
    #[tracing::instrument(name = "change_management.list_gmuds", skip_all, fields(actor = %actor.id), err(Display))]
    pub async fn execute(&self, actor: &Actor, query: ListGmudsQuery) -> Result<Page<GmudOutput>, ApplicationError> {
        let (page, per_page) = Page::<GmudOutput>::bounds(query.page, query.per_page);

        self.gmuds.list(page, per_page).await
    }
}

#[cfg(test)]
mod tests {
    use domain::change_management::{
        Gmud, GmudBusinessApprover, GmudCcmDecidedBy, GmudCcmDecision, GmudChangeType, GmudDetails, GmudEndTime,
        GmudEstimatedDuration, GmudId, GmudNumber, GmudOwner, GmudOwnerEmail, GmudRequester, GmudStartTime, GmudTicket,
        GmudTitle,
    };
    use uuid::Uuid;

    use super::*;
    use crate::change_management::gmud_fakes::InMemoryGmuds;
    use crate::change_management::ports::GmudRepository;
    use crate::testing::member;

    #[tokio::test]
    async fn it_pages_gmuds_newest_first() {
        let gmuds = InMemoryGmuds::default();
        for id in 1..=3 {
            let gmud = Gmud::create(
                GmudId::new(Uuid::from_u128(id)),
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
            );
            gmuds.add(&gmud).await.unwrap();
        }

        let page = ListGmuds::new(gmuds)
            .execute(&member(), ListGmudsQuery { page: 1, per_page: 2 })
            .await
            .unwrap();

        assert_eq!(page.total, 3);
        assert_eq!(
            page.items.iter().map(|item| item.id).collect::<Vec<_>>(),
            [Uuid::from_u128(3), Uuid::from_u128(2)]
        );
    }
}
