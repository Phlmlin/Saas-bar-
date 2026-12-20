import { Head, Link, usePage, usePoll } from '@inertiajs/react';
import {
    ArrowRight,
    BellRing,
    ChartColumn,
    ClipboardList,
    NotebookPen,
    Radio,
    RefreshCw,
    Scale,
    ShieldCheck,
    TrendingDown,
    TrendingUp,
    Wallet,
    Warehouse,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import type { DailyPoint, PaymentBreakdown, TopProduct } from '@/components/dashboard/Charts';
import { MiniTrend, PaymentMixChart, SalesTrendChart, TopProductsChart } from '@/components/dashboard/Charts';
import { Badge } from '@/components/ui/Badge';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { EmptyState } from '@/components/ui/EmptyState';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import PilotageLayout from '@/layouts/PilotageLayout';
import { formatDateTime } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import { realtimeEnabled } from '@/lib/realtime';
import { auditActions } from '@/types/audit';
import { formatDiscrepancy } from '@/types/shifts';

interface Indicators {
    revenue_today_xaf: number;
    discrepancy_today_xaf: number;
    closings_today: number;
    open_orders: number;
    alerts_today: number;
}

interface Alert {
    id: number;
    action: string;
    establishment: string | null;
    user: string | null;
    amount_xaf: number | null;
    reason: string | null;
    created_at: string;
}

interface Overview {
    daily_sales: DailyPoint[];
    payment_today: PaymentBreakdown;
    payment_7d: PaymentBreakdown;
    top_products: TopProduct[];
    low_stock_count: number;
    credit_balance_xaf: number;
    open_shifts: number;
    total_sites: number;
    previous_day_revenue_xaf: number;
}

interface Props {
    indicators: Indicators;
    alerts: Alert[];
    overview: Overview;
}

const POLL_INTERVAL_MS = 30_000;

function variationAgainstYesterday(today: number, yesterday: number): { label: string; positive: boolean } | null {
    if (yesterday <= 0) {
        return null;
    }
    const delta = Math.round(((today - yesterday) / yesterday) * 100);
    return {
        label: `${delta > 0 ? '+' : ''}${delta} % vs hier`,
        positive: delta >= 0,
    };
}

export default function Dashboard({ indicators, alerts, overview }: Props) {
    const { tenant } = usePage().props;
    const site = tenant?.establishments.find((candidate) => candidate.id === tenant.current_establishment_id);

    usePoll(POLL_INTERVAL_MS, { only: ['indicators', 'alerts', 'overview'] }, { autoStart: !realtimeEnabled });

    const revenueTrend = overview.daily_sales.map((point) => ({ value: point.received_xaf }));
    const revenueDelta = variationAgainstYesterday(indicators.revenue_today_xaf, overview.previous_day_revenue_xaf);

    return (
        <>
            <Head title="Espace patron" />
            <PageHeader
                title="Tableau de bord"
                description={site ? site.name : 'Tous mes bars'}
                actions={
                    <span className="inline-flex items-center gap-2 rounded-full border border-line bg-surface px-3 py-1.5 text-xs font-medium text-ink-muted shadow-xs">
                        {realtimeEnabled ? (
                            <>
                                <span aria-hidden="true" className="animate-live-dot size-2 rounded-full bg-success" />
                                <Icon icon={Radio} className="size-3.5 text-success" />
                                Temps réel connecté
                            </>
                        ) : (
                            <>
                                <Icon icon={RefreshCw} className="size-3.5 text-ink-subtle" />
                                Actualisation toutes les 30 s
                            </>
                        )}
                    </span>
                }
            />

            <section
                aria-label="Indicateurs du jour"
                className="animate-panel-in grid gap-4 sm:grid-cols-2 xl:grid-cols-4"
            >
                <Indicator
                    label="Encaissé aujourd'hui"
                    icon={Wallet}
                    hint={
                        overview.open_shifts > 0
                            ? `${overview.open_shifts} / ${overview.total_sites} service${overview.open_shifts > 1 ? 's' : ''} en cours`
                            : 'Espèces, mobile money, carte et remboursements'
                    }
                    badge={
                        revenueDelta && (
                            <span
                                className={cx(
                                    'inline-flex w-fit items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium tabular-nums',
                                    revenueDelta.positive
                                        ? 'bg-success-soft text-success-ink'
                                        : 'bg-danger-soft text-danger-ink',
                                )}
                            >
                                <Icon icon={revenueDelta.positive ? TrendingUp : TrendingDown} className="size-3" />
                                {revenueDelta.label}
                            </span>
                        )
                    }
                    sparkline={<MiniTrend data={revenueTrend} />}
                >
                    {formatXaf(indicators.revenue_today_xaf)}
                </Indicator>

                <Indicator
                    label="Manquant / surplus"
                    icon={Scale}
                    hint={`${indicators.closings_today} fermeture${indicators.closings_today > 1 ? 's' : ''} aujourd'hui`}
                    tone={
                        indicators.closings_today === 0 || indicators.discrepancy_today_xaf === 0
                            ? undefined
                            : indicators.discrepancy_today_xaf < 0
                              ? 'danger'
                              : 'warning'
                    }
                >
                    {indicators.closings_today === 0 ? '—' : formatDiscrepancy(indicators.discrepancy_today_xaf)}
                </Indicator>

                <Indicator label="Commandes en cours" icon={ClipboardList} hint="Tickets non encore encaissés">
                    {indicators.open_orders}
                </Indicator>

                <Indicator
                    label="Alertes du jour"
                    icon={BellRing}
                    hint="Manquants, annulations, stocks, codes refusés"
                    tone={indicators.alerts_today > 0 ? 'warning' : undefined}
                >
                    {indicators.alerts_today}
                </Indicator>
            </section>

            <section aria-label="Raccourcis rapides" className="grid gap-3 md:grid-cols-3">
                <ShortcutCard
                    href="/stock"
                    icon={Warehouse}
                    title="Stocks faibles"
                    detail={
                        overview.low_stock_count > 0
                            ? `${overview.low_stock_count} produit${overview.low_stock_count > 1 ? 's' : ''} à recommander`
                            : 'Aucun produit à recommander'
                    }
                    tone={overview.low_stock_count > 0 ? 'warning' : 'primary'}
                />
                <ShortcutCard
                    href="/customer-tabs"
                    icon={NotebookPen}
                    title="Crédits clients"
                    detail={`Total dû : ${formatXaf(overview.credit_balance_xaf)}`}
                    tone={overview.credit_balance_xaf > 0 ? 'accent' : 'primary'}
                />
                <ShortcutCard
                    href="/reports"
                    icon={ChartColumn}
                    title="Bilans et export CSV"
                    detail="Comparer vos bars · CSV"
                    tone="primary"
                />
            </section>

            <section aria-label="Graphiques d'activité" className="grid gap-5 lg:grid-cols-2">
                <SalesTrendChart data={overview.daily_sales} />
                <PaymentMixChart today={overview.payment_today} week={overview.payment_7d} />
            </section>

            <section
                aria-label="Produits et alertes"
                className="grid items-start gap-5 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]"
            >
                <TopProductsChart products={overview.top_products} />

                <Card className="flex min-w-0 flex-col">
                    <div className="flex flex-wrap items-center justify-between gap-3 border-b border-line px-5 py-4">
                        <div className="flex items-center gap-2">
                            <span
                                aria-hidden="true"
                                className={cx(
                                    'size-2 rounded-full',
                                    realtimeEnabled ? 'animate-live-dot bg-success' : 'bg-accent',
                                )}
                            />
                            <h2 className="text-base font-semibold text-ink">Dernières alertes</h2>
                        </div>
                        <Link href="/audit-logs" className="text-sm font-medium text-primary hover:underline">
                            Historique complet
                        </Link>
                    </div>
                    {alerts.length === 0 ? (
                        <div className="p-5">
                            <EmptyState icon={ShieldCheck} title="Aucune alerte">
                                Les manquants ou surplus, annulations répétées, stocks faibles et codes secrets refusés
                                s'afficheront ici dès qu'ils se produisent.
                            </EmptyState>
                        </div>
                    ) : (
                        <ul className="divide-y divide-line">
                            {alerts.map((alert) => {
                                const action = auditActions[alert.action] ?? { label: alert.action, tone: 'neutral' };
                                return (
                                    <li
                                        key={alert.id}
                                        className="flex flex-wrap items-start justify-between gap-3 px-5 py-3.5 transition-colors hover:bg-canvas/55"
                                    >
                                        <div className="flex min-w-0 flex-col gap-1">
                                            <span className="flex flex-wrap items-center gap-2">
                                                <Badge tone={action.tone}>{action.label}</Badge>
                                                <span className="text-sm text-ink-muted">
                                                    {[alert.establishment, alert.user].filter(Boolean).join(' · ')}
                                                </span>
                                            </span>
                                            {alert.reason && <p className="text-sm text-ink">{alertReason(alert)}</p>}
                                        </div>
                                        <div className="flex shrink-0 flex-col items-end gap-1 text-sm">
                                            {alert.amount_xaf !== null && (
                                                <span
                                                    className={cx(
                                                        'font-semibold tabular-nums',
                                                        alert.action === 'shift.discrepancy' && alert.amount_xaf < 0
                                                            ? 'text-danger-ink'
                                                            : 'text-ink',
                                                    )}
                                                >
                                                    {alert.action === 'shift.discrepancy'
                                                        ? formatDiscrepancy(alert.amount_xaf)
                                                        : formatXaf(alert.amount_xaf)}
                                                </span>
                                            )}
                                            <span className="text-xs text-ink-subtle tabular-nums">
                                                {formatDateTime(alert.created_at)}
                                            </span>
                                        </div>
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                </Card>
            </section>
        </>
    );
}

function alertReason(alert: Alert): string | null {
    if (alert.action === 'pin.refused' && alert.reason) {
        return `Tentative : ${(auditActions[alert.reason]?.label ?? alert.reason).toLowerCase()}`;
    }
    return alert.reason;
}

function Indicator({
    label,
    icon,
    hint,
    tone,
    badge,
    sparkline,
    children,
}: {
    label: string;
    icon: LucideIcon;
    hint: string;
    tone?: 'danger' | 'warning';
    badge?: ReactNode;
    sparkline?: ReactNode;
    children: ReactNode;
}) {
    return (
        <Card className="card-lift flex min-w-0 flex-col gap-3 p-5">
            <div className="flex items-start justify-between gap-2">
                <p className="text-sm leading-snug font-medium text-ink-muted">{label}</p>
                <span
                    className={cx(
                        'flex size-8 shrink-0 items-center justify-center rounded-control',
                        tone === 'danger'
                            ? 'bg-danger-soft text-danger-ink'
                            : tone === 'warning'
                              ? 'bg-warning-soft text-warning-ink'
                              : 'bg-primary-soft text-primary',
                    )}
                >
                    <Icon icon={icon} className="size-4" />
                </span>
            </div>
            <div className="flex flex-wrap items-end justify-between gap-2">
                <p
                    className={cx(
                        'font-display text-2xl font-bold tracking-tight whitespace-nowrap tabular-nums',
                        tone === 'danger' ? 'text-danger-ink' : tone === 'warning' ? 'text-warning-ink' : 'text-ink',
                    )}
                >
                    {children}
                </p>
                {sparkline}
            </div>
            <div className="flex flex-wrap items-center justify-between gap-2">
                <p className="text-xs text-ink-subtle">{hint}</p>
                {badge}
            </div>
        </Card>
    );
}

function ShortcutCard({
    href,
    icon,
    title,
    detail,
    tone,
}: {
    href: string;
    icon: LucideIcon;
    title: string;
    detail: string;
    tone: 'primary' | 'warning' | 'accent';
}) {
    return (
        <Link href={href} className="group block min-w-0">
            <Card className="card-lift flex items-center justify-between gap-3 p-4">
                <div className="flex min-w-0 items-center gap-3">
                    <span
                        className={cx(
                            'flex size-10 shrink-0 items-center justify-center rounded-control',
                            tone === 'warning'
                                ? 'bg-warning-soft text-warning-ink'
                                : tone === 'accent'
                                  ? 'bg-accent-soft text-accent-ink'
                                  : 'bg-primary-soft text-primary',
                        )}
                    >
                        <Icon icon={icon} className="size-5" />
                    </span>
                    <div className="min-w-0">
                        <p className="truncate font-display text-sm font-semibold text-ink">{title}</p>
                        <p className="truncate text-xs text-ink-muted tabular-nums">{detail}</p>
                    </div>
                </div>
                <Icon
                    icon={ArrowRight}
                    className="size-4 shrink-0 text-ink-subtle transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-primary"
                />
            </Card>
        </Link>
    );
}

Dashboard.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
