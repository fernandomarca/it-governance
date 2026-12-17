use std::fmt;

use uuid::Uuid;

use crate::shared::{DomainRule, RuleKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GmudId(Uuid);

impl GmudId {
    pub fn new(value: Uuid) -> Self {
        Self(value)
    }

    pub fn value(self) -> Uuid {
        self.0
    }
}

impl fmt::Display for GmudId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

/// Número da GMUD: `GMUD-<ano>-<12 últimos dígitos hexadecimais do id UUIDv7>`, como
/// `GMUD-2026-b2456c376b39`. Atribuído na criação e nunca alterado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudNumber(String);

impl GmudNumber {
    pub const MAX_LENGTH: usize = 255;

    /// O número de uma GMUD nova, a partir do seu id e do ano em que foi criada.
    pub fn assign(id: GmudId, year: i16) -> Self {
        let hex = id.value().simple().to_string();

        Self(format!("GMUD-{year:04}-{}", &hex[hex.len() - 12..]))
    }

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH || !is_gmud_number(value) {
            return Err(GmudError::InvalidNumber);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudTitle(String);

impl GmudTitle {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH {
            return Err(GmudError::InvalidTitle);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudTicket(String);

impl GmudTicket {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH {
            return Err(GmudError::InvalidTicket);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudStartTime(String);

impl GmudStartTime {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH || !is_clock_time(value) {
            return Err(GmudError::InvalidStartTime);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudEndTime(String);

impl GmudEndTime {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH || !is_clock_time(value) {
            return Err(GmudError::InvalidEndTime);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudEstimatedDuration(String);

impl GmudEstimatedDuration {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH {
            return Err(GmudError::InvalidEstimatedDuration);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudRequester(String);

impl GmudRequester {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH {
            return Err(GmudError::InvalidRequester);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudBusinessApprover(String);

impl GmudBusinessApprover {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH {
            return Err(GmudError::InvalidBusinessApprover);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudOwner(String);

impl GmudOwner {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH {
            return Err(GmudError::InvalidOwner);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudOwnerEmail(String);

impl GmudOwnerEmail {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH || !is_email(value) {
            return Err(GmudError::InvalidOwnerEmail);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudChangeType(String);

impl GmudChangeType {
    pub const MAX_LENGTH: usize = 255;
    pub const ALLOWED: [&str; 3] = ["normal", "emergency", "standard"];

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH || !Self::ALLOWED.contains(&value) {
            return Err(GmudError::InvalidChangeType);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudCcmDecision(String);

impl GmudCcmDecision {
    pub const MAX_LENGTH: usize = 255;
    pub const ALLOWED: [&str; 2] = ["approved", "rejected"];

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH || !Self::ALLOWED.contains(&value) {
            return Err(GmudError::InvalidCcmDecision);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value object: 1 to 255 characters, without surrounding spaces. Extend it with your own rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudCcmDecidedBy(String);

impl GmudCcmDecidedBy {
    pub const MAX_LENGTH: usize = 255;

    pub fn parse(value: &str) -> Result<Self, GmudError> {
        let value = value.trim();

        if value.is_empty() || value.chars().count() > Self::MAX_LENGTH {
            return Err(GmudError::InvalidCcmDecidedBy);
        }

        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// What a gmud holds, already valid: created and updated as a whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmudDetails {
    pub number: GmudNumber,
    pub title: GmudTitle,
    pub ticket: GmudTicket,
    pub change_date: jiff::civil::Date,
    pub start_time: GmudStartTime,
    pub end_time: GmudEndTime,
    pub estimated_duration: Option<GmudEstimatedDuration>,
    pub impacted_areas: String,
    pub requester: GmudRequester,
    pub business_approver: Option<GmudBusinessApprover>,
    pub impacted_services: String,
    pub tested_in_staging: bool,
    pub staging_evidence: Option<String>,
    pub tested_by: Option<String>,
    pub owner: GmudOwner,
    pub owner_email: Option<GmudOwnerEmail>,
    pub change_type: GmudChangeType,
    pub reasons: String,
    pub justification: String,
    pub configuration_items: String,
    pub solution: String,
    pub risks: String,
    pub schedule: String,
    pub validation_plan: String,
    pub communication_plan: String,
    pub execution_evidence: Option<String>,
    pub ccm_decision: Option<GmudCcmDecision>,
    pub ccm_decided_by: Option<GmudCcmDecidedBy>,
    pub ccm_notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GmudEvent {
    Created {
        id: GmudId,
    },
    Updated {
        id: GmudId,
    },
    /// O CCM aprovou ou rejeitou a GMUD.
    Decided {
        id: GmudId,
    },
    Removed {
        id: GmudId,
    },
}

/// `GMUD-` + ano com 4 dígitos + `-` + 12 dígitos hexadecimais minúsculos.
fn is_gmud_number(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("GMUD-") else {
        return false;
    };
    let Some((year, suffix)) = rest.split_once('-') else {
        return false;
    };

    year.len() == 4
        && year.bytes().all(|byte| byte.is_ascii_digit())
        && suffix.len() == 12
        && suffix.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// `HH:MM` em relógio de 24 horas, como na janela da mudança.
fn is_clock_time(value: &str) -> bool {
    let Some((hours, minutes)) = value.split_once(':') else {
        return false;
    };
    let two_digits = |part: &str| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit());

    two_digits(hours) && two_digits(minutes) && hours < "24" && minutes < "60"
}

/// Um endereço com parte local e domínio com ponto; a entrega não é verificada.
fn is_email(value: &str) -> bool {
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };

    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.contains('@')
        && !value.contains(char::is_whitespace)
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GmudError {
    #[error("O número da GMUD deve seguir o formato GMUD-AAAA-xxxxxxxxxxxx.")]
    InvalidNumber,
    #[error("O título deve ter entre 1 e 255 caracteres.")]
    InvalidTitle,
    #[error("O nº do chamado deve ter entre 1 e 255 caracteres.")]
    InvalidTicket,
    #[error("A hora de início deve estar no formato HH:MM.")]
    InvalidStartTime,
    #[error("A hora de fim deve estar no formato HH:MM.")]
    InvalidEndTime,
    #[error("A duração estimada deve ter até 255 caracteres.")]
    InvalidEstimatedDuration,
    #[error("O solicitante deve ter entre 1 e 255 caracteres.")]
    InvalidRequester,
    #[error("O aprovador da área de negócio deve ter até 255 caracteres.")]
    InvalidBusinessApprover,
    #[error("O responsável deve ter entre 1 e 255 caracteres.")]
    InvalidOwner,
    #[error("Informe um e-mail válido para o responsável.")]
    InvalidOwnerEmail,
    #[error("O tipo de mudança deve ser normal, emergencial ou padrão.")]
    InvalidChangeType,
    #[error("A decisão do CCM deve ser aprovada ou rejeitada.")]
    InvalidCcmDecision,
    #[error("Informe quem registrou a decisão do CCM (até 255 caracteres).")]
    InvalidCcmDecidedBy,
    #[error("A decisão do CCM já foi registrada e é definitiva.")]
    AlreadyDecided,
    #[error("A GMUD foi aprovada pelo CCM e não pode mais ser editada.")]
    ApprovedIsLocked,
}

impl DomainRule for GmudError {
    fn code(&self) -> &'static str {
        match self {
            Self::InvalidNumber => "change_management.invalid_gmud_number",
            Self::InvalidTitle => "change_management.invalid_gmud_title",
            Self::InvalidTicket => "change_management.invalid_gmud_ticket",
            Self::InvalidStartTime => "change_management.invalid_gmud_start_time",
            Self::InvalidEndTime => "change_management.invalid_gmud_end_time",
            Self::InvalidEstimatedDuration => "change_management.invalid_gmud_estimated_duration",
            Self::InvalidRequester => "change_management.invalid_gmud_requester",
            Self::InvalidBusinessApprover => "change_management.invalid_gmud_business_approver",
            Self::InvalidOwner => "change_management.invalid_gmud_owner",
            Self::InvalidOwnerEmail => "change_management.invalid_gmud_owner_email",
            Self::InvalidChangeType => "change_management.invalid_gmud_change_type",
            Self::InvalidCcmDecision => "change_management.invalid_gmud_ccm_decision",
            Self::InvalidCcmDecidedBy => "change_management.invalid_gmud_ccm_decided_by",
            Self::AlreadyDecided => "change_management.gmud_already_decided",
            Self::ApprovedIsLocked => "change_management.gmud_approved_locked",
        }
    }

    fn kind(&self) -> RuleKind {
        match self {
            Self::InvalidNumber => RuleKind::InvalidInput { field: "number" },
            Self::InvalidTitle => RuleKind::InvalidInput { field: "title" },
            Self::InvalidTicket => RuleKind::InvalidInput { field: "ticket" },
            Self::InvalidStartTime => RuleKind::InvalidInput { field: "start_time" },
            Self::InvalidEndTime => RuleKind::InvalidInput { field: "end_time" },
            Self::InvalidEstimatedDuration => RuleKind::InvalidInput {
                field: "estimated_duration",
            },
            Self::InvalidRequester => RuleKind::InvalidInput { field: "requester" },
            Self::InvalidBusinessApprover => RuleKind::InvalidInput {
                field: "business_approver",
            },
            Self::InvalidOwner => RuleKind::InvalidInput { field: "owner" },
            Self::InvalidOwnerEmail => RuleKind::InvalidInput { field: "owner_email" },
            Self::InvalidChangeType => RuleKind::InvalidInput { field: "change_type" },
            Self::InvalidCcmDecision => RuleKind::InvalidInput { field: "ccm_decision" },
            Self::InvalidCcmDecidedBy => RuleKind::InvalidInput {
                field: "ccm_decided_by",
            },
            Self::AlreadyDecided | Self::ApprovedIsLocked => RuleKind::Conflict,
        }
    }
}

/// O que uma edição fez com a GMUD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GmudRevision {
    /// Edição de uma GMUD que aguarda o CCM.
    Edited,
    /// Edição de uma GMUD rejeitada: volta a aguardar uma nova avaliação do CCM.
    Resubmitted,
}

/// The gmud aggregate root. `version` counts stored changes for optimistic concurrency.
#[derive(Debug)]
pub struct Gmud {
    id: GmudId,
    details: GmudDetails,
    version: u64,
    events: Vec<GmudEvent>,
}

impl Gmud {
    pub fn create(id: GmudId, details: GmudDetails) -> Self {
        Self {
            id,
            details,
            version: 0,
            events: vec![GmudEvent::Created { id }],
        }
    }

    pub fn restore(id: GmudId, details: GmudDetails, version: u64) -> Self {
        Self {
            id,
            details,
            version,
            events: Vec::new(),
        }
    }

    /// Altera o conteúdo da GMUD; o número nunca muda.
    ///
    /// - aguardando: edição comum, sem decisão;
    /// - aprovada: travada, a edição é recusada;
    /// - rejeitada: a edição a reenvia ao CCM: a decisão anterior é limpa e ela volta a aguardar
    ///   uma nova avaliação.
    pub fn update(&mut self, mut details: GmudDetails) -> Result<GmudRevision, GmudError> {
        let revision = match self.details.ccm_decision.as_ref().map(GmudCcmDecision::as_str) {
            Some("approved") => return Err(GmudError::ApprovedIsLocked),
            Some(_) => GmudRevision::Resubmitted,
            None => GmudRevision::Edited,
        };

        details.number = self.details.number.clone();
        details.ccm_decision = None;
        details.ccm_decided_by = None;
        details.ccm_notes = None;
        self.details = details;
        self.events.push(GmudEvent::Updated { id: self.id });

        Ok(revision)
    }

    /// Registra a decisão do CCM, tomada em outro momento que a criação e por outras pessoas.
    /// A decisão é definitiva: de "aguardando" a GMUD vai uma única vez para aprovada ou
    /// rejeitada, e não muda mais.
    pub fn decide(
        &mut self,
        decision: GmudCcmDecision,
        decided_by: GmudCcmDecidedBy,
        notes: Option<String>,
    ) -> Result<(), GmudError> {
        if self.details.ccm_decision.is_some() {
            return Err(GmudError::AlreadyDecided);
        }

        self.details.ccm_decision = Some(decision);
        self.details.ccm_decided_by = Some(decided_by);
        self.details.ccm_notes = notes;
        self.events.push(GmudEvent::Decided { id: self.id });

        Ok(())
    }

    /// Registra a remoção. A remoção é lógica: o repositório marca a GMUD como removida e ela
    /// deixa de aparecer, mas a linha continua no banco.
    pub fn remove(&mut self) {
        self.events.push(GmudEvent::Removed { id: self.id });
    }

    pub fn pull_events(&mut self) -> Vec<GmudEvent> {
        std::mem::take(&mut self.events)
    }

    pub fn id(&self) -> GmudId {
        self.id
    }

    pub fn details(&self) -> &GmudDetails {
        &self.details
    }

    pub fn number(&self) -> &GmudNumber {
        &self.details.number
    }

    pub fn title(&self) -> &GmudTitle {
        &self.details.title
    }

    pub fn ticket(&self) -> &GmudTicket {
        &self.details.ticket
    }

    pub fn change_date(&self) -> jiff::civil::Date {
        self.details.change_date
    }

    pub fn start_time(&self) -> &GmudStartTime {
        &self.details.start_time
    }

    pub fn end_time(&self) -> &GmudEndTime {
        &self.details.end_time
    }

    pub fn estimated_duration(&self) -> Option<&GmudEstimatedDuration> {
        self.details.estimated_duration.as_ref()
    }

    pub fn impacted_areas(&self) -> &str {
        &self.details.impacted_areas
    }

    pub fn requester(&self) -> &GmudRequester {
        &self.details.requester
    }

    pub fn business_approver(&self) -> Option<&GmudBusinessApprover> {
        self.details.business_approver.as_ref()
    }

    pub fn impacted_services(&self) -> &str {
        &self.details.impacted_services
    }

    pub fn tested_in_staging(&self) -> bool {
        self.details.tested_in_staging
    }

    pub fn staging_evidence(&self) -> Option<&str> {
        self.details.staging_evidence.as_deref()
    }

    pub fn tested_by(&self) -> Option<&str> {
        self.details.tested_by.as_deref()
    }

    pub fn owner(&self) -> &GmudOwner {
        &self.details.owner
    }

    pub fn owner_email(&self) -> Option<&GmudOwnerEmail> {
        self.details.owner_email.as_ref()
    }

    pub fn change_type(&self) -> &GmudChangeType {
        &self.details.change_type
    }

    pub fn reasons(&self) -> &str {
        &self.details.reasons
    }

    pub fn justification(&self) -> &str {
        &self.details.justification
    }

    pub fn configuration_items(&self) -> &str {
        &self.details.configuration_items
    }

    pub fn solution(&self) -> &str {
        &self.details.solution
    }

    pub fn risks(&self) -> &str {
        &self.details.risks
    }

    pub fn schedule(&self) -> &str {
        &self.details.schedule
    }

    pub fn validation_plan(&self) -> &str {
        &self.details.validation_plan
    }

    pub fn communication_plan(&self) -> &str {
        &self.details.communication_plan
    }

    pub fn execution_evidence(&self) -> Option<&str> {
        self.details.execution_evidence.as_deref()
    }

    pub fn ccm_decision(&self) -> Option<&GmudCcmDecision> {
        self.details.ccm_decision.as_ref()
    }

    pub fn ccm_decided_by(&self) -> Option<&GmudCcmDecidedBy> {
        self.details.ccm_decided_by.as_ref()
    }

    pub fn ccm_notes(&self) -> Option<&str> {
        self.details.ccm_notes.as_deref()
    }

    pub fn version(&self) -> u64 {
        self.version
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> GmudDetails {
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
        }
    }

    #[test]
    fn creating_announces_the_new_gmud() {
        let id = GmudId::new(Uuid::from_u128(1));
        let mut gmud = Gmud::create(
            id,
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

        assert_eq!(gmud.pull_events(), [GmudEvent::Created { id }]);
    }

    #[test]
    fn editing_a_pending_gmud_keeps_its_number_and_is_announced() {
        let id = GmudId::new(Uuid::from_u128(1));
        let mut gmud = Gmud::restore(
            id,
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
                ccm_decision: None,
                ccm_decided_by: None,
                ccm_notes: None,
            },
            1,
        );
        let changed = GmudDetails {
            number: GmudNumber::parse("GMUD-2026-ba9876543210").unwrap(),
            title: GmudTitle::parse("Changed").unwrap(),
            ticket: GmudTicket::parse("Changed").unwrap(),
            change_date: jiff::civil::date(2026, 2, 28),
            start_time: GmudStartTime::parse("18:00").unwrap(),
            end_time: GmudEndTime::parse("21:30").unwrap(),
            estimated_duration: Some(GmudEstimatedDuration::parse("Changed").unwrap()),
            impacted_areas: "Changed text".to_owned(),
            requester: GmudRequester::parse("Changed").unwrap(),
            business_approver: Some(GmudBusinessApprover::parse("Changed").unwrap()),
            impacted_services: "Changed text".to_owned(),
            tested_in_staging: false,
            staging_evidence: Some("Changed text".to_owned()),
            tested_by: Some("Changed text".to_owned()),
            owner: GmudOwner::parse("Changed").unwrap(),
            owner_email: Some(GmudOwnerEmail::parse("mudancas@example.com").unwrap()),
            change_type: GmudChangeType::parse("emergency").unwrap(),
            reasons: "Changed text".to_owned(),
            justification: "Changed text".to_owned(),
            configuration_items: "Changed text".to_owned(),
            solution: "Changed text".to_owned(),
            risks: "Changed text".to_owned(),
            schedule: "Changed text".to_owned(),
            validation_plan: "Changed text".to_owned(),
            communication_plan: "Changed text".to_owned(),
            execution_evidence: Some("Changed text".to_owned()),
            ccm_decision: Some(GmudCcmDecision::parse("rejected").unwrap()),
            ccm_decided_by: Some(GmudCcmDecidedBy::parse("Changed").unwrap()),
            ccm_notes: Some("Changed text".to_owned()),
        };

        assert_eq!(gmud.update(changed.clone()), Ok(GmudRevision::Edited));
        gmud.remove();

        assert_eq!(gmud.title(), &changed.title);
        assert_eq!(gmud.number().as_str(), "GMUD-2026-0123456789ab");
        assert_eq!(gmud.ccm_decision(), None, "a edição não traz decisão do CCM");
        assert_eq!(
            gmud.pull_events(),
            [GmudEvent::Updated { id }, GmudEvent::Removed { id }]
        );
    }

    #[test]
    fn numbers_are_validated() {
        assert_eq!(GmudNumber::parse("  "), Err(GmudError::InvalidNumber));
        assert_eq!(GmudError::InvalidNumber.code(), "change_management.invalid_gmud_number");
    }

    #[test]
    fn a_new_gmud_number_uses_the_year_and_the_end_of_its_id() {
        let id = GmudId::new(Uuid::parse_str("01a28025-9743-7616-9692-b2456c376b39").unwrap());

        let number = GmudNumber::assign(id, 2026);

        assert_eq!(number.as_str(), "GMUD-2026-b2456c376b39");
        assert_eq!(GmudNumber::parse(number.as_str()), Ok(number));
        for wrong in [
            "GMUD-26-b2456c376b39",
            "GMUD-2026-B2456C376B39",
            "RDM-2026-b2456c376b39",
            "GMUD-2026-b2456c",
        ] {
            assert_eq!(GmudNumber::parse(wrong), Err(GmudError::InvalidNumber), "{wrong}");
        }
    }

    #[test]
    fn the_ccm_decision_is_recorded_and_announced() {
        let id = GmudId::new(Uuid::from_u128(1));
        let pending = GmudDetails {
            ccm_decision: None,
            ccm_decided_by: None,
            ccm_notes: None,
            ..example()
        };
        let mut gmud = Gmud::restore(id, pending, 1);

        gmud.decide(
            GmudCcmDecision::parse("rejected").unwrap(),
            GmudCcmDecidedBy::parse("Comitê de mudanças").unwrap(),
            Some("Rever o plano de retorno".to_owned()),
        )
        .unwrap();

        assert_eq!(gmud.ccm_decision().map(GmudCcmDecision::as_str), Some("rejected"));
        assert_eq!(gmud.ccm_notes(), Some("Rever o plano de retorno"));
        assert_eq!(gmud.pull_events(), [GmudEvent::Decided { id }]);
    }

    #[test]
    fn the_change_window_is_a_clock_time() {
        assert!(GmudStartTime::parse("17:00").is_ok());
        assert!(GmudEndTime::parse("23:59").is_ok());
        for wrong in ["24:00", "17:60", "5:00", "17h", "abc"] {
            assert_eq!(GmudStartTime::parse(wrong), Err(GmudError::InvalidStartTime), "{wrong}");
        }
    }

    #[test]
    fn the_type_and_the_ccm_decision_come_from_the_form_options() {
        assert!(GmudChangeType::parse("standard").is_ok());
        assert_eq!(GmudChangeType::parse("urgent"), Err(GmudError::InvalidChangeType));
        assert!(GmudCcmDecision::parse("approved").is_ok());
        assert_eq!(GmudCcmDecision::parse("maybe"), Err(GmudError::InvalidCcmDecision));
    }

    #[test]
    fn the_owner_email_must_look_like_an_address() {
        assert!(GmudOwnerEmail::parse("ti@example.com").is_ok());
        for wrong in ["ti", "ti@", "@example.com", "ti@example", "t i@example.com"] {
            assert_eq!(
                GmudOwnerEmail::parse(wrong),
                Err(GmudError::InvalidOwnerEmail),
                "{wrong}"
            );
        }
    }

    #[test]
    fn the_ccm_decision_is_final() {
        let id = GmudId::new(Uuid::from_u128(1));
        let mut approved = Gmud::restore(id, example(), 1);

        let again = approved.decide(
            GmudCcmDecision::parse("rejected").unwrap(),
            GmudCcmDecidedBy::parse("Comitê").unwrap(),
            None,
        );

        assert_eq!(again, Err(GmudError::AlreadyDecided));
        assert_eq!(approved.ccm_decision().map(GmudCcmDecision::as_str), Some("approved"));
        assert!(approved.pull_events().is_empty());
        assert_eq!(GmudError::AlreadyDecided.kind(), RuleKind::Conflict);
    }

    #[test]
    fn an_approved_gmud_cannot_be_edited() {
        let mut approved = Gmud::restore(GmudId::new(Uuid::from_u128(1)), example(), 1);

        assert_eq!(approved.update(example()), Err(GmudError::ApprovedIsLocked));
        assert!(approved.pull_events().is_empty());
    }

    #[test]
    fn editing_a_rejected_gmud_sends_it_back_to_the_ccm() {
        let id = GmudId::new(Uuid::from_u128(1));
        let rejected = GmudDetails {
            ccm_decision: Some(GmudCcmDecision::parse("rejected").unwrap()),
            ..example()
        };
        let mut gmud = Gmud::restore(id, rejected, 3);

        assert_eq!(gmud.update(example()), Ok(GmudRevision::Resubmitted));

        assert_eq!(gmud.ccm_decision(), None);
        assert_eq!(gmud.ccm_decided_by(), None);
        assert_eq!(gmud.ccm_notes(), None);
        assert_eq!(gmud.pull_events(), [GmudEvent::Updated { id }]);
        gmud.decide(
            GmudCcmDecision::parse("approved").unwrap(),
            GmudCcmDecidedBy::parse("Comitê").unwrap(),
            None,
        )
        .expect("nova avaliação do CCM");
    }
}
