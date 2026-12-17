import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { Eye, FilePlus2, Gavel, Pencil } from 'lucide-react';

import { DecisionBadge } from '@/components/gmud/decision-badge';
import { AppLayout } from '@/components/gmud/layout';
import { changeTypeLabel, formatDate, type Gmud } from '@/components/gmud/types';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';

interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

interface Props {
    gmuds: {
        data: Gmud[];
        links: PaginationLink[];
        from: number | null;
        to: number | null;
        total: number;
    };
}

const HEAD = 'whitespace-normal';
const CELL = 'whitespace-normal [overflow-wrap:anywhere]';

function Action({
    href,
    label,
    disabled,
    children,
}: {
    href: string;
    label: string;
    disabled?: string;
    children: ReactNode;
}) {
    if (disabled) {
        return (
            <Button variant="ghost" size="icon" disabled aria-label={disabled} title={disabled}>
                {children}
            </Button>
        );
    }

    return (
        <Button variant="ghost" size="icon" asChild>
            <Link href={href} aria-label={label} title={label}>
                {children}
            </Link>
        </Button>
    );
}

export default function Index({ gmuds }: Props) {
    return (
        <>
            <Head title="GMUDs" />
            <AppLayout
                title="GMUDs"
                subtitle="Requisições de mudança (RDM) registradas"
                actions={
                    <Button asChild>
                        <Link href="/gmuds/create">
                            <FilePlus2 /> Nova GMUD
                        </Link>
                    </Button>
                }
            >
                <Card className="overflow-hidden py-0">
                    {/* `table-fixed`: a tabela ocupa a largura do cartão e os textos quebram linha. */}
                    <Table className="table-fixed">
                        <TableHeader>
                            <TableRow>
                                <TableHead className={`w-[15%] ${HEAD}`}>Nº</TableHead>
                                <TableHead className={HEAD}>Título</TableHead>
                                <TableHead className={`w-[10%] ${HEAD}`}>Chamado</TableHead>
                                <TableHead className={`w-[9%] ${HEAD}`}>Data</TableHead>
                                <TableHead className={`w-[8%] ${HEAD}`}>Janela</TableHead>
                                <TableHead className={`w-[9%] ${HEAD}`}>Tipo</TableHead>
                                <TableHead className={`w-[11%] ${HEAD}`}>Responsável</TableHead>
                                <TableHead className={`w-[10%] ${HEAD}`}>CCM</TableHead>
                                <TableHead className={`w-32 text-center ${HEAD}`}>Ações</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {gmuds.data.map((gmud) => (
                                <TableRow key={gmud.id} className="align-top">
                                    <TableCell className={`font-mono text-xs ${CELL}`}>{gmud.number}</TableCell>
                                    <TableCell className={`font-medium ${CELL}`}>{gmud.title}</TableCell>
                                    <TableCell className={CELL}>{gmud.ticket}</TableCell>
                                    <TableCell className={CELL}>{formatDate(gmud.change_date)}</TableCell>
                                    <TableCell className={CELL}>
                                        {gmud.start_time}–{gmud.end_time}
                                    </TableCell>
                                    <TableCell className={CELL}>{changeTypeLabel(gmud.change_type)}</TableCell>
                                    <TableCell className={CELL}>{gmud.owner}</TableCell>
                                    <TableCell className={CELL}>
                                        <DecisionBadge decision={gmud.ccm_decision} />
                                    </TableCell>
                                    <TableCell className="whitespace-normal">
                                        <div className="flex items-center justify-center gap-1">
                                            <Action href={`/gmuds/${gmud.id}`} label="Visualizar">
                                                <Eye />
                                            </Action>
                                            <Action
                                                href={`/gmuds/${gmud.id}/edit`}
                                                label="Editar"
                                                disabled={
                                                    gmud.ccm_decision === 'approved'
                                                        ? 'Aprovada: não pode mais ser editada'
                                                        : undefined
                                                }
                                            >
                                                <Pencil />
                                            </Action>
                                            <Action href={`/gmuds/${gmud.id}/decision`} label="Decisão do CCM">
                                                <Gavel />
                                            </Action>
                                        </div>
                                    </TableCell>
                                </TableRow>
                            ))}
                            {gmuds.data.length === 0 && (
                                <TableRow>
                                    <TableCell colSpan={9} className="text-muted-foreground py-10 text-center">
                                        Nenhuma GMUD registrada.
                                    </TableCell>
                                </TableRow>
                            )}
                        </TableBody>
                    </Table>
                </Card>

                <footer className="flex items-center justify-between text-sm">
                    <span className="text-muted-foreground">
                        {gmuds.total > 0 ? `${gmuds.from}–${gmuds.to} de ${gmuds.total}` : '0 resultados'}
                    </span>
                    <Pagination links={gmuds.links} />
                </footer>
            </AppLayout>
        </>
    );
}

function Pagination({ links }: { links: PaginationLink[] }) {
    if (links.length <= 3) {
        return null;
    }

    return (
        <nav className="flex gap-1">
            {links.map((link, index) =>
                link.url ? (
                    <Button key={index} variant={link.active ? 'default' : 'ghost'} size="sm" asChild>
                        <Link href={link.url} preserveState dangerouslySetInnerHTML={{ __html: link.label }} />
                    </Button>
                ) : (
                    <span
                        key={index}
                        className="text-muted-foreground px-3 py-1"
                        dangerouslySetInnerHTML={{ __html: link.label }}
                    />
                ),
            )}
        </nav>
    );
}
