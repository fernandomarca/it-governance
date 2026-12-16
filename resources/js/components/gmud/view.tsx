import { Check, Minus } from 'lucide-react';
import type { ReactNode } from 'react';

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';

import { DecisionBadge } from './decision-badge';
import { REASONS, changeTypeLabel, formatDate, parseList, type Gmud } from './types';

interface Risk {
    risk: string;
    impact: string;
    probability: string;
    criticality: string;
    mitigation: string;
}

interface Activity {
    activity: string;
    window: string;
    executors: string;
    contact: string;
}

interface Scenario {
    scenario: string;
    expected_result: string;
    ok: boolean;
}

interface Communication {
    audience: string;
    channel: string;
    owner: string;
}

/** Linhas sem nenhum valor preenchido não aparecem. */
const filled = <T extends object>(rows: T[]) =>
    rows.filter((row) => Object.values(row).some((value) => typeof value === 'string' && value.trim() !== ''));

/** A GMUD completa, só para leitura, na ordem do documento RDM. */
export function GmudView({ gmud }: { gmud: Gmud }) {
    const reasons = parseList<string>(gmud.reasons)
        .map((value) => REASONS.find((reason) => reason.value === value)?.label ?? value)
        .join(', ');

    return (
        <div className="flex flex-col gap-6">
            <Section title="Identificação">
                <Fields>
                    <Item label="Nº da GMUD">
                        <span className="font-mono">{gmud.number}</span>
                    </Item>
                    <Item label="Nº do chamado GLPI / work item">{gmud.ticket}</Item>
                    <Item label="Título" wide>
                        {gmud.title}
                    </Item>
                    <Item label="Data da mudança">{formatDate(gmud.change_date)}</Item>
                    <Item label="Janela">
                        {gmud.start_time} às {gmud.end_time}
                        {gmud.estimated_duration && ` · ${gmud.estimated_duration}`}
                    </Item>
                </Fields>
            </Section>

            <Section title="Envolvidos">
                <Fields>
                    <Item label="Solicitante">{gmud.requester}</Item>
                    <Item label="Aprovador área de negócio (alinhamento)">{gmud.business_approver}</Item>
                    <Item label="Responsável da RDM">{gmud.owner}</Item>
                    <Item label="E-mail do responsável">{gmud.owner_email}</Item>
                </Fields>
            </Section>

            <Section title="Classificação">
                <Fields>
                    <Item label="Tipo de mudança">{changeTypeLabel(gmud.change_type)}</Item>
                    <Item label="Motivo da mudança">{reasons}</Item>
                </Fields>
            </Section>

            <Section title="Escopo e justificativa">
                <Fields>
                    <Item label="Área(s) de negócio impactada(s)" wide>
                        {gmud.impacted_areas}
                    </Item>
                    <Item label="Serviço impactado" wide>
                        {gmud.impacted_services}
                    </Item>
                    <Item label="Necessidade" wide>
                        {gmud.justification}
                    </Item>
                    <Item label="Itens de Configuração (ICs) impactados" wide>
                        {gmud.configuration_items}
                    </Item>
                    <Item label="Solução" wide>
                        {gmud.solution}
                    </Item>
                </Fields>
            </Section>

            <Section title="Homologação">
                <Fields>
                    <Item label="Testado em homologação">{gmud.tested_in_staging ? 'Sim' : 'Não'}</Item>
                    <Item label="Teste executado por">{gmud.tested_by}</Item>
                    <Item label="Evidências" wide>
                        {gmud.staging_evidence}
                    </Item>
                </Fields>
            </Section>

            <Section title="Riscos previstos">
                <ReadTable
                    columns={['Risco', 'Impacto', 'Probabilidade', 'Criticidade', 'Mitigação']}
                    widths={['w-[30%]', 'w-[12%]', 'w-[14%]', 'w-[12%]']}
                    rows={filled(parseList<Risk>(gmud.risks)).map((row) => [
                        row.risk,
                        row.impact,
                        row.probability,
                        row.criticality,
                        row.mitigation,
                    ])}
                />
            </Section>

            <Section title="Cronograma da mudança">
                <ReadTable
                    columns={['Atividade', 'Horário início/fim', 'Executante(s)', 'Contato (e-mail)']}
                    widths={['w-[38%]', 'w-[17%]', 'w-[20%]']}
                    rows={filled(parseList<Activity>(gmud.schedule)).map((row) => [
                        row.activity,
                        row.window,
                        row.executors,
                        row.contact,
                    ])}
                />
            </Section>

            <Section title="Plano de validação / critérios de aceite">
                <ReadTable
                    columns={['Cenário', 'Resultado esperado', 'OK?']}
                    widths={['w-[35%]', '', 'w-16']}
                    rows={filled(parseList<Scenario>(gmud.validation_plan)).map((row) => [
                        row.scenario,
                        row.expected_result,
                        row.ok ? (
                            <Check className="size-4 text-emerald-600" aria-label="Validado" />
                        ) : (
                            <Minus className="text-muted-foreground size-4" aria-label="Não validado" />
                        ),
                    ])}
                />
            </Section>

            <Section title="Plano de comunicação da mudança">
                <ReadTable
                    columns={['Público', 'Canal', 'Responsável']}
                    rows={filled(parseList<Communication>(gmud.communication_plan)).map((row) => [
                        row.audience,
                        row.channel,
                        row.owner,
                    ])}
                />
            </Section>

            <Section title="Evidências de execução da mudança">
                <Fields>
                    <Item label="Evidências" wide>
                        {gmud.execution_evidence}
                    </Item>
                </Fields>
            </Section>

            <Section title="CCM">
                <Fields>
                    <Item label="Aprovado/Rejeitado no CCM">
                        <DecisionBadge decision={gmud.ccm_decision} />
                    </Item>
                    <Item label="Registrado por">{gmud.ccm_decided_by}</Item>
                    <Item label="Ressalvas" wide>
                        {gmud.ccm_notes}
                    </Item>
                </Fields>
            </Section>
        </div>
    );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
    return (
        <Card className="break-inside-avoid">
            <CardHeader>
                <CardTitle className="text-base">{title}</CardTitle>
            </CardHeader>
            <CardContent>{children}</CardContent>
        </Card>
    );
}

