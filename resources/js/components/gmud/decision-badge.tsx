import { Badge } from '@/components/ui/badge';

import type { Gmud } from './types';

export function DecisionBadge({ decision }: { decision: Gmud['ccm_decision'] }) {
    if (decision === 'approved') {
        return <Badge className="border-transparent bg-emerald-600 text-white">Aprovada</Badge>;
    }
    if (decision === 'rejected') {
        return <Badge variant="destructive">Rejeitada</Badge>;
    }

    return (
        <Badge variant="outline" className="border-brand-orange/60 text-foreground">
            Aguardando CCM
        </Badge>
    );
}
