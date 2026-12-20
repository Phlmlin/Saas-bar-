import { router } from '@inertiajs/react';
import { Banknote, ShieldCheck, Split, X } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { cx } from '@/components/ui/cx';
import { formatXaf } from '@/lib/format';
import type { Approver, PaymentMethod, Ticket } from '@/types/pos';
import { paymentMethods } from '@/types/pos';
import type { CustomerTab } from '@/types/tabs';
import { headroomOf } from '@/types/tabs';

interface Props {
    ticket: Ticket;
    /** The open tabs of the site a bill can go on. */
    tabs: CustomerTab[];
    approvers: Approver[];
    onClose: () => void;
    onPaid: () => void;
}

const inputClass =
    'rounded-control border border-line-strong bg-surface px-3 text-base font-normal text-ink focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none';

/**
 * Records how the guests paid. Nothing is charged here: the till only notes the method used on the
 * spot. The server checks that the parts add up to the bill, and the limit of a tab.
 */
export function PaymentDialog({ ticket, tabs, approvers, onClose, onPaid }: Props) {
    const [split, setSplit] = useState(false);
    const [first, setFirst] = useState<PaymentMethod>('cash');
    const [second, setSecond] = useState<PaymentMethod>('airtel_money');
    const [firstAmount, setFirstAmount] = useState('');
    const [received, setReceived] = useState('');
    const [reference, setReference] = useState('');
    const [processing, setProcessing] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const [tabId, setTabId] = useState<number | ''>(tabs[0]?.id ?? '');
    const [approverId, setApproverId] = useState<number | ''>(approvers[0]?.id ?? '');
    const [pin, setPin] = useState('');

    const firstXaf = split ? Math.trunc(Number(firstAmount) || 0) : ticket.total_xaf;
    const secondXaf = ticket.total_xaf - firstXaf;
    const change = (Math.trunc(Number(received) || 0) || 0) - ticket.total_xaf;
    const splitValid = !split || (firstXaf > 0 && secondXaf > 0 && first !== second);

    const tabXaf = first === 'tab' ? firstXaf : split && second === 'tab' ? secondXaf : 0;
    const onTab = tabXaf > 0;
    const tab = tabs.find((candidate) => candidate.id === tabId);
    const overLimit = onTab && tab !== undefined && tabXaf > headroomOf(tab);
    const tabValid = !onTab || (tab !== undefined && (!overLimit || (approverId !== '' && pin.length >= 4)));

    function part(method: PaymentMethod, amount_xaf: number) {
        return {
            method,
            amount_xaf,
            reference: method === 'cash' || method === 'tab' ? null : reference || null,
            customer_tab_id: method === 'tab' ? tabId || null : null,
        };
    }

    function submit() {
        const payments = split ? [part(first, firstXaf), part(second, secondXaf)] : [part(first, ticket.total_xaf)];
        const approval = overLimit ? { approver_id: approverId || null, pin } : {};

        router.post(
            `/orders/${ticket.id}/payments`,
            { payments, ...approval },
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

                <MethodPicker
                    label={split ? 'Premier moyen' : 'Moyen de paiement'}
                    value={first}
                    onChange={setFirst}
                    tabsAvailable={tabs.length > 0}
                />
                {split && (
                    <>
                        <AmountInput label="Montant du premier moyen" value={firstAmount} onChange={setFirstAmount} />
                        <MethodPicker
                            label="Second moyen"
                            value={second}
                            onChange={setSecond}
                            tabsAvailable={tabs.length > 0}
                        />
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
                {onTab && tab !== undefined && (
                    <TabSection
                        tabs={tabs}
                        tab={tab}
                        onChange={setTabId}
                        amountXaf={tabXaf}
                        overLimit={overLimit}
                        approvers={approvers}
                        approverId={approverId}
                        onApprover={setApproverId}
                        pin={pin}
                        onPin={setPin}
                    />
                )}
                {([first, ...(split ? [second] : [])] as PaymentMethod[]).some(
                    (method) => method !== 'cash' && method !== 'tab',
                ) && (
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
                    <Button
                        size="touch"
                        icon={Banknote}
                        disabled={processing || !splitValid || !tabValid}
                        onClick={submit}
                    >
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
    tabsAvailable,
}: {
    label: string;
    value: PaymentMethod;
    onChange: (method: PaymentMethod) => void;
    tabsAvailable: boolean;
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
                    aria-pressed={value === 'tab'}
                    disabled={!tabsAvailable}
                    title={
                        tabsAvailable
                            ? undefined
                            : "Aucun crédit client ouvert : le gérant en ouvre depuis l'écran Crédits clients."
                    }
                    onClick={() => onChange('tab')}
                    className={cx(
                        'h-touch rounded-control border px-2 text-sm font-medium disabled:opacity-60',
                        value === 'tab'
                            ? 'border-primary bg-primary-soft text-ink'
                            : 'border-line-strong bg-surface text-ink-muted hover:text-ink disabled:hover:text-ink-muted',
                    )}
                >
                    Crédit client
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

function TabSection({
    tabs,
    tab,
    onChange,
    amountXaf,
    overLimit,
    approvers,
    approverId,
    onApprover,
    pin,
    onPin,
}: {
    tabs: CustomerTab[];
    tab: CustomerTab;
    onChange: (id: number) => void;
    amountXaf: number;
    overLimit: boolean;
    approvers: Approver[];
    approverId: number | '';
    onApprover: (id: number) => void;
    pin: string;
    onPin: (pin: string) => void;
}) {
    return (
        <div className="flex flex-col gap-3">
            <label className="flex flex-col gap-1.5 text-sm font-medium">
                Carnet de crédit du client
                <select
                    value={tab.id}
                    onChange={(event) => onChange(Number(event.target.value))}
                    className={`h-touch ${inputClass}`}
                >
                    {tabs.map((candidate) => (
                        <option key={candidate.id} value={candidate.id}>
                            {candidate.customer_name}
                        </option>
                    ))}
                </select>
            </label>
            <p className="text-sm text-ink-muted">
                Solde actuel{' '}
                <span className="font-medium text-ink tabular-nums">{formatXaf(tab.current_balance_xaf)}</span>
                {' · '}plafond{' '}
                <span className="font-medium text-ink tabular-nums">{formatXaf(tab.credit_limit_xaf)}</span>
                {' · '}après encaissement{' '}
                <span className={cx('font-medium tabular-nums', overLimit ? 'text-danger-ink' : 'text-ink')}>
                    {formatXaf(tab.current_balance_xaf + amountXaf)}
                </span>
            </p>
            {overLimit && (
                <fieldset className="flex flex-col gap-3 rounded-card border border-warning p-3">
                    <legend className="flex items-center gap-1.5 px-1 text-sm font-medium">
                        <ShieldCheck className="size-4" strokeWidth={1.75} aria-hidden="true" />
                        Plafond dépassé : validation par un gérant
                    </legend>
                    {approvers.length === 0 ? (
                        <p className="text-sm text-warning-ink">
                            Aucun gérant n'a encore de code secret : le propriétaire peut en attribuer un depuis
                            l'équipe.
                        </p>
                    ) : (
                        <div className="flex flex-wrap gap-3">
                            <label className="flex flex-col gap-1.5 text-sm font-medium">
                                Gérant
                                <select
                                    value={approverId}
                                    onChange={(event) => onApprover(Number(event.target.value))}
                                    className={`h-touch ${inputClass}`}
                                >
                                    {approvers.map((approver) => (
                                        <option key={approver.id} value={approver.id}>
                                            {approver.name} ({approver.role === 'owner' ? 'propriétaire' : 'gérant'})
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <label className="flex flex-col gap-1.5 text-sm font-medium">
                                Code secret du gérant
                                <input
                                    type="password"
                                    inputMode="numeric"
                                    autoComplete="off"
                                    maxLength={6}
                                    value={pin}
                                    onChange={(event) => onPin(event.target.value.replace(/\D/g, ''))}
                                    className={`h-touch max-w-40 tracking-[0.4em] tabular-nums ${inputClass}`}
                                />
                            </label>
                        </div>
                    )}
                </fieldset>
            )}
        </div>
    );
}
