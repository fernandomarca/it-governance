//! Adaptadores da gestão de mudanças.
mod audit;
mod delivery;
mod gmud;
pub mod integration;

pub use audit::{GmudAuditLogModel, LaravelGmudAuditLog};
pub(crate) use delivery::deliver;
pub use gmud::{GmudModel, LaravelGmudQueries, LaravelGmudRepository, OutboxGmudEvents};
