import { Form, Head, Link } from '@inertiajs/react';
import { Eye } from 'lucide-react';
import type { ReactNode } from 'react';

import { DecisionBadge } from '@/components/gmud/decision-badge';
import { FieldError } from '@/components/gmud/form';
import { GmudHistory } from '@/components/gmud/history';
import { AppLayout } from '@/components/gmud/layout';
import { REASONS, changeTypeLabel, formatDate, parseList, type Gmud, type HistoryEntry } from '@/components/gmud/types';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Separator } from '@/components/ui/separator';
import { Textarea } from '@/components/ui/textarea';

interface Props {
    gmud: Gmud;
    history: HistoryEntry[];
}

interface Risk {
    risk: string;
    impact: string;
    probability: string;
    criticality: string;
}

export default function Decision({ gmud, history }: Props) {
    const reasons = parseList<string>(gmud.reasons)
        .map((value) => REASONS.find((reason) => reason.value === value)?.label ?? value)
        .join(', ');
    const risks = parseList<Risk>(gmud.risks).filter((risk) => risk.risk);

    return (
        <>
            <Head title={`CCM · ${gmud.number}`} />
            <AppLayout
                title={`Decisão do CCM · ${gmud.number}`}
                subtitle={gmud.title}
                actions={
                    <Button variant="ghost" asChild>
                        <Link href={`/gmuds/${gmud.id}`}>
                            <Eye /> Ver GMUD completa
                        </Link>
                    </Button>
                }
            >
                <div className="grid gap-6 lg:grid-cols-[1fr_380px]">
                    <Card>
                        <CardHeader>
                            <CardTitle className="text-base">Resumo da mudança</CardTitle>
                        </CardHeader>
                        <CardContent className="grid gap-4 text-sm">
                            <dl className="grid gap-x-6 gap-y-3 sm:grid-cols-2">
                                <Item label="Chamado">{gmud.ticket}</Item>
                                <Item label="Janela">
                                    {formatDate(gmud.change_date)} · {gmud.start_time}–{gmud.end_time}
                                    {gmud.estimated_duration && ` (${gmud.estimated_duration})`}
                                </Item>
                                <Item label="Tipo">{changeTypeLabel(gmud.change_type)}</Item>
                                <Item label="Motivo">{reasons || '—'}</Item>
                                <Item label="Solicitante">{gmud.requester}</Item>
                                <Item label="Responsável">{gmud.owner}</Item>
                                <Item label="Testado em homologação">{gmud.tested_in_staging ? 'Sim' : 'Não'}</Item>
                                <Item label="Serviço impactado">{gmud.impacted_services}</Item>
                            </dl>
                            <Separator />
                            <Item label="Necessidade">{gmud.justification}</Item>
                            <Item label="Solução">{gmud.solution}</Item>
                            {risks.length > 0 && (
                                <Item label="Riscos">
                                    <ul className="list-disc pl-5">
                                        {risks.map((risk, index) => (
                                            <li key={index}>
                                                {risk.risk}
                                                <span className="text-muted-foreground">
                                                    {' '}
                                                    — impacto {risk.impact || '—'}, probabilidade{' '}
                                                    {risk.probability || '—'}, criticidade {risk.criticality || '—'}
                                                </span>
                                            </li>
                                        ))}
                                    </ul>
                                </Item>
                            )}
                        </CardContent>
                    </Card>

                    <Card className="h-fit border-t-4 border-t-brand-orange">
                        <CardHeader>
                            <CardTitle className="flex items-center justify-between text-base">
                                Decisão <DecisionBadge decision={gmud.ccm_decision} />
                            </CardTitle>
                            <CardDescription>
                                {gmud.ccm_decision === 'approved'
                                    ? 'Decisão definitiva: a GMUD está aprovada e não pode mais ser editada.'
                                    : gmud.ccm_decision === 'rejected'
                                      ? 'Rejeição registrada; não vira aprovação. Uma nova avaliação só depois de editar a GMUD.'
                                      : 'A decisão é registrada uma única vez e não pode ser alterada depois.'}
                            </CardDescription>
                        </CardHeader>
                        <CardContent>
                            {gmud.ccm_decision ? (
                                <dl className="flex flex-col gap-4 text-sm">
                                    <Item label="Registrado por">{gmud.ccm_decided_by ?? '—'}</Item>
                                    <Item label="Ressalvas">{gmud.ccm_notes ?? '—'}</Item>
                                    {gmud.ccm_decision === 'rejected' && (
                                        <p className="text-muted-foreground">
                                            Para uma nova avaliação,{' '}
                                            <Link
                                                href={`/gmuds/${gmud.id}/edit`}
                                                className="underline underline-offset-4"
                                            >
                                                edite a GMUD
                                            </Link>
                                            : ao salvar, ela volta para "Aguardando CCM".
                                        </p>
                                    )}
                                </dl>
                            ) : (
                                <Form
                                    action={`/gmuds/${gmud.id}/decision`}
                                    method="put"
                                    className="flex flex-col gap-4"
                                >
                                    {({ errors, processing }) => (
                                        <>
                                            <input type="hidden" name="expected_version" value={gmud.version} />
                                            <div className="flex flex-col gap-2">
                                                <Label htmlFor="decision">
                                                    Aprovado/Rejeitado no CCM{' '}
                                                    <span className="text-destructive">*</span>
                                                </Label>
                                                <Select name="decision">
                                                    <SelectTrigger
                                                        id="decision"
                                                        className="w-full"
                                                        aria-invalid={!!errors.decision}
                                                    >
                                                        <SelectValue placeholder="Selecione a decisão" />
                                                    </SelectTrigger>
                                                    <SelectContent>
                                                        <SelectItem value="approved">Aprovada</SelectItem>
                                                        <SelectItem value="rejected">Rejeitada</SelectItem>
                                                    </SelectContent>
                                                </Select>
                                                <FieldError message={errors.decision} />
                                            </div>
                                            <div className="flex flex-col gap-2">
                                                <Label htmlFor="decided_by">
                                                    Registrado por <span className="text-destructive">*</span>
                                                </Label>
                                                <Input
                                                    id="decided_by"
                                                    name="decided_by"
                                                    aria-invalid={!!errors.decided_by}
                                                />
                                                <FieldError message={errors.decided_by} />
                                            </div>
                                            <div className="flex flex-col gap-2">
                                                <Label htmlFor="notes">Ressalvas</Label>
                                                <Textarea id="notes" name="notes" rows={4} />
                                                <FieldError message={errors.notes} />
                                            </div>
                                            <Button type="submit" disabled={processing}>
                                                {processing ? 'Registrando…' : 'Registrar decisão'}
                                            </Button>
                                        </>
                                    )}
                                </Form>
                            )}
                        </CardContent>
                    </Card>
                </div>

                <GmudHistory entries={history} />
            </AppLayout>
        </>
    );
}

function Item({ label, children }: { label: string; children: ReactNode }) {
    return (
        <div className="flex flex-col gap-1">
            <dt className="text-muted-foreground text-xs font-medium tracking-wide uppercase">{label}</dt>
            <dd className="whitespace-pre-line">{children}</dd>
        </div>
    );
}
