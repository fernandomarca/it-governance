export interface Gmud {
    id: string;
    number: string;
    title: string;
    ticket: string;
    change_date: string;
    start_time: string;
    end_time: string;
    estimated_duration: string | null;
    impacted_areas: string;
    requester: string;
    business_approver: string | null;
    impacted_services: string;
    tested_in_staging: boolean;
    staging_evidence: string | null;
    tested_by: string | null;
    owner: string;
    owner_email: string | null;
    change_type: string;
    reasons: string;
    justification: string;
    configuration_items: string;
    solution: string;
    risks: string;
    schedule: string;
    validation_plan: string;
    communication_plan: string;
    execution_evidence: string | null;
    ccm_decision: 'approved' | 'rejected' | null;
    ccm_decided_by: string | null;
    ccm_notes: string | null;
    version: number;
}

export interface HistoryEntry {
    id: number;
    operation: 'created' | 'updated' | 'resubmitted' | 'decided' | 'deleted';
    version: number;
    db_user: string;
    performed_at: string;
}

export const CHANGE_TYPES = [
    { value: 'normal', label: 'Normal' },
    { value: 'emergency', label: 'Emergencial' },
    { value: 'standard', label: 'Padrão' },
];

export const REASONS = [
    { value: 'corrective', label: 'Corretiva' },
    { value: 'improvement', label: 'Melhoria' },
    { value: 'update', label: 'Atualização' },
    { value: 'implementation', label: 'Implantação / nova funcionalidade' },
];

export const changeTypeLabel = (value: string) => CHANGE_TYPES.find((item) => item.value === value)?.label ?? value;

/** `2026-12-20` → `20/12/2026`. */
export const formatDate = (value: string) => value.split('-').reverse().join('/');

/** As tabelas do formulário são guardadas como JSON; um valor que não é lista vira lista vazia. */
export function parseList<T>(json: string | null | undefined): T[] {
    try {
        const value: unknown = JSON.parse(json ?? '');
        return Array.isArray(value) ? (value as T[]) : [];
    } catch {
        return [];
    }
}
