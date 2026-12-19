import { Activity, Building2, TriangleAlert } from 'lucide-react';

import { Badge } from '@/components/ui/Badge';
import { BrandMark } from '@/components/ui/BrandMark';
import { Icon } from '@/components/ui/Icon';
import { formatXaf } from '@/lib/format';

const sites = [
    { name: 'Le Maquis du Port', revenueXaf: 486_500, share: 100, open: true },
    { name: 'Bar La Terrasse', revenueXaf: 312_000, share: 64, open: true },
    { name: 'Chez Mama Nzé', revenueXaf: 158_750, share: 33, open: false },
];

/**
 * A drawn, static stand-in for the owner's dashboard: the page ships no screenshot, and the
 * figures are sample data.
 */
export function DashboardPreview() {
    return (
        <div aria-hidden="true" className="rounded-card border border-line bg-surface shadow-sm select-none">
            <div className="flex items-center justify-between gap-3 border-b border-line px-4 py-3">
                <div className="flex items-center gap-2">
                    <BrandMark className="size-6" />
                    <span className="text-sm font-semibold whitespace-nowrap">Tableau de bord</span>
                </div>
                <span className="flex min-w-0 items-center gap-1.5 rounded-control border border-line px-2 py-1 text-xs whitespace-nowrap text-ink-muted">
                    <Icon icon={Building2} className="size-3.5" />
                    Tous mes établissements
                </span>
            </div>

            <div className="grid grid-cols-3 gap-px bg-line">
                <Kpi label="Ventes du jour" value={formatXaf(957_250)} />
                <Kpi label="Caisses ouvertes" value="2 / 3" />
                <Kpi label="Écart de clôture" value={formatXaf(-2_500)} tone="text-danger-ink" />
            </div>

            <div className="flex flex-col gap-3 p-4">
                <p className="flex items-center gap-1.5 text-xs font-medium text-ink-subtle">
                    <Icon icon={Activity} className="size-3.5" />
                    Ventes par établissement, en direct
                </p>
                {sites.map((site) => (
                    <div key={site.name} className="flex flex-col gap-1.5">
                        <div className="flex items-center justify-between gap-2 text-xs">
                            <span className="truncate font-medium">{site.name}</span>
                            <span className="tabular-nums text-ink-muted">{formatXaf(site.revenueXaf)}</span>
                        </div>
                        <div className="h-1.5 rounded-full bg-surface-muted">
                            <div
                                className={
                                    site.open ? 'h-full rounded-full bg-primary' : 'h-full rounded-full bg-neutral'
                                }
                                style={{ width: `${site.share}%` }}
                            />
                        </div>
                    </div>
                ))}
                <div className="mt-1 flex items-center justify-between gap-2 rounded-control bg-warning-soft px-3 py-2 text-xs text-warning-ink">
                    <span className="flex items-center gap-1.5">
                        <Icon icon={TriangleAlert} className="size-3.5" />
                        Bière 65 cl sous le seuil
                    </span>
                    <Badge tone="warning">Stock</Badge>
                </div>
            </div>
        </div>
    );
}

function Kpi({ label, value, tone = 'text-ink' }: { label: string; value: string; tone?: string }) {
    return (
        <div className="flex flex-col gap-1 bg-surface px-3 py-3 sm:px-4">
            <span className="text-[11px] leading-tight text-ink-subtle">{label}</span>
            <span className={`text-sm font-semibold tabular-nums sm:text-base ${tone}`}>{value}</span>
        </div>
    );
}
