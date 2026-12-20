import { router } from '@inertiajs/react';
import { BadgePercent, Ban, ShieldCheck, Trash2, X } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { formatXaf } from '@/lib/format';
import type { Approver, Ticket, TicketLine } from '@/types/pos';

export type Correction = { kind: 'item'; line: TicketLine } | { kind: 'discount' } | { kind: 'ticket' };

interface Props {
    ticket: Ticket;
    correction: Correction;
    approvers: Approver[];
    onClose: () => void;
}

const inputClass =
    'rounded-control border border-line-strong bg-surface px-3 text-base font-normal text-ink focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none';

/**
 * Cancels a line, applies a discount or deletes the ticket, always with a reason and a manager's
 * PIN. The server checks the PIN and writes the journal.
 */
export function CorrectionDialog({ ticket, correction, approvers, onClose }: Props) {
    const [reason, setReason] = useState('');
    const [approverId, setApproverId] = useState<number | ''>(approvers[0]?.id ?? '');
    const [pin, setPin] = useState('');
    const [discount, setDiscount] = useState(String(ticket.discount_xaf || ''));
    const [processing, setProcessing] = useState(false);
    const [errors, setErrors] = useState<Record<string, string>>({});

    const title =
        correction.kind === 'item'
            ? `Annuler ${correction.line.quantity} × ${correction.line.name}`
            : correction.kind === 'discount'
              ? `Remise sur la commande n° ${ticket.order_number}`
              : `Supprimer la commande n° ${ticket.order_number}`;

    function submit() {
        const approval = { approver_id: approverId || null, pin };
        const options = {
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onError: (errors: Record<string, string>) => setErrors(errors),
            onSuccess: onClose,
        };

        if (correction.kind === 'item') {
            router.post(
                `/orders/${ticket.id}/item-cancellations`,
                { item_id: correction.line.id, reason, ...approval },
                options,
            );
        } else if (correction.kind === 'discount') {
            router.put(
                `/orders/${ticket.id}/discount`,
                { discount_xaf: Math.trunc(Number(discount) || 0), reason, ...approval },
                options,
            );
        } else {
            router.post(`/orders/${ticket.id}/cancellation`, { reason, ...approval }, options);
        }
    }

    const general = errors.item ?? errors.order;

    return (
        <div
            className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
            role="dialog"
            aria-modal="true"
            aria-labelledby="correction-title"
        >
            <Card className="flex w-full max-w-lg flex-col gap-5 p-5">
                <div className="flex items-start justify-between gap-3">
                    <h2 id="correction-title" className="text-lg font-semibold">
                        {title}
                    </h2>
                    <Button variant="ghost" size="sm" icon={X} onClick={onClose} aria-label="Fermer" />
                </div>

                {correction.kind === 'discount' && (
                    <label className="flex flex-col gap-1.5 text-sm font-medium">
                        Montant de la remise (FCFA)
                        <input
                            type="number"
                            inputMode="numeric"
                            min={0}
                            step={1}
                            value={discount}
                            onChange={(event) => setDiscount(event.target.value)}
                            className={`h-touch text-lg tabular-nums ${inputClass}`}
                        />
                        <span className="font-normal text-ink-muted">
                            Montant de la commande :{' '}
                            <span className="tabular-nums">{formatXaf(ticket.subtotal_xaf)}</span>
                        </span>
                        {errors.discount_xaf && (
                            <span className="font-normal text-danger-ink">{errors.discount_xaf}</span>
                        )}
                    </label>
                )}

                <label className="flex flex-col gap-1.5 text-sm font-medium">
                    Motif
                    <textarea
                        value={reason}
                        onChange={(event) => setReason(event.target.value)}
                        maxLength={500}
                        rows={2}
                        required
                        className={`py-2 ${inputClass}`}
                    />
                    {errors.reason && <span className="font-normal text-danger-ink">{errors.reason}</span>}
                </label>

                <fieldset className="flex flex-col gap-3 rounded-card border border-line p-3">
                    <legend className="flex items-center gap-1.5 px-1 text-sm font-medium">
                        <ShieldCheck className="size-4" strokeWidth={1.75} aria-hidden="true" />
                        Validation par un gérant
                    </legend>
                    {approvers.length === 0 ? (
                        <p className="text-sm text-warning-ink">
                            Aucun gérant n'a encore de code secret : le propriétaire peut en attribuer un depuis
                            l'équipe.
                        </p>
                    ) : (
                        <>
                            <label className="flex flex-col gap-1.5 text-sm font-medium">
                                Gérant
                                <select
                                    value={approverId}
                                    onChange={(event) => setApproverId(Number(event.target.value))}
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
                                    onChange={(event) => setPin(event.target.value.replace(/\D/g, ''))}
                                    className={`h-touch max-w-40 tracking-[0.4em] tabular-nums ${inputClass}`}
                                />
                                {(errors.pin ?? errors.approver_id) && (
                                    <span className="font-normal text-danger-ink">
                                        {errors.pin ?? errors.approver_id}
                                    </span>
                                )}
                            </label>
                        </>
                    )}
                </fieldset>

                {general && <p className="text-sm text-danger-ink">{general}</p>}

                <div className="flex justify-end gap-3">
                    <Button variant="secondary" size="touch" onClick={onClose}>
                        Retour
                    </Button>
                    <Button
                        variant={correction.kind === 'discount' ? 'primary' : 'danger'}
                        size="touch"
                        icon={correction.kind === 'discount' ? BadgePercent : correction.kind === 'item' ? Ban : Trash2}
                        disabled={processing || reason.trim() === '' || approvers.length === 0 || pin.length < 4}
                        onClick={submit}
                    >
                        {correction.kind === 'discount'
                            ? 'Appliquer la remise'
                            : correction.kind === 'item'
                              ? "Annuler l'article"
                              : 'Supprimer la commande'}
                    </Button>
                </div>
            </Card>
        </div>
    );
}
