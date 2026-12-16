import { Form, Link } from '@inertiajs/react';
import { Plus, Trash2 } from 'lucide-react';
import { useState, type ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Textarea } from '@/components/ui/textarea';

import { CHANGE_TYPES, REASONS, parseList, type Gmud } from './types';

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

const LEVELS = ['Alto', 'Médio', 'Baixo'];
const LIKELIHOODS = ['Alta', 'Média', 'Baixa'];

const newRisk = (): Risk => ({ risk: '', impact: '', probability: '', criticality: '', mitigation: '' });
const newActivity = (): Activity => ({ activity: '', window: '', executors: '', contact: '' });
const newScenario = (): Scenario => ({ scenario: '', expected_result: '', ok: false });
const newCommunication = (): Communication => ({ audience: '', channel: '', owner: '' });

/** Uma tabela começa com uma linha vazia para o usuário preencher. */
function rows<T>(json: string | undefined, empty: () => T): T[] {
    const list = parseList<T>(json);
    return list.length > 0 ? list : [empty()];
}

export default function GmudForm({ gmud }: { gmud?: Gmud }) {
    const [reasons, setReasons] = useState<string[]>(() => parseList<string>(gmud?.reasons));
    const [risks, setRisks] = useState(() => rows(gmud?.risks, newRisk));
    const [schedule, setSchedule] = useState(() => rows(gmud?.schedule, newActivity));
    const [validation, setValidation] = useState(() => rows(gmud?.validation_plan, newScenario));
    const [communication, setCommunication] = useState(() => rows(gmud?.communication_plan, newCommunication));

    return (
        <Form
            action={gmud ? `/gmuds/${gmud.id}` : '/gmuds'}
            method={gmud ? 'put' : 'post'}
            className="flex flex-col gap-6"
        >
            {({ errors, processing }) => (
                <>
                    {gmud && <input type="hidden" name="expected_version" value={gmud.version} />}
                    <input type="hidden" name="reasons" value={JSON.stringify(reasons)} />
                    <input type="hidden" name="risks" value={JSON.stringify(risks)} />
                    <input type="hidden" name="schedule" value={JSON.stringify(schedule)} />
                    <input type="hidden" name="validation_plan" value={JSON.stringify(validation)} />
                    <input type="hidden" name="communication_plan" value={JSON.stringify(communication)} />

                    {Object.keys(errors).length > 0 && (
                        <div
                            role="alert"
                            className="rounded-md border border-destructive/40 bg-destructive/10 px-4 py-3 text-sm text-destructive"
                        >
                            Revise os campos destacados antes de salvar.
                        </div>
                    )}

                    <Section title="Identificação">
                        <div className="grid gap-4 md:grid-cols-2">
                            <Field label="Título" name="title" error={errors.title} required className="md:col-span-2">
                                <Input
                                    id="title"
                                    name="title"
                                    defaultValue={gmud?.title}
                                    aria-invalid={!!errors.title}
                                />
                            </Field>
                            <Field label="Nº do chamado GLPI / work item" name="ticket" error={errors.ticket} required>
                                <Input
                                    id="ticket"
                                    name="ticket"
                                    defaultValue={gmud?.ticket}
                                    aria-invalid={!!errors.ticket}
                                />
                            </Field>
                            <Field label="Data da mudança" name="change_date" error={errors.change_date} required>
                                <Input
                                    id="change_date"
                                    name="change_date"
                                    type="date"
                                    defaultValue={gmud?.change_date}
                                    aria-invalid={!!errors.change_date}
                                />
                            </Field>
                            <Field label="Hora de início prevista" name="start_time" error={errors.start_time} required>
                                <Input
                                    id="start_time"
                                    name="start_time"
                                    type="time"
                                    defaultValue={gmud?.start_time}
                                    aria-invalid={!!errors.start_time}
                                />
                            </Field>
                            <Field label="Hora de fim prevista" name="end_time" error={errors.end_time} required>
                                <Input
                                    id="end_time"
                                    name="end_time"
                                    type="time"
                                    defaultValue={gmud?.end_time}
                                    aria-invalid={!!errors.end_time}
                                />
                            </Field>
                            <Field
                                label="Duração estimada da janela"
                                name="estimated_duration"
                                error={errors.estimated_duration}
                            >
                                <Input
                                    id="estimated_duration"
                                    name="estimated_duration"
                                    placeholder="ex.: 3h (implantação)"
                                    defaultValue={gmud?.estimated_duration ?? ''}
                                />
                            </Field>
                        </div>
                    </Section>

                    <Section title="Envolvidos">
                        <div className="grid gap-4 md:grid-cols-2">
                            <Field label="Solicitante" name="requester" error={errors.requester} required>
                                <Input
                                    id="requester"
                                    name="requester"
                                    defaultValue={gmud?.requester}
                                    aria-invalid={!!errors.requester}
                                />
                            </Field>
                            <Field
                                label="Aprovador área de negócio (alinhamento)"
                                name="business_approver"
                                error={errors.business_approver}
                            >
                                <Input
                                    id="business_approver"
                                    name="business_approver"
                                    defaultValue={gmud?.business_approver ?? ''}
                                />
                            </Field>
                            <Field label="Responsável da RDM" name="owner" error={errors.owner} required>
                                <Input
                                    id="owner"
                                    name="owner"
                                    defaultValue={gmud?.owner}
                                    aria-invalid={!!errors.owner}
                                />
                            </Field>
                            <Field label="E-mail do responsável" name="owner_email" error={errors.owner_email}>
                                <Input
                                    id="owner_email"
                                    name="owner_email"
                                    type="email"
                                    defaultValue={gmud?.owner_email ?? ''}
                                    aria-invalid={!!errors.owner_email}
                                />
                            </Field>
                        </div>
                    </Section>

                    <Section title="Classificação">
                        <div className="grid gap-6 md:grid-cols-2">
                            <fieldset className="flex flex-col gap-3">
                                <legend className="mb-3 text-sm font-medium">
                                    Tipo de mudança <span className="text-destructive">*</span>
                                </legend>
                                <RadioGroup
                                    name="change_type"
                                    defaultValue={gmud?.change_type ?? 'normal'}
                                    className="flex flex-wrap gap-5"
                                >
                                    {CHANGE_TYPES.map((type) => (
                                        <div key={type.value} className="flex items-center gap-2">
                                            <RadioGroupItem value={type.value} id={`change_type_${type.value}`} />
                                            <Label htmlFor={`change_type_${type.value}`} className="font-normal">
                                                {type.label}
                                            </Label>
                                        </div>
                                    ))}
                                </RadioGroup>
                                <FieldError message={errors.change_type} />
                            </fieldset>
                            <fieldset className="flex flex-col gap-3">
                                <legend className="mb-3 text-sm font-medium">
                                    Motivo da mudança <span className="text-destructive">*</span>
                                </legend>
                                <div className="flex flex-wrap gap-x-5 gap-y-3">
                                    {REASONS.map((reason) => (
                                        <div key={reason.value} className="flex items-center gap-2">
                                            <Checkbox
                                                id={`reason_${reason.value}`}
                                                checked={reasons.includes(reason.value)}
                                                onCheckedChange={(checked) =>
                                                    setReasons((current) =>
                                                        checked === true
                                                            ? [...current, reason.value]
                                                            : current.filter((value) => value !== reason.value),
                                                    )
                                                }
                                            />
                                            <Label htmlFor={`reason_${reason.value}`} className="font-normal">
                                                {reason.label}
                                            </Label>
                                        </div>
                                    ))}
                                </div>
                                <FieldError message={errors.reasons} />
                            </fieldset>
                        </div>
                    </Section>

                    <Section title="Escopo e justificativa" description="Use uma linha por item.">
                        <div className="grid gap-4">
                            <TextField
                                label="Área(s) de negócio impactada(s)"
                                name="impacted_areas"
                                value={gmud?.impacted_areas}
                                error={errors.impacted_areas}
                                required
                            />
                            <TextField
                                label="Serviço impactado"
                                name="impacted_services"
                                value={gmud?.impacted_services}
                                error={errors.impacted_services}
                                required
                            />
                            <TextField
                                label="Necessidade"
                                name="justification"
                                value={gmud?.justification}
                                error={errors.justification}
                                required
                            />
                            <TextField
                                label="Itens de Configuração (ICs) impactados"
                                name="configuration_items"
                                value={gmud?.configuration_items}
                                error={errors.configuration_items}
                                required
                            />
                            <TextField
                                label="Solução"
                                name="solution"
                                value={gmud?.solution}
                                error={errors.solution}
                                required
                                rows={6}
                            />
                        </div>
                    </Section>

                    <Section title="Homologação">
                        <div className="grid gap-4">
                            <div className="flex items-center gap-2">
                                <Checkbox
                                    id="tested_in_staging"
                                    name="tested_in_staging"
                                    defaultChecked={gmud?.tested_in_staging}
                                />
                                <Label htmlFor="tested_in_staging">Testado em homologação</Label>
                            </div>
                            <TextField
                                label="Evidências (links)"
                                name="staging_evidence"
                                value={gmud?.staging_evidence}
                                error={errors.staging_evidence}
                                rows={2}
                            />
                            <TextField
                                label="Teste executado por"
                                name="tested_by"
                                value={gmud?.tested_by}
                                error={errors.tested_by}
                                rows={2}
                            />
                        </div>
                    </Section>

                    <Section title="Riscos previstos" error={errors.risks}>
                        <EditableTable
                            columns={['Risco', 'Impacto', 'Probabilidade', 'Criticidade', 'Mitigação']}
                            widths={['w-[30%]', 'w-[13%]', 'w-[15%]', 'w-[13%]']}
                            rows={risks}
                            setRows={setRisks}
                            empty={newRisk}
                            noun="risco"
                            cells={(row, change) => [
                                <Textarea
                                    key="risk"
                                    aria-label="Risco"
                                    value={row.risk}
                                    onChange={(e) => change({ risk: e.target.value })}
                                />,
                                <Choice
                                    key="impact"
                                    label="Impacto"
                                    options={LEVELS}
                                    value={row.impact}
                                    onChange={(impact) => change({ impact })}
                                />,
                                <Choice
                                    key="probability"
                                    label="Probabilidade"
                                    options={LIKELIHOODS}
                                    value={row.probability}
                                    onChange={(probability) => change({ probability })}
                                />,
                                <Choice
                                    key="criticality"
                                    label="Criticidade"
                                    options={LIKELIHOODS}
                                    value={row.criticality}
                                    onChange={(criticality) => change({ criticality })}
                                />,
                                <Textarea
                                    key="mitigation"
                                    aria-label="Mitigação"
                                    value={row.mitigation}
                                    onChange={(e) => change({ mitigation: e.target.value })}
                                />,
                            ]}
                        />
                    </Section>

                    <Section title="Cronograma da mudança" error={errors.schedule}>
                        <EditableTable
                            columns={['Atividade', 'Horário início/fim', 'Executante(s)', 'Contato (e-mail)']}
                            widths={['w-[38%]', 'w-[17%]', 'w-[20%]']}
                            rows={schedule}
                            setRows={setSchedule}
                            empty={newActivity}
                            noun="atividade"
                            cells={(row, change) => [
                                <Textarea
                                    key="activity"
                                    aria-label="Atividade"
                                    value={row.activity}
                                    onChange={(e) => change({ activity: e.target.value })}
                                />,
                                <Input
                                    key="window"
                                    aria-label="Horário"
                                    value={row.window}
                                    onChange={(e) => change({ window: e.target.value })}
                                />,
                                <Input
                                    key="executors"
                                    aria-label="Executantes"
                                    value={row.executors}
                                    onChange={(e) => change({ executors: e.target.value })}
                                />,
                                <Input
                                    key="contact"
                                    aria-label="Contato"
                                    value={row.contact}
                                    onChange={(e) => change({ contact: e.target.value })}
                                />,
                            ]}
                        />
                    </Section>

                    <Section title="Plano de validação / critérios de aceite" error={errors.validation_plan}>
                        <EditableTable
                            columns={['Cenário', 'Resultado esperado', 'OK?']}
                            widths={['w-[35%]', '', 'w-16']}
                            rows={validation}
                            setRows={setValidation}
                            empty={newScenario}
                            noun="cenário"
                            cells={(row, change) => [
                                <Input
                                    key="scenario"
                                    aria-label="Cenário"
                                    value={row.scenario}
                                    onChange={(e) => change({ scenario: e.target.value })}
                                />,
                                <Textarea
                                    key="expected"
                                    aria-label="Resultado esperado"
                                    value={row.expected_result}
                                    onChange={(e) => change({ expected_result: e.target.value })}
                                />,
                                <Checkbox
                                    key="ok"
                                    aria-label="Cenário validado"
                                    checked={row.ok}
                                    onCheckedChange={(checked) => change({ ok: checked === true })}
                                />,
                            ]}
                        />
                    </Section>

                    <Section title="Plano de comunicação da mudança" error={errors.communication_plan}>
                        <EditableTable
                            columns={['Público', 'Canal', 'Responsável']}
                            rows={communication}
                            setRows={setCommunication}
                            empty={newCommunication}
                            noun="comunicação"
                            cells={(row, change) => [
                                <Input
                                    key="audience"
                                    aria-label="Público"
                                    value={row.audience}
                                    onChange={(e) => change({ audience: e.target.value })}
                                />,
                                <Input
                                    key="channel"
                                    aria-label="Canal"
                                    value={row.channel}
                                    onChange={(e) => change({ channel: e.target.value })}
                                />,
                                <Input
                                    key="owner"
                                    aria-label="Responsável"
                                    value={row.owner}
                                    onChange={(e) => change({ owner: e.target.value })}
                                />,
                            ]}
                        />
                    </Section>

                    <Section title="Evidências de execução da mudança">
                        <TextField
                            label="Evidências (links, prints anexados no chamado, observações)"
                            name="execution_evidence"
                            value={gmud?.execution_evidence}
                            error={errors.execution_evidence}
                        />
                    </Section>

                    <div className="flex items-center justify-end gap-3 print:hidden">
                        <Button variant="ghost" asChild>
                            <Link href="/gmuds">Cancelar</Link>
                        </Button>
                        <Button type="submit" disabled={processing}>
                            {processing ? 'Salvando…' : 'Salvar GMUD'}
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}

function Section({
    title,
    description,
    error,
    children,
}: {
    title: string;
    description?: string;
    error?: string;
    children: ReactNode;
}) {
    return (
        <Card className="break-inside-avoid">
            <CardHeader>
                <CardTitle className="text-base">{title}</CardTitle>
                {description && <CardDescription>{description}</CardDescription>}
            </CardHeader>
            <CardContent>
                {children}
                <FieldError message={error} />
            </CardContent>
        </Card>
    );
}

function Field({
    label,
    name,
    error,
    required,
    className = '',
    children,
}: {
    label: string;
    name: string;
    error?: string;
    required?: boolean;
    className?: string;
    children: ReactNode;
}) {
    return (
        <div className={`flex min-w-0 flex-col gap-2 ${className}`}>
            <Label htmlFor={name}>
                {label} {required && <span className="text-destructive">*</span>}
            </Label>
            {children}
            <FieldError message={error} />
        </div>
    );
}

function TextField({
    label,
    name,
    value,
    error,
    required,
    rows = 4,
}: {
    label: string;
    name: string;
    value?: string | null;
    error?: string;
    required?: boolean;
    rows?: number;
}) {
    return (
        <Field label={label} name={name} error={error} required={required}>
            <Textarea id={name} name={name} rows={rows} defaultValue={value ?? ''} aria-invalid={!!error} />
        </Field>
    );
}

export function FieldError({ message }: { message?: string }) {
    return message ? <p className="mt-1 text-sm text-destructive">{message}</p> : null;
}

function Choice({
    label,
    options,
    value,
    onChange,
}: {
    label: string;
    options: string[];
    value: string;
    onChange: (value: string) => void;
}) {
    return (
        <Select value={value} onValueChange={onChange}>
            <SelectTrigger aria-label={label} className="w-full min-w-28">
                <SelectValue placeholder="—" />
            </SelectTrigger>
            <SelectContent>
                {options.map((option) => (
                    <SelectItem key={option} value={option}>
                        {option}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}

interface EditableTableProps<T> {
    columns: string[];
    /** Largura de cada coluna (classes Tailwind); as sem largura dividem o espaço restante. */
    widths?: string[];
    rows: T[];
    setRows: (rows: T[]) => void;
    empty: () => T;
    noun: string;
    cells: (row: T, change: (part: Partial<T>) => void) => ReactNode[];
}

function EditableTable<T>({ columns, widths = [], rows, setRows, empty, noun, cells }: EditableTableProps<T>) {
    const change = (index: number) => (part: Partial<T>) =>
        setRows(rows.map((row, i) => (i === index ? { ...row, ...part } : row)));
    const remove = (index: number) => {
        const rest = rows.filter((_, i) => i !== index);
        setRows(rest.length > 0 ? rest : [empty()]);
    };

    return (
        <div className="flex flex-col gap-3">
            <div className="overflow-hidden rounded-md border">
                {/* `table-fixed`: as colunas não crescem com o texto digitado; os campos de texto crescem só
                    na altura (field-sizing: content) e quebram palavras longas. */}
                <Table className="min-w-[720px] table-fixed">
                    <TableHeader>
                        <TableRow>
                            {columns.map((column, index) => (
                                <TableHead key={column} className={`whitespace-normal ${widths[index] ?? ''}`}>
                                    {column}
                                </TableHead>
                            ))}
                            <TableHead className="w-12 print:hidden" />
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {rows.map((row, index) => (
                            <TableRow key={index} className="align-top hover:bg-transparent">
                                {cells(row, change(index)).map((cell, column) => (
                                    <TableCell
                                        key={column}
                                        className="whitespace-normal [&_textarea]:min-h-16 [&_textarea]:resize-y"
                                    >
                                        {cell}
                                    </TableCell>
                                ))}
                                <TableCell className="print:hidden">
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon"
                                        onClick={() => remove(index)}
                                        aria-label={`Remover ${noun}`}
                                        className="text-destructive hover:text-destructive"
                                    >
                                        <Trash2 />
                                    </Button>
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
            <Button
                type="button"
                variant="outline"
                size="sm"
                onClick={() => setRows([...rows, empty()])}
                className="self-start print:hidden"
            >
                <Plus /> Adicionar {noun}
            </Button>
        </div>
    );
}
