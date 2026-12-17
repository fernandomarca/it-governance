use serde::Serialize;
use utoipa::ToSchema;
use uuid::Uuid;

/// O que aconteceu com a GMUD em um registro da auditoria.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GmudOperation {
    Created,
    Updated,
    /// Edição de uma GMUD rejeitada, que volta a aguardar o CCM.
    Resubmitted,
    Decided,
    Deleted,
}

impl GmudOperation {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Resubmitted => "resubmitted",
            Self::Decided => "decided",
            Self::Deleted => "deleted",
        }
    }
}

/// Um registro a gravar na auditoria, na mesma transação da alteração. O usuário do banco e o
/// momento são preenchidos pelo banco; o ator entra aqui quando houver autenticação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudAuditRecord {
    pub gmud_id: Uuid,
    pub number: String,
    pub operation: GmudOperation,
    /// A versão que a alteração deixou (na remoção, a versão removida).
    pub version: u64,
}

/// Um registro da auditoria, como as telas o mostram.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct GmudHistoryEntry {
    pub id: i64,
    /// `created`, `updated`, `resubmitted`, `decided` ou `deleted`.
    pub operation: String,
    pub version: u64,
    /// O usuário do banco que fez a alteração.
    pub db_user: String,
    #[schema(value_type = String, format = DateTime)]
    pub performed_at: jiff::Timestamp,
}
