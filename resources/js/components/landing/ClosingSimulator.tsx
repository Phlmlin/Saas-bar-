import { CheckCircle2, EyeOff, RotateCcw, ShieldAlert, TrendingUp } from 'lucide-react';
import { useState } from 'react';
import type { FormEvent } from 'react';

import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { Icon } from '@/components/ui/Icon';
import { formatXaf } from '@/lib/format';

const STARTING_FLOAT_XAF = 25_000;
const CASH_SALES_XAF = 162_500;
const EXPECTED_CASH_XAF = STARTING_FLOAT_XAF + CASH_SALES_XAF;

const PRESETS = [185_000, 187_500, 190_000];

/**
 * Small interactive demo showing how blind closing (« comptage libre à la fermeture ») works:
 * the expected amount stays hidden until the visitor submits their count.
 */
export function ClosingSimulator() {
    const [rawInput, setRawInput] = useState('185000');
    const [submittedCount, setSubmittedCount] = useState<number | null>(null);

    const parsed = Number(rawInput.replace(/[^\d]/g, ''));
    const valid = rawInput.trim() !== '' && Number.isFinite(parsed) && parsed >= 0;

    function handleSubmit(event: FormEvent) {
        event.preventDefault();
        if (!valid) {
            return;
        }
        setSubmittedCount(Math.trunc(parsed));
    }

    const difference = submittedCount === null ? 0 : submittedCount - EXPECTED_CASH_XAF;

    return (
        <div className="grid items-stretch gap-6 lg:grid-cols-2">
            <Card className="flex flex-col justify-between gap-5 p-6">
                <div className="flex flex-col gap-3">
                    <span className="inline-flex w-fit items-center gap-1.5 rounded-full bg-accent-soft px-3 py-1 text-xs font-medium text-accent-ink">
                        <Icon icon={EyeOff} className="size-3.5" />
                        Simulation interactive
                    </span>
                    <h3 className="text-xl font-semibold text-ink">
                        Essayez le comptage libre avant de fermer la caisse
                    </h3>
                    <p className="text-sm leading-relaxed text-ink-muted">
                        Le caissier saisit ce qu’il compte réellement en billets, sans voir le montant attendu. Cliquez
                        sur « Valider le comptage » pour voir ce que le patron reçoit aussitôt.
                    </p>
                </div>

                <form onSubmit={handleSubmit} className="flex flex-col gap-4">
                    <label className="flex flex-col gap-1.5 text-sm font-medium text-ink">
                        Billets comptés en espèces (FCFA)
                        <input
                            type="number"
                            inputMode="numeric"
                            min={0}
                            step={500}
                            required
                            value={rawInput}
                            onChange={(event) => setRawInput(event.target.value)}
                            className="h-11 rounded-control border border-line-strong bg-canvas px-3.5 text-base font-medium text-ink tabular-nums focus:border-primary focus:bg-surface focus:ring-2 focus:ring-primary/20 focus:outline-none"
                        />
                    </label>

                    <div className="flex flex-wrap gap-2">
                        {PRESETS.map((amount) => (
                            <button
                                key={amount}
                                type="button"
                                onClick={() => {
                                    setRawInput(String(amount));
                                    setSubmittedCount(null);
                                }}
                                className={cx(
                                    'rounded-full border px-3 py-1 text-xs font-medium tabular-nums transition-colors',
                                    parsed === amount
                                        ? 'border-primary bg-primary-soft text-primary'
                                        : 'border-line bg-canvas text-ink-muted hover:border-line-strong hover:text-ink',
                                )}
                            >
                                {formatXaf(amount)}
                            </button>
                        ))}
                    </div>

                    <div className="flex flex-wrap items-center gap-3 pt-1">
                        <Button type="submit" disabled={!valid}>
                            Valider le comptage
                        </Button>
                        {submittedCount !== null && (
                            <Button
                                type="button"
                                variant="ghost"
                                icon={RotateCcw}
                                onClick={() => setSubmittedCount(null)}
                            >
                                Recommencer
                            </Button>
                        )}
                    </div>
                </form>
            </Card>

            <Card className="flex flex-col justify-center p-6">
                {submittedCount === null ? (
                    <div className="flex flex-col items-start gap-4">
                        <span className="flex size-12 items-center justify-center rounded-full bg-surface-muted text-ink-subtle">
                            <Icon icon={EyeOff} className="size-6" />
                        </span>
                        <div className="flex flex-col gap-1.5">
                            <p className="font-display text-lg font-semibold text-ink">
                                Montant attendu masqué pendant le comptage
                            </p>
                            <p className="text-sm text-ink-muted">
                                Tant que le caissier n’a pas validé sa saisie, impossible d’ajuster le montant pour
                                cacher un billet manquant.
                            </p>
                        </div>
                        <dl className="grid w-full grid-cols-2 gap-3 rounded-control border border-dashed border-line-strong bg-canvas/70 p-4 text-xs">
                            <div>
                                <dt className="text-ink-subtle">Monnaie de départ</dt>
                                <dd className="mt-1 font-medium text-ink tabular-nums">Masquée</dd>
                            </div>
                            <div>
                                <dt className="text-ink-subtle">Total attendu</dt>
                                <dd className="mt-1 font-medium text-ink tabular-nums">Révélé après validation</dd>
                            </div>
                        </dl>
                    </div>
                ) : (
                    <div key={submittedCount} className="animate-panel-in flex flex-col gap-5">
                        <div className="flex items-center gap-3">
                            <span
                                className={cx(
                                    'flex size-11 shrink-0 items-center justify-center rounded-full',
                                    difference < 0
                                        ? 'bg-danger-soft text-danger-ink'
                                        : difference > 0
                                          ? 'bg-warning-soft text-warning-ink'
                                          : 'bg-success-soft text-success-ink',
                                )}
                            >
                                <Icon
                                    icon={difference < 0 ? ShieldAlert : difference > 0 ? TrendingUp : CheckCircle2}
                                    className="size-5"
                                />
                            </span>
                            <div>
                                <p className="text-xs font-medium tracking-wide text-ink-subtle uppercase">
                                    Résultat affiché après validation
                                </p>
                                <p
                                    className={cx(
                                        'font-display text-2xl font-bold tabular-nums',
                                        difference < 0
                                            ? 'text-danger-ink'
                                            : difference > 0
                                              ? 'text-accent-ink'
                                              : 'text-success-ink',
                                    )}
                                >
                                    {difference < 0
                                        ? `Manquant : ${formatXaf(difference)}`
                                        : difference > 0
                                          ? `Surplus : +${formatXaf(difference)}`
                                          : 'Caisse juste (0 FCFA)'}
                                </p>
                            </div>
                        </div>

                        <dl className="grid gap-3 rounded-control border border-line bg-canvas/70 p-4 text-sm sm:grid-cols-3">
                            <div>
                                <dt className="text-xs text-ink-subtle">Monnaie de départ</dt>
                                <dd className="mt-0.5 font-semibold text-ink tabular-nums">
                                    {formatXaf(STARTING_FLOAT_XAF)}
                                </dd>
                            </div>
                            <div>
                                <dt className="text-xs text-ink-subtle">Ventes espèces</dt>
                                <dd className="mt-0.5 font-semibold text-ink tabular-nums">
                                    {formatXaf(CASH_SALES_XAF)}
                                </dd>
                            </div>
                            <div>
                                <dt className="text-xs text-ink-subtle">Total attendu</dt>
                                <dd className="mt-0.5 font-semibold text-ink tabular-nums">
                                    {formatXaf(EXPECTED_CASH_XAF)}
                                </dd>
                            </div>
                        </dl>

                        <p className="text-xs text-ink-muted">
                            {difference !== 0
                                ? 'Cette différence est automatiquement enregistrée dans l’historique des actions sensibles et signalée dans l’espace patron.'
                                : 'La caisse tombe juste : la fermeture est enregistrée avec un service conforme.'}
                        </p>
                    </div>
                )}
            </Card>
        </div>
    );
}
