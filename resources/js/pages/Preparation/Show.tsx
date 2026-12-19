import { Head, Link, router, usePoll } from '@inertiajs/react';
import { ChefHat, Clock, CookingPot, Martini, Radio, RefreshCw } from 'lucide-react';
import type { ReactNode } from 'react';
import { useEffect, useState } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { EmptyState } from '@/components/ui/EmptyState';
import { Icon } from '@/components/ui/Icon';
import TerrainLayout from '@/layouts/TerrainLayout';
import { realtimeEnabled } from '@/lib/realtime';
import { prepStatuses } from '@/types/pos';
import type { PrepTicket, Station } from '@/types/preparation';
import { stationLabels } from '@/types/preparation';

interface Props {
    establishment_id: number;
    establishment_name: string;
    station: Station;
    /** The screens this user may open: one for the bar or kitchen staff, both for the manager. */
    stations: Station[];
    tickets: PrepTicket[];
}

const POLL_INTERVAL_MS = 15_000;
const LATE_AFTER_MIN = 10;
const OVERDUE_AFTER_MIN = 20;

const nextAction: Record<PrepTicket['status'], string> = {
    pending: 'Commencer la préparation',
    preparing: 'Marquer prêt',
    ready: 'Marquer servi',
};

export default function PreparationShow({ station, stations, tickets }: Props) {
    const now = useNow();

    // Without Reverb, the screen still follows the service by asking for its cards regularly.
    usePoll(POLL_INTERVAL_MS, { only: ['tickets'] }, { autoStart: !realtimeEnabled });

    return (
        <>
            <Head title={`Écran ${stationLabels[station].toLowerCase()}`} />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <h1 className="flex items-center gap-2 text-lg font-semibold">
                    <Icon icon={station === 'bar' ? Martini : ChefHat} className="size-5 text-ink-subtle" />
                    Écran {stationLabels[station].toLowerCase()}
                </h1>
                <div className="flex flex-wrap items-center gap-4">
                    <span className="flex items-center gap-1.5 text-sm text-ink-muted">
                        <Icon icon={realtimeEnabled ? Radio : RefreshCw} />
                        {realtimeEnabled ? 'Temps réel' : 'Actualisation toutes les 15 s'}
                    </span>
                    {stations.length > 1 && (
                        <nav aria-label="Poste" className="flex rounded-control border border-line-strong p-0.5">
                            {stations.map((choice) => (
                                <Link
                                    key={choice}
                                    href={`/preparation?station=${choice}`}
                                    aria-current={choice === station ? 'page' : undefined}
                                    className={cx(
                                        'rounded-control px-4 py-2 text-sm font-medium',
                                        choice === station
                                            ? 'bg-primary text-primary-ink'
                                            : 'text-ink-muted hover:text-ink',
                                    )}
                                >
                                    {stationLabels[choice]}
                                </Link>
                            ))}
                        </nav>
                    )}
                </div>
            </div>

            {tickets.length === 0 ? (
                <Card className="flex flex-1 items-center justify-center">
                    <EmptyState icon={CookingPot} title="Aucune commande en attente">
                        Les tournées envoyées depuis la caisse apparaîtront ici, de la plus ancienne à la plus récente.
                    </EmptyState>
                </Card>
            ) : (
                <ul className="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                    {tickets.map((ticket) => (
                        <li key={ticket.order_id}>
                            <TicketCard ticket={ticket} station={station} now={now} />
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

const cardStyles: Record<PrepTicket['status'], string> = {
    pending: 'border-line-strong',
    preparing: 'border-warning/60',
    ready: 'border-success/60',
};

/** The whole card is one button: a tap moves its lines to the next step. */
function TicketCard({ ticket, station, now }: { ticket: PrepTicket; station: Station; now: number }) {
    const [sending, setSending] = useState(false);
    const minutes = Math.max(0, Math.floor((now - Date.parse(ticket.since)) / 60_000));
    const seconds = Math.max(0, Math.floor((now - Date.parse(ticket.since)) / 1000) % 60);
    const timerTone =
        minutes >= OVERDUE_AFTER_MIN
            ? 'bg-danger-soft text-danger-ink'
            : minutes >= LATE_AFTER_MIN
              ? 'bg-warning-soft text-warning-ink'
              : 'bg-neutral-soft text-neutral-ink';

    function advance() {
        router.post(
            `/orders/${ticket.order_id}/preparation`,
            { station, from: ticket.status },
            {
                preserveScroll: true,
                onStart: () => setSending(true),
                onFinish: () => setSending(false),
            },
        );
    }

    return (
        <button
            type="button"
            onClick={advance}
            disabled={sending}
            className={cx(
                'flex h-full w-full flex-col gap-3 rounded-card border-2 bg-surface p-4 text-left transition',
                'hover:brightness-125 disabled:opacity-60',
                cardStyles[ticket.status],
            )}
        >
            <span className="flex items-start justify-between gap-3">
                <span className="flex flex-col">
                    <span className="text-lg font-semibold tabular-nums">n° {ticket.order_number}</span>
                    <span className="text-sm text-ink-muted">{ticket.table ?? 'Comptoir'}</span>
                </span>
                <span
                    className={cx(
                        'inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-base font-semibold tabular-nums',
                        timerTone,
                    )}
                    aria-label={`Depuis ${minutes} minutes`}
                >
                    <Icon icon={Clock} />
                    {String(minutes).padStart(2, '0')}:{String(seconds).padStart(2, '0')}
                </span>
            </span>
            <Badge tone={prepStatuses[ticket.status].tone}>{prepStatuses[ticket.status].label}</Badge>
            <ul className="flex flex-1 flex-col gap-1.5">
                {ticket.lines.map((line) => (
                    <li key={line.id} className="flex items-center justify-between gap-2 text-base">
                        <span className={cx(line.prep_status !== ticket.status && 'text-ink-subtle')}>
                            <span className="font-semibold tabular-nums">{line.quantity} ×</span> {line.name}
                        </span>
                        {line.prep_status !== ticket.status && (
                            <Badge tone={prepStatuses[line.prep_status].tone}>
                                {prepStatuses[line.prep_status].label}
                            </Badge>
                        )}
                    </li>
                ))}
            </ul>
            <span className="rounded-control bg-surface-muted px-3 py-2 text-center text-sm font-medium">
                {nextAction[ticket.status]}
            </span>
        </button>
    );
}

function useNow(): number {
    const [now, setNow] = useState(() => Date.now());

    useEffect(() => {
        const timer = window.setInterval(() => setNow(Date.now()), 1000);
        return () => window.clearInterval(timer);
    }, []);

    return now;
}

PreparationShow.layout = (page: ReactNode) => <TerrainLayout>{page}</TerrainLayout>;
