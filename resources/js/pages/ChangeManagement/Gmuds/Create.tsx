import { Head } from '@inertiajs/react';

import GmudForm from '@/components/gmud/form';
import { AppLayout } from '@/components/gmud/layout';

export default function Create() {
    return (
        <>
            <Head title="Nova GMUD" />
            <AppLayout
                title="Nova GMUD"
                subtitle="O número é gerado ao salvar. A decisão do CCM é registrada depois, na tela de aprovação."
            >
                <GmudForm />
            </AppLayout>
        </>
    );
}
