import { Activity, BellRing, Building2, CheckCircle2, Receipt, ShieldAlert, TriangleAlert } from 'lucide-react';
import { useState } from 'react';

import { Badge } from '@/components/ui/Badge';
import { BrandMark } from '@/components/ui/BrandMark';
import { cx } from '@/components/ui/cx';
import { Icon } from '@/components/ui/Icon';
import { formatXaf } from '@/lib/format';

type Tab = 'patron' | 'caisse' | 'alertes';

const tabs: { id: Tab; label: string; icon: typeof Activity }[] = [
    { id: 'patron', label: 'Vue Patron', icon: Building2 },
    { id: 'caisse', label: 'Caisse', icon: Receipt },
    { id: 'alertes', label: 'Alertes', icon: BellRing },
];

const sites = [
    { name: 'Le Maquis du Port', revenueXaf: 486_500, share: 100, open: true },
    { name: 'Bar La Terrasse', revenueXaf: 312_000, share: 64, open: true },
    { name: 'Chez Mama Nzé', revenueXaf: 158_750, share: 33, open: false },
];

const sampleTicket = [
    { qty: 4, name: 'Régab 65 cl', totalXaf: 4_000, status: 'Servi' },
    { qty: 2, name: 'Whisky (verre)', totalXaf: 4_000, status: 'En préparation' },
    { qty: 1, name: 'Poisson braisé', totalXaf: 6_000, status: 'Prêt' },
];

const sampleAlerts = [
    {
        title: 'Manquant à la fermeture',
        place: 'Bar La Terrasse · Inès C.',
        detail: 'Comptage libre validé en fin de service',
        amountXaf: -2_500,
        tone: 'danger' as const,
        icon: ShieldAlert,
    },
    {
        title: 'Stock faible — à recommander',
        place: 'Le Maquis du Port',
        detail: 'Bière 65 cl : 1 casier restant',
        amountXaf: null,
        tone: 'warning' as const,
        icon: TriangleAlert,
    },
    {
        title: 'Code secret refusé',
        place: 'Chez Mama Nzé · Paul G.',
        detail: 'Tentative d’annulation d’article',
        amountXaf: null,
        tone: 'danger' as const,
        icon: BellRing,
    },
];

/**
 * Interactive preview on the public landing page. Figures shown here are clearly labelled
 * sample values illustrating the three main views of Green.
 */
export function DashboardPreview() {
    const [active, setActive] = useState<Tab>('patron');

    return (
        <div className="min-w-0 overflow-hidden rounded-card border border-line bg-surface shadow-[var(--shadow-card-hover)] select-none">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line bg-surface-muted/45 px-3 py-2.5 sm:px-4">
                <div className="flex min-w-0 items-center gap-2">
                    <BrandMark className="size-6 shrink-0" />
                    <span className="truncate font-display text-xs font-semibold sm:text-sm">Aperçu Green</span>
                    <span className="hidden items-center gap-1 rounded-full bg-primary-soft px-2 py-0.5 text-[11px] font-medium text-primary sm:inline-flex">
                        <span aria-hidden="true" className="animate-live-dot size-1.5 rounded-full bg-primary" />
                        Exemple
                    </span>
                </div>

                <div
                    role="tablist"
                    aria-label="Aperçu des écrans"
                    className="flex min-w-0 items-center gap-1 rounded-control bg-surface-muted p-0.5"
                >
                    {tabs.map((tab) => {
                        const selected = active === tab.id;
                        return (
                            <button
                                key={tab.id}
                                type="button"
                                role="tab"
                                aria-selected={selected}
                                onClick={() => setActive(tab.id)}
                                className={cx(
                                    'flex items-center gap-1 rounded-[0.375rem] px-2 py-1 text-xs font-medium whitespace-nowrap transition-colors sm:px-2.5',
                                    selected ? 'bg-surface text-primary shadow-xs' : 'text-ink-muted hover:text-ink',
                                )}
                            >
                                <Icon icon={tab.icon} className="size-3.5 shrink-0" />
                                <span>{tab.label}</span>
                            </button>
                        );
                    })}
                </div>
            </div>

            <div key={active} role="tabpanel" className="animate-panel-in min-w-0">
                {active === 'patron' && <PatronView />}
                {active === 'caisse' && <CaisseView />}
                {active === 'alertes' && <AlertesView />}
            </div>
        </div>
    );
}

function PatronView() {
    return (
        <>
            <div className="grid grid-cols-3 gap-px bg-line">
                <Kpi label="Recettes du jour" value={formatXaf(957_250)} />
                <Kpi label="Services ouverts" value="2 / 3" />
                <Kpi label="Manquant" value={formatXaf(-2_500)} tone="text-danger-ink" />
            </div>

            <div className="flex flex-col gap-3 p-3.5 sm:p-4">
                <div className="flex items-center justify-between gap-2 text-xs text-ink-subtle">
                    <span className="flex min-w-0 items-center gap-1.5 font-medium">
                        <Icon icon={Activity} className="size-3.5 shrink-0 text-primary" />
                        <span className="truncate">Recettes par bar</span>
                    </span>
                    <span className="shrink-0 rounded-full bg-accent-soft px-2 py-0.5 text-[11px] font-medium text-accent-ink">
                        Tous mes bars
                    </span>
                </div>
                {sites.map((site) => (
                    <div key={site.name} className="flex min-w-0 flex-col gap-1.5">
                        <div className="flex items-center justify-between gap-2 text-xs">
                            <span className="truncate font-medium text-ink">{site.name}</span>
                            <span className="shrink-0 font-medium text-ink-muted tabular-nums">
                                {formatXaf(site.revenueXaf)}
                            </span>
                        </div>
                        <div className="h-2 overflow-hidden rounded-full bg-surface-muted">
                            <div
                                className={cx(
                                    'h-full rounded-full transition-[width] duration-300',
                                    site.open ? 'bg-primary' : 'bg-neutral/60',
                                )}
                                style={{ width: `${site.share}%` }}
                            />
                        </div>
                    </div>
                ))}
                <div className="mt-1 flex items-center justify-between gap-2 rounded-control bg-warning-soft px-3 py-2 text-xs text-warning-ink">
                    <span className="flex min-w-0 items-center gap-1.5">
                        <Icon icon={TriangleAlert} className="size-3.5 shrink-0" />
                        <span className="truncate">Bière 65 cl — à recommander</span>
                    </span>
                    <Badge tone="warning">Stock</Badge>
                </div>
            </div>
        </>
    );
}

