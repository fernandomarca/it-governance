import { Head, Link } from '@inertiajs/react';
import { Gavel, Pencil, Printer } from 'lucide-react';

import { DecisionBadge } from '@/components/gmud/decision-badge';
import { GmudHistory } from '@/components/gmud/history';
import { AppLayout } from '@/components/gmud/layout';
import type { Gmud, HistoryEntry } from '@/components/gmud/types';
import { GmudView } from '@/components/gmud/view';
import { Button } from '@/components/ui/button';

interface Props {
    gmud: Gmud;
    history: HistoryEntry[];
}

export default function Show({ gmud, history }: Props) {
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
                        {gmud.ccm_decision !== 'approved' && (
                            <Button variant="outline" asChild>
                                <Link href={`/gmuds/${gmud.id}/edit`}>
                                    <Pencil /> Editar
                                </Link>
                            </Button>
                        )}
                        <Button variant="outline" asChild>
                            <Link href={`/gmuds/${gmud.id}/decision`}>
                                <Gavel /> Decisão do CCM
                            </Link>
                        </Button>
                        <Button variant="ghost" onClick={() => window.print()}>
                            <Printer /> Imprimir
                        </Button>
                    </>
                }
            >
                <GmudView gmud={gmud} />
                <GmudHistory entries={history} />
            </AppLayout>
        </>
    );
}
