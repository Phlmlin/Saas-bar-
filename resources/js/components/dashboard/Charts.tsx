import { BarChart3, PieChart as PieChartIcon, TrendingUp } from 'lucide-react';
import { useState } from 'react';
import {
    Area,
    AreaChart,
    Bar,
    BarChart,
    CartesianGrid,
    Cell,
    Pie,
    PieChart,
    ResponsiveContainer,
    Tooltip,
    XAxis,
    YAxis,
} from 'recharts';

import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { EmptyState } from '@/components/ui/EmptyState';
import { formatXaf } from '@/lib/format';

export interface DailyPoint {
    day: string;
    label: string;
    sales_xaf: number;
    received_xaf: number;
    tickets: number;
}

export interface PaymentBreakdown {
    cash_xaf: number;
    airtel_money_xaf: number;
    moov_money_xaf: number;
    card_xaf: number;
    tab_xaf: number;
    repayments_xaf: number;
}

export interface TopProduct {
    name: string;
    quantity: number;
    revenue_xaf: number;
}

const CHART_COLORS = {
    emerald: '#0F5132',
    amber: '#D97706',
    teal: '#0F766E',
    stone: '#57534E',
    brick: '#B91C1C',
    grid: '#E5DFD2',
    axis: '#78716C',
};

function compactXaf(value: number): string {
    if (value >= 1_000_000) {
        return `${(value / 1_000_000).toFixed(1).replace('.', ',')} M`;
    }
    if (value >= 1_000) {
        return `${Math.round(value / 1_000)} k`;
    }
    return String(value);
}

/** Tiny inline sparkline for a KPI card when real 7-day data exists. */
export function MiniTrend({ data, stroke = CHART_COLORS.emerald }: { data: { value: number }[]; stroke?: string }) {
    if (data.length < 2 || data.every((point) => point.value === 0)) {
        return null;
    }

    return (
        <div className="h-9 w-20 shrink-0" aria-hidden="true">
            <ResponsiveContainer width="100%" height="100%">
                <AreaChart data={data} margin={{ top: 2, right: 2, left: 2, bottom: 2 }}>
                    <Area
                        type="monotone"
                        dataKey="value"
                        stroke={stroke}
                        strokeWidth={2}
                        fill={stroke}
                        fillOpacity={0.14}
                        isAnimationActive={false}
                    />
                </AreaChart>
            </ResponsiveContainer>
        </div>
    );
}

export function SalesTrendChart({ data }: { data: DailyPoint[] }) {
    const hasData = data.some((point) => point.sales_xaf > 0 || point.received_xaf > 0);

    return (
        <Card className="flex min-w-0 flex-col">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line px-5 py-4">
                <div>
                    <h2 className="text-base font-semibold text-ink">Évolution sur 7 jours</h2>
                    <p className="text-xs text-ink-subtle">Ventes totales (crédits compris) et sommes encaissées</p>
                </div>
                <div className="flex items-center gap-3 text-xs text-ink-muted">
                    <span className="inline-flex items-center gap-1.5">
                        <span aria-hidden="true" className="size-2 rounded-full bg-primary" />
                        Encaissé
                    </span>
                    <span className="inline-flex items-center gap-1.5">
                        <span aria-hidden="true" className="size-2 rounded-full bg-accent" />
                        Ventes
                    </span>
                </div>
            </div>

            {!hasData ? (
                <div className="p-6">
                    <EmptyState icon={TrendingUp} title="Aucune vente sur les 7 derniers jours">
                        La courbe se remplira automatiquement dès les premiers encaissements ou crédits enregistrés.
                    </EmptyState>
                </div>
            ) : (
                <div className="h-64 w-full min-w-0 px-2 pt-4 pb-3 sm:px-4">
                    <ResponsiveContainer width="100%" height="100%">
                        <AreaChart data={data} margin={{ top: 8, right: 12, left: 0, bottom: 0 }}>
                            <defs>
                                <linearGradient id="greenReceived" x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="0%" stopColor={CHART_COLORS.emerald} stopOpacity={0.22} />
                                    <stop offset="100%" stopColor={CHART_COLORS.emerald} stopOpacity={0.02} />
                                </linearGradient>
                                <linearGradient id="greenSales" x1="0" y1="0" x2="0" y2="1">
                                    <stop offset="0%" stopColor={CHART_COLORS.amber} stopOpacity={0.18} />
                                    <stop offset="100%" stopColor={CHART_COLORS.amber} stopOpacity={0.02} />
                                </linearGradient>
                            </defs>
                            <CartesianGrid stroke={CHART_COLORS.grid} strokeDasharray="3 3" vertical={false} />
                            <XAxis
                                dataKey="label"
                                tick={{ fill: CHART_COLORS.axis, fontSize: 12 }}
                                axisLine={false}
                                tickLine={false}
                            />
                            <YAxis
                                tickFormatter={compactXaf}
                                tick={{ fill: CHART_COLORS.axis, fontSize: 12 }}
                                axisLine={false}
                                tickLine={false}
                                width={48}
                            />
                            <Tooltip
                                contentStyle={{
                                    backgroundColor: '#FFFFFF',
                                    borderColor: '#E5DFD2',
                                    borderRadius: '0.75rem',
                                    fontSize: '12px',
                                    boxShadow: '0 8px 24px -10px rgba(28, 25, 23, 0.16)',
                                }}
                                formatter={(value, name) => [
                                    formatXaf(Number(value ?? 0)),
                                    name === 'received_xaf' ? 'Encaissé' : 'Ventes',
                                ]}
                                labelFormatter={(label) =>
                                    typeof label === 'string' || typeof label === 'number' ? `Journée du ${label}` : ''
                                }
                            />
                            <Area
                                type="monotone"
                                dataKey="sales_xaf"
                                stroke={CHART_COLORS.amber}
                                strokeWidth={2}
                                fill="url(#greenSales)"
                                activeDot={{ r: 4 }}
                            />
                            <Area
                                type="monotone"
                                dataKey="received_xaf"
                                stroke={CHART_COLORS.emerald}
                                strokeWidth={2.5}
                                fill="url(#greenReceived)"
                                activeDot={{ r: 5 }}
                            />
                        </AreaChart>
                    </ResponsiveContainer>
                </div>
            )}
        </Card>
    );
}

