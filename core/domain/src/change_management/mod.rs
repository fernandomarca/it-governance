//! Gestão de mudanças: requisições de mudança (GMUD/RDM) submetidas ao CCM, da criação à decisão.
mod gmud;

pub use gmud::{
    Gmud, GmudBusinessApprover, GmudCcmDecidedBy, GmudCcmDecision, GmudChangeType, GmudDetails, GmudEndTime, GmudError,
    GmudEstimatedDuration, GmudEvent, GmudId, GmudNumber, GmudOwner, GmudOwnerEmail, GmudRequester, GmudRevision,
    GmudStartTime, GmudTicket, GmudTitle,
};
