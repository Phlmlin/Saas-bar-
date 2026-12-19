import { Head, Link, usePage, usePoll } from '@inertiajs/react';
import { BellRing, ClipboardList, Radio, RefreshCw, Scale, ShieldCheck, Wallet } from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';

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

interface Props {
    indicators: Indicators;
    alerts: Alert[];
}

const POLL_INTERVAL_MS = 30_000;

export default function Dashboard({ indicators, alerts }: Props) {
    const { tenant } = usePage().props;
    const site = tenant?.establishments.find((site) => site.id === tenant.current_establishment_id);

    usePoll(POLL_INTERVAL_MS, { only: ['indicators', 'alerts'] }, { autoStart: !realtimeEnabled });

    return (
        <>
            <Head title="Tableau de bord" />
            <PageHeader
                title="Tableau de bord"
                description={site ? site.name : 'Tous mes établissements'}
                actions={
                    <span className="flex items-center gap-1.5 text-sm text-ink-muted">
                        <Icon icon={realtimeEnabled ? Radio : RefreshCw} />
                        {realtimeEnabled ? 'Temps réel' : 'Actualisation toutes les 30 s'}
                    </span>
                }
            />

            <section aria-label="Indicateurs du jour" className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                <Indicator
                    label="Encaissé aujourd'hui"
                    icon={Wallet}
                    hint="Espèces, mobile money, carte et remboursements d'ardoise"
                >
                    {formatXaf(indicators.revenue_today_xaf)}
                </Indicator>
                <Indicator
                    label="Écarts de caisse du jour"
                    icon={Scale}
                    hint={`${indicators.closings_today} clôture${indicators.closings_today > 1 ? 's' : ''} aujourd'hui`}
                    tone={indicators.discrepancy_today_xaf === 0 ? undefined : 'danger'}
                >
                    {indicators.closings_today === 0 ? '—' : formatDiscrepancy(indicators.discrepancy_today_xaf)}
                </Indicator>
                <Indicator label="Commandes en cours" icon={ClipboardList} hint="Non encaissées">
                    {indicators.open_orders}
                </Indicator>
                <Indicator
                    label="Alertes du jour"
                    icon={BellRing}
                    hint="Écarts, annulations, stocks, PIN, ardoises"
                    tone={indicators.alerts_today > 0 ? 'warning' : undefined}
                >
                    {indicators.alerts_today}
                </Indicator>
            </section>

            <Card className="flex flex-col">
                <div className="flex items-center justify-between gap-3 border-b border-line px-5 py-4">
                    <h2 className="text-base font-semibold">Dernières alertes</h2>
                    <Link href="/audit-logs" className="text-sm font-medium text-primary hover:underline">
                        Journal complet
                    </Link>
                </div>
                {alerts.length === 0 ? (
                    <EmptyState icon={ShieldCheck} title="Aucune alerte">
                        Les écarts de caisse, annulations répétées, stocks critiques et codes PIN refusés s'afficheront
                        ici dès qu'ils se produisent.
                    </EmptyState>
                ) : (
                    <ul className="divide-y divide-line">
                        {alerts.map((alert) => {
                            const action = auditActions[alert.action] ?? { label: alert.action, tone: 'neutral' };
                            return (
                                <li
                                    key={alert.id}
                                    className="flex flex-wrap items-start justify-between gap-3 px-5 py-3"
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
                                    <div className="flex flex-col items-end gap-1 text-sm">
                                        {alert.amount_xaf !== null && (
                                            <span className="font-medium tabular-nums">
                                                {alert.action === 'shift.discrepancy'
                                                    ? formatDiscrepancy(alert.amount_xaf)
                                                    : formatXaf(alert.amount_xaf)}
                                            </span>
                                        )}
                                        <span className="text-ink-subtle tabular-nums">
                                            {formatDateTime(alert.created_at)}
                                        </span>
                                    </div>
                                </li>
                            );
                        })}
                    </ul>
                )}
            </Card>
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
    children,
}: {
    label: string;
    icon: LucideIcon;
    hint: string;
    tone?: 'danger' | 'warning';
    children: ReactNode;
}) {
    return (
        <Card className="flex flex-col gap-3 p-5">
            <div className="flex items-center justify-between">
                <p className="text-sm font-medium text-ink-muted">{label}</p>
                <Icon icon={icon} className="size-4 text-ink-subtle" />
            </div>
            <p
                className={cx(
                    'text-2xl font-semibold tabular-nums',
                    tone === 'danger' ? 'text-danger-ink' : tone === 'warning' ? 'text-warning-ink' : 'text-ink',
                )}
            >
                {children}
            </p>
            <p className="text-xs text-ink-subtle">{hint}</p>
        </Card>
    );
}

Dashboard.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
