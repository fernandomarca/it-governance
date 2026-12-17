import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Eye, Gavel, Lock, RotateCcw, Trash2 } from 'lucide-react';

import { DecisionBadge } from '@/components/gmud/decision-badge';
import GmudForm from '@/components/gmud/form';
import { GmudHistory } from '@/components/gmud/history';
import { AppLayout } from '@/components/gmud/layout';
import type { Gmud, HistoryEntry } from '@/components/gmud/types';
import { GmudView } from '@/components/gmud/view';
import { Button } from '@/components/ui/button';

interface Props {
    gmud: Gmud;
    history: HistoryEntry[];
}

export default function Edit({ gmud, history }: Props) {
    return (
        <>
            <Head title={gmud.number} />
            <AppLayout
                title={gmud.number}
                subtitle={
                    <span className="flex items-center gap-2">
                        {gmud.title} <DecisionBadge decision={gmud.ccm_decision} />
                    </span>
                }
                actions={
                    <>
                        <Button variant="ghost" asChild>
                            <Link href={`/gmuds/${gmud.id}`}>
                                <Eye /> Visualizar
                            </Link>
                        </Button>
                        <Button variant="outline" asChild>
                            <Link href={`/gmuds/${gmud.id}/decision`}>
                                <Gavel /> Decisão do CCM
                            </Link>
                        </Button>
                        <Button variant="ghost" className="text-destructive hover:text-destructive" asChild>
                            <Link
                                href={`/gmuds/${gmud.id}`}
                                method="delete"
                                as="button"
                                onBefore={() => confirm(`Remover a ${gmud.number}? A remoção fica na auditoria.`)}
                            >
                                <Trash2 /> Remover
                            </Link>
                        </Button>
                    </>
                }
            >
                {gmud.ccm_decision === 'approved' ? (
                    <>
                        <Notice icon={<Lock className="size-4" />} tone="locked">
                            Aprovada pelo CCM: a GMUD não pode mais ser editada.
                        </Notice>
                        <GmudView gmud={gmud} />
                    </>
                ) : (
                    <>
                        {gmud.ccm_decision === 'rejected' && (
                            <Notice icon={<RotateCcw className="size-4" />} tone="rejected">
                                Rejeitada pelo CCM{gmud.ccm_notes ? `: ${gmud.ccm_notes}` : '.'} Ao salvar, a GMUD volta
                                para "Aguardando CCM" para uma nova avaliação.
                            </Notice>
                        )}
                        {/* Remonta a cada versão para mostrar o que foi salvo. */}
                        <GmudForm key={gmud.version} gmud={gmud} />
                    </>
                )}
                <GmudHistory entries={history} />
            </AppLayout>
        </>
    );
}

function Notice({ icon, tone, children }: { icon: ReactNode; tone: 'locked' | 'rejected'; children: ReactNode }) {
    const tones = {
        locked: 'border-emerald-500/30 bg-emerald-500/10 text-emerald-800 dark:text-emerald-200',
        rejected: 'border-destructive/40 bg-destructive/10 text-destructive',
    };

    return (
        <div role="status" className={`flex items-start gap-2 rounded-md border px-4 py-3 text-sm ${tones[tone]}`}>
            <span className="mt-0.5">{icon}</span>
            <p className="[overflow-wrap:anywhere]">{children}</p>
        </div>
    );
}
