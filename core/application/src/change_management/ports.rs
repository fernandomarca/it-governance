//! Ports of the change_management context.

pub trait GmudRepository: Send + Sync {
    fn find(
        &self,
        id: domain::change_management::GmudId,
    ) -> impl std::future::Future<Output = crate::ports::Result<Option<domain::change_management::Gmud>>> + Send;

    /// Stores a new gmud and returns its stored version (1).
    fn add(
        &self,
        gmud: &domain::change_management::Gmud,
    ) -> impl std::future::Future<Output = crate::ports::Result<u64>> + Send;

    /// Stores changes only if nobody saved the gmud since it was loaded, and returns the new
    /// version: `ApplicationError::Conflict` otherwise, `NotFound` when it is gone.
    fn save(
        &self,
        gmud: &domain::change_management::Gmud,
    ) -> impl std::future::Future<Output = crate::ports::Result<u64>> + Send;

    /// Deletes the gmud only if nobody saved it since it was loaded, like `save`.
    fn remove(
        &self,
        gmud: &domain::change_management::Gmud,
    ) -> impl std::future::Future<Output = crate::ports::Result<()>> + Send;
}

/// Read side for gmuds: pages of outputs, newest first.
pub trait GmudQueries: Send + Sync {
    fn list(
        &self,
        page: u64,
        per_page: u64,
    ) -> impl std::future::Future<Output = crate::ports::Result<crate::Page<crate::change_management::GmudOutput>>> + Send;
}

/// Grava a auditoria das GMUDs; chamada dentro da unidade de trabalho da alteração.
pub trait GmudAuditLog: Send + Sync {
    fn record(
        &self,
        record: crate::change_management::GmudAuditRecord,
    ) -> impl std::future::Future<Output = crate::ports::Result<()>> + Send;
}

/// Leitura da auditoria de uma GMUD, do registro mais antigo ao mais novo; também de uma GMUD já
/// removida.
pub trait GmudHistory: Send + Sync {
    fn of(
        &self,
        gmud_id: uuid::Uuid,
    ) -> impl std::future::Future<Output = crate::ports::Result<Vec<crate::change_management::GmudHistoryEntry>>> + Send;
}
