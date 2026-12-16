//! Casos de uso da gestão de mudanças (GMUD/RDM).

mod audit;
mod create_gmud;
mod decide_gmud;
mod delete_gmud;
mod get_gmud;
#[cfg(test)]
mod gmud_fakes;
mod list_gmud_history;
mod list_gmuds;
pub mod ports;
mod update_gmud;

pub use audit::{GmudAuditRecord, GmudHistoryEntry, GmudOperation};
pub use create_gmud::{CreateGmud, CreateGmudCommand, GmudOutput};
pub use decide_gmud::{DecideGmud, DecideGmudCommand};
pub use delete_gmud::{DeleteGmud, DeleteGmudCommand, DeleteGmudOutput};
pub use get_gmud::{GetGmud, GetGmudQuery};
pub use list_gmud_history::{ListGmudHistory, ListGmudHistoryOutput, ListGmudHistoryQuery};
pub use list_gmuds::{ListGmuds, ListGmudsQuery};
pub use update_gmud::{UpdateGmud, UpdateGmudCommand};