export function PaymentMixChart({ today, week }: { today: PaymentBreakdown; week: PaymentBreakdown }) {
    const [period, setPeriod] = useState<'today' | '7d'>('7d');
    const source = period === 'today' ? today : week;

    const slices = [
        { name: 'Espèces', value: source.cash_xaf, color: CHART_COLORS.emerald },
        { name: 'Airtel Money', value: source.airtel_money_xaf, color: CHART_COLORS.amber },
        { name: 'Moov Money', value: source.moov_money_xaf, color: CHART_COLORS.teal },
        { name: 'Carte', value: source.card_xaf, color: CHART_COLORS.stone },
        { name: 'Crédits clients', value: source.tab_xaf, color: CHART_COLORS.brick },
    ];
    const nonZero = slices.filter((slice) => slice.value > 0);
    const total = nonZero.reduce((sum, slice) => sum + slice.value, 0);

    return (
        <Card className="flex min-w-0 flex-col">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-line px-5 py-4">
                <div>
                    <h2 className="text-base font-semibold text-ink">Moyens de paiement</h2>
                    <p className="text-xs text-ink-subtle">Espèces, Airtel Money, Moov Money et crédits</p>
                </div>
                <div className="flex rounded-control bg-surface-muted p-0.5 text-xs font-medium">
                    <button
                        type="button"
                        onClick={() => setPeriod('today')}
                        className={cx(
                            'rounded-[0.375rem] px-2.5 py-1 transition-colors',
                            period === 'today' ? 'bg-surface text-primary shadow-xs' : 'text-ink-muted hover:text-ink',
                        )}
                    >
                        Aujourd'hui
                    </button>
                    <button
                        type="button"
                        onClick={() => setPeriod('7d')}
                        className={cx(
                            'rounded-[0.375rem] px-2.5 py-1 transition-colors',
                            period === '7d' ? 'bg-surface text-primary shadow-xs' : 'text-ink-muted hover:text-ink',
                        )}
                    >
                        7 jours
                    </button>
                </div>
            </div>

            {total === 0 ? (
                <div className="p-6">
                    <EmptyState icon={PieChartIcon} title="Aucun paiement sur cette période">
                        La répartition s'affiche dès qu'un règlement ou un crédit client est enregistré.
                    </EmptyState>
                </div>
            ) : (
                <div className="grid items-center gap-4 p-5 sm:grid-cols-[10rem_1fr] lg:grid-cols-1 2xl:grid-cols-[10rem_1fr]">
                    <div className="mx-auto h-40 w-40 min-w-0">
                        <ResponsiveContainer width="100%" height="100%">
                            <PieChart>
                                <Pie
                                    data={nonZero}
                                    dataKey="value"
                                    nameKey="name"
                                    innerRadius={40}
                                    outerRadius={64}
                                    paddingAngle={2}
                                    stroke="none"
                                >
                                    {nonZero.map((entry) => (
                                        <Cell key={entry.name} fill={entry.color} />
                                    ))}
                                </Pie>
                                <Tooltip
                                    contentStyle={{
                                        backgroundColor: '#FFFFFF',
                                        borderColor: '#E5DFD2',
                                        borderRadius: '0.75rem',
                                        fontSize: '12px',
                                    }}
                                    formatter={(value) => formatXaf(Number(value ?? 0))}
                                />
                            </PieChart>
                        </ResponsiveContainer>
                    </div>

                    <ul className="flex min-w-0 flex-col gap-2.5">
                        {slices.map((slice) => {
                            const percent = total > 0 ? Math.round((slice.value / total) * 100) : 0;
                            return (
                                <li key={slice.name} className="flex items-center justify-between gap-3 text-sm">
                                    <span className="flex min-w-0 items-center gap-2 text-ink">
                                        <span
                                            aria-hidden="true"
                                            className="size-2.5 shrink-0 rounded-full"
                                            style={{ backgroundColor: slice.color }}
                                        />
                                        <span className="truncate">{slice.name}</span>
                                    </span>
                                    <span className="shrink-0 font-medium text-ink tabular-nums">
                                        {formatXaf(slice.value)}{' '}
                                        <span className="text-xs font-normal text-ink-subtle">({percent} %)</span>
                                    </span>
                                </li>
                            );
                        })}
                    </ul>
                </div>
            )}
        </Card>
    );
}

