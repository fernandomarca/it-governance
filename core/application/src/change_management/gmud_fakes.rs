//! An in-memory store of gmuds for the use cases' tests. It refuses stale writes like the
//! real one must; `tests/gmuds.rs` checks the Laravel adapter end to end.

use std::sync::{Arc, Mutex};

use domain::change_management::{Gmud, GmudDetails, GmudId};
use uuid::Uuid;

use super::ports::{GmudAuditLog, GmudHistory, GmudQueries, GmudRepository};
use super::{GmudAuditRecord, GmudHistoryEntry, GmudOutput};
use crate::ports::Result;
use crate::{ApplicationError, Page};

/// `(id, details, version)` in insertion order.
#[derive(Clone, Default)]
pub struct InMemoryGmuds(Arc<Mutex<Vec<(Uuid, GmudDetails, u64)>>>);

impl GmudRepository for InMemoryGmuds {
    async fn find(&self, id: GmudId) -> Result<Option<Gmud>> {
        let rows = self.0.lock().unwrap();

        Ok(rows
            .iter()
            .find(|(stored, _, _)| *stored == id.value())
            .map(|(_, details, version)| Gmud::restore(id, details.clone(), *version)))
    }

    async fn add(&self, gmud: &Gmud) -> Result<u64> {
        self.0
            .lock()
            .unwrap()
            .push((gmud.id().value(), gmud.details().clone(), 1));
        Ok(1)
    }

    async fn save(&self, gmud: &Gmud) -> Result<u64> {
        let mut rows = self.0.lock().unwrap();
        let row = rows
            .iter_mut()
            .find(|(stored, _, _)| *stored == gmud.id().value())
            .ok_or(ApplicationError::NotFound)?;
        if row.2 != gmud.version() {
            return Err(ApplicationError::Conflict);
        }

        *row = (gmud.id().value(), gmud.details().clone(), row.2 + 1);
        Ok(row.2)
    }

    async fn remove(&self, gmud: &Gmud) -> Result<()> {
        let mut rows = self.0.lock().unwrap();
        let position = rows
            .iter()
            .position(|(stored, _, _)| *stored == gmud.id().value())
            .ok_or(ApplicationError::NotFound)?;
        if rows[position].2 != gmud.version() {
            return Err(ApplicationError::Conflict);
        }

        rows.remove(position);
        Ok(())
    }
}

impl GmudQueries for InMemoryGmuds {
    async fn list(&self, page: u64, per_page: u64) -> Result<Page<GmudOutput>> {
        let rows = self.0.lock().unwrap();
        let items = rows
            .iter()
            .rev()
            .skip(((page - 1) * per_page) as usize)
            .take(per_page as usize)
            .map(|(id, details, version)| {
                GmudOutput::new(&Gmud::restore(GmudId::new(*id), details.clone(), *version), *version)
            })
            .collect();

        Ok(Page {
            items,
            total: rows.len() as u64,
            per_page,
            current_page: page,
        })
    }
}

/// A auditoria em memória: grava e devolve os registros na ordem em que chegaram.
#[derive(Clone, Default)]
pub struct InMemoryGmudAudit(Arc<Mutex<Vec<GmudAuditRecord>>>);

impl InMemoryGmudAudit {
    /// As operações gravadas para uma GMUD, na ordem.
    pub fn operations(&self, gmud_id: Uuid) -> Vec<&'static str> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .filter(|record| record.gmud_id == gmud_id)
            .map(|record| record.operation.as_str())
            .collect()
    }
}

impl GmudAuditLog for InMemoryGmudAudit {
    async fn record(&self, record: GmudAuditRecord) -> Result<()> {
        self.0.lock().unwrap().push(record);
        Ok(())
    }
}

impl GmudHistory for InMemoryGmudAudit {
    async fn of(&self, gmud_id: Uuid) -> Result<Vec<GmudHistoryEntry>> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(_, record)| record.gmud_id == gmud_id)
            .map(|(index, record)| GmudHistoryEntry {
                id: index as i64 + 1,
                operation: record.operation.as_str().to_owned(),
                version: record.version,
                db_user: "teste".to_owned(),
                performed_at: jiff::Timestamp::UNIX_EPOCH,
            })
            .collect())
    }
}

/// Uma GMUD gravada na versão 1, sem decisão do CCM, com id `...0001`.
pub async fn stored_gmud() -> (InMemoryGmuds, Uuid) {
    use domain::change_management::{
        GmudChangeType, GmudEndTime, GmudNumber, GmudOwner, GmudRequester, GmudStartTime, GmudTicket, GmudTitle,
    };

    let gmuds = InMemoryGmuds::default();
    let id = Uuid::from_u128(1);
    let details = GmudDetails {
        number: GmudNumber::assign(GmudId::new(id), 2026),
        title: GmudTitle::parse("Implantação").unwrap(),
        ticket: GmudTicket::parse("GLPI 1").unwrap(),
        change_date: jiff::civil::date(2026, 11, 30),
        start_time: GmudStartTime::parse("17:00").unwrap(),
        end_time: GmudEndTime::parse("20:00").unwrap(),
        estimated_duration: None,
        impacted_areas: "Financeiro".to_owned(),
        requester: GmudRequester::parse("RH").unwrap(),
        business_approver: None,
        impacted_services: "ERP".to_owned(),
        tested_in_staging: true,
        staging_evidence: None,
        tested_by: None,
        owner: GmudOwner::parse("TI").unwrap(),
        owner_email: None,
        change_type: GmudChangeType::parse("normal").unwrap(),
        reasons: "[]".to_owned(),
        justification: "Sair da planilha".to_owned(),
        configuration_items: "ERP".to_owned(),
        solution: "Nova rotina".to_owned(),
        risks: "[]".to_owned(),
        schedule: "[]".to_owned(),
        validation_plan: "[]".to_owned(),
        communication_plan: "[]".to_owned(),
        execution_evidence: None,
        ccm_decision: None,
        ccm_decided_by: None,
        ccm_notes: None,
    };
    gmuds.add(&Gmud::create(GmudId::new(id), details)).await.unwrap();

    (gmuds, id)
}
