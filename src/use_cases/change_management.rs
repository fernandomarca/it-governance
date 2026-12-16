//! Composição dos casos de uso da gestão de mudanças.

use application::change_management as uc;
use infrastructure::change_management::{
    LaravelGmudAuditLog, LaravelGmudQueries, LaravelGmudRepository, OutboxGmudEvents,
};
use infrastructure::shared::{LaravelClock, LaravelIdGenerator, LaravelUnitOfWork};

pub fn create_gmud() -> uc::CreateGmud<
    LaravelGmudRepository,
    LaravelIdGenerator,
    LaravelClock,
    LaravelGmudAuditLog,
    OutboxGmudEvents,
    super::Transaction,
> {
    uc::CreateGmud::new(
        LaravelGmudRepository,
        LaravelIdGenerator,
        LaravelClock,
        LaravelGmudAuditLog,
        OutboxGmudEvents,
        LaravelUnitOfWork,
    )
}

pub fn get_gmud() -> uc::GetGmud<LaravelGmudRepository> {
    uc::GetGmud::new(LaravelGmudRepository)
}

pub fn list_gmuds() -> uc::ListGmuds<LaravelGmudQueries> {
    uc::ListGmuds::new(LaravelGmudQueries)
}

pub fn update_gmud() -> uc::UpdateGmud<LaravelGmudRepository, LaravelGmudAuditLog, OutboxGmudEvents, super::Transaction>
{
    uc::UpdateGmud::new(
        LaravelGmudRepository,
        LaravelGmudAuditLog,
        OutboxGmudEvents,
        LaravelUnitOfWork,
    )
}

pub fn decide_gmud() -> uc::DecideGmud<LaravelGmudRepository, LaravelGmudAuditLog, OutboxGmudEvents, super::Transaction>
{
    uc::DecideGmud::new(
        LaravelGmudRepository,
        LaravelGmudAuditLog,
        OutboxGmudEvents,
        LaravelUnitOfWork,
    )
}

pub fn delete_gmud() -> uc::DeleteGmud<LaravelGmudRepository, LaravelGmudAuditLog, OutboxGmudEvents, super::Transaction>
{
    uc::DeleteGmud::new(
        LaravelGmudRepository,
        LaravelGmudAuditLog,
        OutboxGmudEvents,
        LaravelUnitOfWork,
    )
}

pub fn list_gmud_history() -> uc::ListGmudHistory<LaravelGmudAuditLog> {
    uc::ListGmudHistory::new(LaravelGmudAuditLog)
}
