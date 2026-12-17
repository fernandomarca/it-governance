import { History } from 'lucide-react';

import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';

import type { HistoryEntry } from './types';

const OPERATIONS: Record<HistoryEntry['operation'], string> = {
    created: 'Criação',
    updated: 'Edição',
    resubmitted: 'Reenviada ao CCM',
    decided: 'Decisão do CCM',
    deleted: 'Remoção',
};

const dateTime = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'medium' });

/** `performed_at` vem em UTC sem fuso (`2026-12-16T19:00:00`); o `Z` faz o navegador converter. */
const asUtc = (value: string) => new Date(/[zZ]|[+-]\d\d:?\d\d$/.test(value) ? value : `${value}Z`);

export function GmudHistory({ entries }: { entries: HistoryEntry[] }) {
    return (
        <Card className="print:hidden">
            <CardHeader>
                <CardTitle className="flex items-center gap-2 text-base">
                    <History className="size-4" />
                    Auditoria
                </CardTitle>
            </CardHeader>
            <CardContent>
                <ol className="flex flex-col gap-3 text-sm">
                    {entries.map((entry) => (
                        <li key={entry.id} className="border-l-2 border-brand-orange/60 pl-3">
                            <span className="font-medium">{OPERATIONS[entry.operation]}</span>
                            <span className="text-muted-foreground">
                                {' '}
                                · versão {entry.version} · {dateTime.format(asUtc(entry.performed_at))} ·{' '}
                                {entry.db_user}
                            </span>
                        </li>
                    ))}
                    {entries.length === 0 && <li className="text-muted-foreground">Sem registros.</li>}
                </ol>
            </CardContent>
        </Card>
    );
}
