//! ChangeManagement's published language: the events other contexts and systems may consume.

/// `change_management.gmud_created`, version 1.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct GmudCreatedV1 {
    pub id: uuid::Uuid,
}

impl crate::outbox::IntegrationEvent for GmudCreatedV1 {
    const TYPE: &'static str = "change_management.gmud_created";
    const VERSION: i32 = 1;

    fn aggregate_id(&self) -> uuid::Uuid {
        self.id
    }
}

/// `change_management.gmud_updated`, version 1.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct GmudUpdatedV1 {
    pub id: uuid::Uuid,
}

impl crate::outbox::IntegrationEvent for GmudUpdatedV1 {
    const TYPE: &'static str = "change_management.gmud_updated";
    const VERSION: i32 = 1;

    fn aggregate_id(&self) -> uuid::Uuid {
        self.id
    }
}

/// `change_management.gmud_removed`, version 1.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct GmudRemovedV1 {
    pub id: uuid::Uuid,
}

impl crate::outbox::IntegrationEvent for GmudRemovedV1 {
    const TYPE: &'static str = "change_management.gmud_removed";
    const VERSION: i32 = 1;

    fn aggregate_id(&self) -> uuid::Uuid {
        self.id
    }
}

/// `change_management.gmud_decided`, versão 1: o CCM aprovou ou rejeitou a GMUD.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct GmudDecidedV1 {
    pub id: uuid::Uuid,
}

impl crate::outbox::IntegrationEvent for GmudDecidedV1 {
    const TYPE: &'static str = "change_management.gmud_decided";
    const VERSION: i32 = 1;

    fn aggregate_id(&self) -> uuid::Uuid {
        self.id
    }
}