export function TopProductsChart({ products }: { products: TopProduct[] }) {
    return (
        <Card className="flex min-w-0 flex-col">
            <div className="border-b border-line px-5 py-4">
                <h2 className="text-base font-semibold text-ink">Meilleurs produits (7 jours)</h2>
                <p className="text-xs text-ink-subtle">Classement réel par recettes, hors articles annulés</p>
            </div>

            {products.length === 0 ? (
                <div className="p-6">
                    <EmptyState icon={BarChart3} title="Aucune vente enregistrée">
                        Les boissons et plats les plus vendus apparaîtront ici automatiquement.
                    </EmptyState>
                </div>
            ) : (
                <div className="h-60 w-full min-w-0 px-2 pt-4 pb-3 sm:px-4">
                    <ResponsiveContainer width="100%" height="100%">
                        <BarChart data={products} layout="vertical" margin={{ top: 4, right: 16, left: 4, bottom: 4 }}>
                            <CartesianGrid stroke={CHART_COLORS.grid} strokeDasharray="3 3" horizontal={false} />
                            <XAxis
                                type="number"
                                tickFormatter={compactXaf}
                                tick={{ fill: CHART_COLORS.axis, fontSize: 11 }}
                                axisLine={false}
                                tickLine={false}
                            />
                            <YAxis
                                type="category"
                                dataKey="name"
                                width={118}
                                tick={{ fill: '#1C1917', fontSize: 12 }}
                                axisLine={false}
                                tickLine={false}
                            />
                            <Tooltip
                                contentStyle={{
                                    backgroundColor: '#FFFFFF',
                                    borderColor: '#E5DFD2',
                                    borderRadius: '0.75rem',
                                    fontSize: '12px',
                                }}
                                formatter={(value, _name, item) => {
                                    const qty = Number(
                                        (item as { payload?: { quantity?: number } })?.payload?.quantity ?? 0,
                                    );
                                    return [
                                        `${formatXaf(Number(value ?? 0))} · ${qty} vendu${qty > 1 ? 's' : ''}`,
                                        'Recettes',
                                    ];
                                }}
                            />
                            <Bar dataKey="revenue_xaf" radius={[0, 6, 6, 0]} maxBarSize={24}>
                                {products.map((product, index) => (
                                    <Cell
                                        key={product.name}
                                        fill={
                                            index === 0
                                                ? CHART_COLORS.emerald
                                                : index === 1
                                                  ? CHART_COLORS.amber
                                                  : '#2D6A4F'
                                        }
                                    />
                                ))}
                            </Bar>
                        </BarChart>
                    </ResponsiveContainer>
                </div>
            )}
        </Card>
    );
}
