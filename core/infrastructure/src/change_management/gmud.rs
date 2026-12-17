use application::change_management::GmudOutput;
use application::change_management::ports::{GmudQueries, GmudRepository};
use application::ports::Result;
use application::{ApplicationError, Page};
use domain::change_management::{
    Gmud, GmudBusinessApprover, GmudCcmDecidedBy, GmudCcmDecision, GmudChangeType, GmudDetails, GmudEndTime,
    GmudEstimatedDuration, GmudId, GmudNumber, GmudOwner, GmudOwnerEmail, GmudRequester, GmudStartTime, GmudTicket,
    GmudTitle,
};
use laravel::model::{create, model, update};
use laravel::time::Timestamp;
use uuid::Uuid;

use crate::shared::infrastructure;

#[model(table = "gmuds")]
pub struct GmudModel {
    pub id: Uuid,
    pub number: String,
    pub title: String,
    pub ticket: String,
    pub change_date: laravel::time::civil::Date,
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

    pub version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// Remoção lógica: preenchida quando a GMUD é removida; a linha continua no banco.
    pub deleted_at: Option<Timestamp>,
}

impl GmudModel {
    /// A GMUD não removida com este id.
    async fn active(id: uuid::Uuid) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::id.eq(id) & Self::deleted_at.is_null())
            .first()
            .await
    }
}

/// GMUDs removidas logicamente (`deleted_at` preenchido) não são encontradas, alteradas nem
/// listadas.
pub struct LaravelGmudRepository;

impl GmudRepository for LaravelGmudRepository {
    async fn find(&self, id: GmudId) -> Result<Option<Gmud>> {
        let Some(model) = GmudModel::active(id.value()).await.map_err(infrastructure)? else {
            return Ok(None);
        };

        Ok(Some(Gmud::restore(id, details(&model)?, model.version as u64)))
    }

    async fn add(&self, gmud: &Gmud) -> Result<u64> {
        create!(GmudModel {
            id: gmud.id().value(),
            number: gmud.number().as_str(),
            title: gmud.title().as_str(),
            ticket: gmud.ticket().as_str(),
            change_date: gmud.change_date(),
            start_time: gmud.start_time().as_str(),
            end_time: gmud.end_time().as_str(),
            estimated_duration: gmud.estimated_duration().map(|value| value.as_str().to_owned()),
            impacted_areas: gmud.impacted_areas(),
            requester: gmud.requester().as_str(),
            business_approver: gmud.business_approver().map(|value| value.as_str().to_owned()),
            impacted_services: gmud.impacted_services(),
            tested_in_staging: gmud.tested_in_staging(),
            staging_evidence: gmud.staging_evidence().map(str::to_owned),
            tested_by: gmud.tested_by().map(str::to_owned),
            owner: gmud.owner().as_str(),
            owner_email: gmud.owner_email().map(|value| value.as_str().to_owned()),
            change_type: gmud.change_type().as_str(),
            reasons: gmud.reasons(),
            justification: gmud.justification(),
            configuration_items: gmud.configuration_items(),
            solution: gmud.solution(),
            risks: gmud.risks(),
            schedule: gmud.schedule(),
            validation_plan: gmud.validation_plan(),
            communication_plan: gmud.communication_plan(),
            execution_evidence: gmud.execution_evidence().map(str::to_owned),
            ccm_decision: gmud.ccm_decision().map(|value| value.as_str().to_owned()),
            ccm_decided_by: gmud.ccm_decided_by().map(|value| value.as_str().to_owned()),
            ccm_notes: gmud.ccm_notes().map(str::to_owned),
            version: 1_i64,
        })
        .await
        .map_err(infrastructure)?;

        Ok(1)
    }

