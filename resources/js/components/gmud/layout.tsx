import { Link, usePage } from '@inertiajs/react';
import { CheckCircle2, ClipboardList, Moon, Sun } from 'lucide-react';
import { useState, type ReactNode } from 'react';

import { Button } from '@/components/ui/button';

interface Props {
    title: string;
    subtitle?: ReactNode;
    actions?: ReactNode;
    children: ReactNode;
}

function ThemeToggle() {
    const [dark, setDark] = useState(() => document.documentElement.classList.contains('dark'));

    const toggle = () => {
        const next = !dark;
        document.documentElement.classList.toggle('dark', next);
        localStorage.setItem('theme', next ? 'dark' : 'light');
        setDark(next);
    };

    return (
        <Button variant="ghost" size="icon" onClick={toggle} aria-label={dark ? 'Usar tema claro' : 'Usar tema escuro'}>
            {dark ? <Sun /> : <Moon />}
        </Button>
    );
}

export function AppLayout({ title, subtitle, actions, children }: Props) {
    const { toast } = usePage().flash;

    return (
        <div className="min-h-screen">
            <header className="border-b bg-card/80 backdrop-blur print:hidden">
                <div className="mx-auto flex h-14 max-w-6xl items-center justify-between px-6">
                    <Link href="/gmuds" className="flex items-center gap-2 font-semibold">
                        <ClipboardList className="size-5 text-brand-orange" />
                        IT Governance
                        <span className="text-muted-foreground font-normal">· GMUDs</span>
                    </Link>
                    <ThemeToggle />
                </div>
            </header>

            <main className="mx-auto flex max-w-6xl flex-col gap-6 px-6 py-8 print:p-0">
                <div className="flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                        {subtitle && <div className="text-muted-foreground text-sm">{subtitle}</div>}
                    </div>
                    {actions && <div className="flex flex-wrap items-center gap-2 print:hidden">{actions}</div>}
                </div>

                {typeof toast === 'string' && (
                    <div
                        role="status"
                        className="flex items-center gap-2 rounded-md border border-emerald-500/30 bg-emerald-500/10 px-4 py-3 text-sm text-emerald-800 print:hidden dark:text-emerald-200"
                    >
                        <CheckCircle2 className="size-4" />
                        {toast}
                    </div>
                )}

                {children}
            </main>
        </div>
    );
}
