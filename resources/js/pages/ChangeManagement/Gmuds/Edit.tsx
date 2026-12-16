import { Head, Link } from '@inertiajs/react';
import { Eye, Gavel, Trash2 } from 'lucide-react';

import { DecisionBadge } from '@/components/gmud/decision-badge';
import GmudForm from '@/components/gmud/form';
import { GmudHistory } from '@/components/gmud/history';
import { AppLayout } from '@/components/gmud/layout';
import type { Gmud, HistoryEntry } from '@/components/gmud/types';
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
                {/* Remonta a cada versão para mostrar o que foi salvo. */}
                <GmudForm key={gmud.version} gmud={gmud} />
                <GmudHistory entries={history} />
            </AppLayout>
        </>
    );
}