    async fn save(&self, gmud: &Gmud) -> Result<u64> {
        let stored = gmud.version() as i64;
        let updated = update!(
            GmudModel::query()
                .filter(
                    GmudModel::id.eq(gmud.id().value())
                        & GmudModel::version.eq(stored)
                        & GmudModel::deleted_at.is_null()
                ) {
                number: gmud.number().as_str(), title: gmud.title().as_str(), ticket: gmud.ticket().as_str(), change_date: gmud.change_date(), start_time: gmud.start_time().as_str(), end_time: gmud.end_time().as_str(), estimated_duration: gmud.estimated_duration().map(|value| value.as_str().to_owned()), impacted_areas: gmud.impacted_areas(), requester: gmud.requester().as_str(), business_approver: gmud.business_approver().map(|value| value.as_str().to_owned()), impacted_services: gmud.impacted_services(), tested_in_staging: gmud.tested_in_staging(), staging_evidence: gmud.staging_evidence().map(str::to_owned), tested_by: gmud.tested_by().map(str::to_owned), owner: gmud.owner().as_str(), owner_email: gmud.owner_email().map(|value| value.as_str().to_owned()), change_type: gmud.change_type().as_str(), reasons: gmud.reasons(), justification: gmud.justification(), configuration_items: gmud.configuration_items(), solution: gmud.solution(), risks: gmud.risks(), schedule: gmud.schedule(), validation_plan: gmud.validation_plan(), communication_plan: gmud.communication_plan(), execution_evidence: gmud.execution_evidence().map(str::to_owned), ccm_decision: gmud.ccm_decision().map(|value| value.as_str().to_owned()), ccm_decided_by: gmud.ccm_decided_by().map(|value| value.as_str().to_owned()), ccm_notes: gmud.ccm_notes().map(str::to_owned),
                version: stored + 1,
            }
        )
        .await
        .map_err(infrastructure)?;

        if updated == 0 {
            return Err(stale_or_missing(gmud.id()).await);
        }

        Ok(gmud.version() + 1)
    }

    /// Remoção lógica: marca `deleted_at` em vez de apagar a linha.
    async fn remove(&self, gmud: &Gmud) -> Result<()> {
        let deleted = update!(
            GmudModel::query()
                .filter(
                    GmudModel::id.eq(gmud.id().value())
                        & GmudModel::version.eq(gmud.version() as i64)
                        & GmudModel::deleted_at.is_null()
                ) {
                deleted_at: laravel::now(),
            }
        )
        .await
        .map_err(infrastructure)?;

        if deleted == 0 {
            return Err(stale_or_missing(gmud.id()).await);
        }

        Ok(())
    }
}

/// The stored row as domain values; a row that breaks a rule written since is reported, not hidden.
fn details(model: &GmudModel) -> Result<GmudDetails> {
    Ok(GmudDetails {
        number: GmudNumber::parse(&model.number)?,
        title: GmudTitle::parse(&model.title)?,
        ticket: GmudTicket::parse(&model.ticket)?,
        change_date: model.change_date,
        start_time: GmudStartTime::parse(&model.start_time)?,
        end_time: GmudEndTime::parse(&model.end_time)?,
        estimated_duration: model
            .estimated_duration
            .as_deref()
            .map(GmudEstimatedDuration::parse)
            .transpose()?,
        impacted_areas: model.impacted_areas.clone(),
        requester: GmudRequester::parse(&model.requester)?,
        business_approver: model
            .business_approver
            .as_deref()
            .map(GmudBusinessApprover::parse)
            .transpose()?,
        impacted_services: model.impacted_services.clone(),
        tested_in_staging: model.tested_in_staging,
        staging_evidence: model.staging_evidence.clone(),
        tested_by: model.tested_by.clone(),
        owner: GmudOwner::parse(&model.owner)?,
        owner_email: model.owner_email.as_deref().map(GmudOwnerEmail::parse).transpose()?,
        change_type: GmudChangeType::parse(&model.change_type)?,
        reasons: model.reasons.clone(),
        justification: model.justification.clone(),
        configuration_items: model.configuration_items.clone(),
        solution: model.solution.clone(),
        risks: model.risks.clone(),
        schedule: model.schedule.clone(),
        validation_plan: model.validation_plan.clone(),
        communication_plan: model.communication_plan.clone(),
        execution_evidence: model.execution_evidence.clone(),
        ccm_decision: model.ccm_decision.as_deref().map(GmudCcmDecision::parse).transpose()?,
        ccm_decided_by: model
            .ccm_decided_by
            .as_deref()
            .map(GmudCcmDecidedBy::parse)
            .transpose()?,
        ccm_notes: model.ccm_notes.clone(),
    })
}