function Fields({ children }: { children: ReactNode }) {
    return <dl className="grid gap-x-8 gap-y-4 sm:grid-cols-2">{children}</dl>;
}

function Item({ label, wide, children }: { label: string; wide?: boolean; children: ReactNode }) {
    const empty = children === null || children === undefined || children === '';

    return (
        <div className={`flex min-w-0 flex-col gap-1 ${wide ? 'sm:col-span-2' : ''}`}>
            <dt className="text-muted-foreground text-xs font-medium tracking-wide uppercase">{label}</dt>
            <dd className="text-sm whitespace-pre-line [overflow-wrap:anywhere]">
                {empty ? <span className="text-muted-foreground">—</span> : children}
            </dd>
        </div>
    );
}

function ReadTable({ columns, widths = [], rows }: { columns: string[]; widths?: string[]; rows: ReactNode[][] }) {
    if (rows.length === 0) {
        return <p className="text-muted-foreground text-sm">Nada informado.</p>;
    }

    return (
        <div className="overflow-hidden rounded-md border">
            <Table className="table-fixed">
                <TableHeader>
                    <TableRow>
                        {columns.map((column, index) => (
                            <TableHead key={column} className={`whitespace-normal ${widths[index] ?? ''}`}>
                                {column}
                            </TableHead>
                        ))}
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {rows.map((cells, index) => (
                        <TableRow key={index} className="align-top">
                            {cells.map((cell, column) => (
                                <TableCell key={column} className="whitespace-pre-line [overflow-wrap:anywhere]">
                                    {cell || <span className="text-muted-foreground">—</span>}
                                </TableCell>
                            ))}
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
        </div>
    );
}