function CaisseView() {
    const total = sampleTicket.reduce((sum, item) => sum + item.totalXaf, 0);

    return (
        <div className="flex flex-col gap-3 p-3.5 sm:p-4">
            <div className="flex items-center justify-between gap-2">
                <div className="min-w-0">
                    <p className="font-display text-sm font-semibold text-ink">Table 4 · Terrasse</p>
                    <p className="text-xs text-ink-subtle">Ticket n° 014 · Service en cours</p>
                </div>
                <Badge tone="success">Envoyé bar & cuisine</Badge>
            </div>

            <ul className="divide-y divide-line rounded-control border border-line bg-canvas/55 px-3">
                {sampleTicket.map((item) => (
                    <li key={item.name} className="flex items-center justify-between gap-2 py-2.5 text-xs sm:text-sm">
                        <div className="flex min-w-0 items-center gap-2">
                            <span className="font-semibold text-primary tabular-nums">{item.qty}×</span>
                            <span className="truncate font-medium text-ink">{item.name}</span>
                        </div>
                        <div className="flex shrink-0 items-center gap-2">
                            <span className="hidden rounded-full bg-surface px-2 py-0.5 text-[11px] text-ink-muted sm:inline">
                                {item.status}
                            </span>
                            <span className="font-medium text-ink tabular-nums">{formatXaf(item.totalXaf)}</span>
                        </div>
                    </li>
                ))}
            </ul>

            <div className="flex items-center justify-between gap-2 border-t border-line pt-2.5">
                <span className="text-xs font-medium text-ink-muted">Total à encaisser</span>
                <span className="font-display text-lg font-bold text-ink tabular-nums">{formatXaf(total)}</span>
            </div>

            <div className="grid grid-cols-2 gap-1.5 sm:grid-cols-4">
                {['Espèces', 'Airtel Money', 'Moov Money', 'Crédit client'].map((method, idx) => (
                    <span
                        key={method}
                        className={cx(
                            'rounded-control border px-2 py-1.5 text-center text-[11px] font-medium',
                            idx === 1
                                ? 'border-primary bg-primary-soft text-primary'
                                : 'border-line bg-surface text-ink-muted',
                        )}
                    >
                        {method}
                    </span>
                ))}
            </div>
        </div>
    );
}

function AlertesView() {
    return (
        <div className="flex flex-col gap-2.5 p-3.5 sm:p-4">
            <div className="flex items-center justify-between gap-2">
                <p className="font-display text-sm font-semibold text-ink">Historique des actions sensibles</p>
                <span className="inline-flex items-center gap-1 text-xs font-medium text-success-ink">
                    <Icon icon={CheckCircle2} className="size-3.5" />
                    Protégé
                </span>
            </div>
            <ul className="flex flex-col gap-2">
                {sampleAlerts.map((alert) => (
                    <li
                        key={alert.title}
                        className="flex items-start justify-between gap-2 rounded-control border border-line bg-canvas/50 p-2.5"
                    >
                        <div className="flex min-w-0 items-start gap-2.5">
                            <span
                                className={cx(
                                    'mt-0.5 flex size-7 shrink-0 items-center justify-center rounded-full',
                                    alert.tone === 'danger'
                                        ? 'bg-danger-soft text-danger-ink'
                                        : 'bg-warning-soft text-warning-ink',
                                )}
                            >
                                <Icon icon={alert.icon} className="size-3.5" />
                            </span>
                            <div className="min-w-0">
                                <p className="truncate text-xs font-semibold text-ink sm:text-sm">{alert.title}</p>
                                <p className="truncate text-[11px] text-ink-subtle">{alert.place}</p>
                                <p className="text-[11px] text-ink-muted">{alert.detail}</p>
                            </div>
                        </div>
                        {alert.amountXaf !== null && (
                            <span className="shrink-0 text-xs font-semibold text-danger-ink tabular-nums">
                                {formatXaf(alert.amountXaf)}
                            </span>
                        )}
                    </li>
                ))}
            </ul>
        </div>
    );
}

function Kpi({ label, value, tone = 'text-ink' }: { label: string; value: string; tone?: string }) {
    return (
        <div className="flex min-w-0 flex-col gap-0.5 bg-surface px-2.5 py-2.5 sm:gap-1 sm:px-4 sm:py-3">
            <span className="truncate text-[10px] leading-tight text-ink-subtle sm:text-[11px]">{label}</span>
            <span className={cx('truncate font-display text-xs font-bold tabular-nums sm:text-base', tone)}>
                {value}
            </span>
        </div>
    );
}