/// Why a write guarded by the version touched nothing: someone saved it meanwhile, or it is gone.
async fn stale_or_missing(id: GmudId) -> ApplicationError {
    match GmudModel::active(id.value()).await {
        Ok(Some(_)) => ApplicationError::Conflict,
        Ok(None) => ApplicationError::NotFound,
        Err(error) => infrastructure(error),
    }
}

pub struct LaravelGmudQueries;

impl GmudQueries for LaravelGmudQueries {
    async fn list(&self, page: u64, per_page: u64) -> Result<Page<GmudOutput>> {
        let paginator = GmudModel::query()
            .filter(GmudModel::deleted_at.is_null())
            .order_by(GmudModel::created_at.desc())
            .order_by(GmudModel::id.desc())
            .paginate(per_page)
            .page(Some(page))
            .await
            .map_err(infrastructure)?;

        let items = paginator
            .items()
            .iter()
            .map(|model| GmudOutput {
                id: model.id,
                number: model.number.clone(),
                title: model.title.clone(),
                ticket: model.ticket.clone(),
                change_date: model.change_date,
                start_time: model.start_time.clone(),
                end_time: model.end_time.clone(),
                estimated_duration: model.estimated_duration.clone(),
                impacted_areas: model.impacted_areas.clone(),
                requester: model.requester.clone(),
                business_approver: model.business_approver.clone(),
                impacted_services: model.impacted_services.clone(),
                tested_in_staging: model.tested_in_staging,
                staging_evidence: model.staging_evidence.clone(),
                tested_by: model.tested_by.clone(),
                owner: model.owner.clone(),
                owner_email: model.owner_email.clone(),
                change_type: model.change_type.clone(),
                reasons: model.reasons.clone(),
                justification: model.justification.clone(),
                configuration_items: model.configuration_items.clone(),
                solution: model.solution.clone(),
                risks: model.risks.clone(),
                schedule: model.schedule.clone(),
                validation_plan: model.validation_plan.clone(),
                communication_plan: model.communication_plan.clone(),
                execution_evidence: model.execution_evidence.clone(),
                ccm_decision: model.ccm_decision.clone(),
                ccm_decided_by: model.ccm_decided_by.clone(),
                ccm_notes: model.ccm_notes.clone(),
                version: model.version as u64,
            })
            .collect();

        Ok(Page {
            items,
            total: paginator.total(),
            per_page,
            current_page: page,
        })
    }
}

/// Stores gmud events in the outbox, inside the use case's transaction, as the versioned
/// types of `super::integration`.
pub struct OutboxGmudEvents;

impl application::ports::EventPublisher<domain::change_management::GmudEvent> for OutboxGmudEvents {
    async fn publish(&self, events: Vec<domain::change_management::GmudEvent>) -> Result<()> {
        use super::integration::{GmudCreatedV1, GmudDecidedV1, GmudRemovedV1, GmudUpdatedV1};
        use domain::change_management::GmudEvent;

        for event in events {
            match event {
                GmudEvent::Created { id } => crate::outbox::record(&GmudCreatedV1 { id: id.value() }).await,
                GmudEvent::Updated { id } => crate::outbox::record(&GmudUpdatedV1 { id: id.value() }).await,
                GmudEvent::Decided { id } => crate::outbox::record(&GmudDecidedV1 { id: id.value() }).await,
                GmudEvent::Removed { id } => crate::outbox::record(&GmudRemovedV1 { id: id.value() }).await,
            }
            .map_err(infrastructure)?;
        }

        Ok(())
    }
}
