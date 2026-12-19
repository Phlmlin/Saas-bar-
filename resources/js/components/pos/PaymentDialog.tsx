import { router } from '@inertiajs/react';
import { Banknote, Split, X } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { formatXaf } from '@/lib/format';
import type { PaymentMethod, Ticket } from '@/types/pos';
import { paymentMethods } from '@/types/pos';

interface Props {
    ticket: Ticket;
    onClose: () => void;
    onPaid: () => void;
}

/**
 * Records how the guests paid. Nothing is charged here: the till only notes the method used on the
 * spot. The server checks that the parts add up to the bill.
 */
export function PaymentDialog({ ticket, onClose, onPaid }: Props) {
    const [split, setSplit] = useState(false);
    const [first, setFirst] = useState<PaymentMethod>('cash');
    const [second, setSecond] = useState<PaymentMethod>('airtel_money');
    const [firstAmount, setFirstAmount] = useState('');
    const [received, setReceived] = useState('');
    const [reference, setReference] = useState('');
    const [processing, setProcessing] = useState(false);
    const [error, setError] = useState<string | null>(null);

    const firstXaf = split ? Math.trunc(Number(firstAmount) || 0) : ticket.total_xaf;
    const secondXaf = ticket.total_xaf - firstXaf;
    const change = (Math.trunc(Number(received) || 0) || 0) - ticket.total_xaf;
    const splitValid = !split || (firstXaf > 0 && secondXaf > 0 && first !== second);

    function submit() {
        const payments = split
            ? [
                  { method: first, amount_xaf: firstXaf, reference: first === 'cash' ? null : reference || null },
                  { method: second, amount_xaf: secondXaf, reference: second === 'cash' ? null : reference || null },
              ]
            : [{ method: first, amount_xaf: ticket.total_xaf, reference: first === 'cash' ? null : reference || null }];

        router.post(
            `/orders/${ticket.id}/payments`,
            { payments },
            {
                preserveScroll: true,
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onError: (errors) => setError(Object.values(errors)[0] ?? 'Le paiement a été refusé.'),
                onSuccess: () => {
                    onPaid();
                    onClose();
                },
            },
        );
    }

    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
            role="dialog"
            aria-modal="true"
            aria-labelledby="payment-title"
        >
            <Card className="flex w-full max-w-lg flex-col gap-5 p-5">
                <div className="flex items-start justify-between gap-3">
                    <div>
                        <h2 id="payment-title" className="text-lg font-semibold">
                            Encaisser la commande n° {ticket.order_number}
                        </h2>
                        <p className="text-3xl font-semibold tabular-nums">{formatXaf(ticket.total_xaf)}</p>
                    </div>
                    <Button variant="ghost" size="sm" icon={X} onClick={onClose} aria-label="Fermer" />
                </div>

                <MethodPicker label={split ? 'Premier moyen' : 'Moyen de paiement'} value={first} onChange={setFirst} />
                {split && (
                    <>
                        <AmountInput label="Montant du premier moyen" value={firstAmount} onChange={setFirstAmount} />
                        <MethodPicker label="Second moyen" value={second} onChange={setSecond} />
                        <p className="text-sm text-ink-muted">
                            Reste sur le second moyen :{' '}
                            <span className="font-medium text-ink tabular-nums">
                                {formatXaf(Math.max(secondXaf, 0))}
                            </span>
                        </p>
                    </>
                )}
                {!split && first === 'cash' && (
                    <>
                        <AmountInput label="Espèces reçues (facultatif)" value={received} onChange={setReceived} />
                        {Number(received) > 0 && (
                            <p className={cx('text-base tabular-nums', change < 0 ? 'text-danger-ink' : 'text-ink')}>
                                {change < 0
                                    ? `Il manque ${formatXaf(-change)}`
                                    : `Monnaie à rendre : ${formatXaf(change)}`}
                            </p>
                        )}
                    </>
                )}
                {(first !== 'cash' || (split && second !== 'cash')) && (
                    <label className="flex flex-col gap-1.5 text-sm font-medium">
                        Référence de la transaction (facultatif)
                        <input
                            value={reference}
                            onChange={(event) => setReference(event.target.value)}
                            maxLength={255}
                            className="h-touch rounded-control border border-line-strong bg-surface px-3 text-base font-normal text-ink focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none"
                        />
                    </label>
                )}

                {error && <p className="text-sm text-danger-ink">{error}</p>}

                <div className="flex flex-wrap justify-between gap-3">
                    <Button variant="secondary" size="touch" icon={Split} onClick={() => setSplit(!split)}>
                        {split ? 'Un seul moyen' : 'Paiement mixte'}
                    </Button>
                    <Button size="touch" icon={Banknote} disabled={processing || !splitValid} onClick={submit}>
                        {processing ? 'Enregistrement…' : 'Valider l’encaissement'}
                    </Button>
                </div>
            </Card>
        </div>
    );
}

function MethodPicker({
    label,
    value,
    onChange,
}: {
    label: string;
    value: PaymentMethod;
    onChange: (method: PaymentMethod) => void;
}) {
    return (
        <fieldset className="flex flex-col gap-2">
            <legend className="mb-2 text-sm font-medium">{label}</legend>
            <div className="grid grid-cols-2 gap-2 sm:grid-cols-5">
                {paymentMethods.map((method) => (
                    <button
                        key={method.value}
                        type="button"
                        aria-pressed={value === method.value}
                        onClick={() => onChange(method.value)}
                        className={cx(
                            'h-touch rounded-control border px-2 text-sm font-medium',
                            value === method.value
                                ? 'border-primary bg-primary-soft text-ink'
                                : 'border-line-strong bg-surface text-ink-muted hover:text-ink',
                        )}
                    >
                        {method.label}
                    </button>
                ))}
                <button
                    type="button"
                    disabled
                    title="Les ardoises clients arrivent avec leur module."
                    className="h-touch rounded-control border border-line px-2 text-sm text-ink-subtle opacity-60"
                >
                    Ardoise
                </button>
            </div>
        </fieldset>
    );
}

function AmountInput({ label, value, onChange }: { label: string; value: string; onChange: (value: string) => void }) {
    return (
        <label className="flex flex-col gap-1.5 text-sm font-medium">
            {label}
            <input
                type="number"
                inputMode="numeric"
                min={0}
                step={1}
                value={value}
                onChange={(event) => onChange(event.target.value)}
                className="h-touch rounded-control border border-line-strong bg-surface px-3 text-lg font-normal text-ink tabular-nums focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none"
            />
        </label>
    );
}
