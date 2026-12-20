import { Form, Head } from '@inertiajs/react';
import { ArrowLeft, Check, HandCoins } from 'lucide-react';
import { useState } from 'react';

import { TabsFrame } from '@/components/tabs/TabsFrame';
import { Button, ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { Field } from '@/components/ui/Field';
import { PageHeader } from '@/components/ui/PageHeader';
import { SelectField } from '@/components/ui/SelectField';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import { useCanWrite } from '@/hooks/useCanWrite';
import { formatDateTime } from '@/lib/dates';
import { formatXaf } from '@/lib/format';
import { uuid } from '@/lib/offline';
import { paymentMethods } from '@/types/pos';
import type { CustomerTab, TabHistoryLine } from '@/types/tabs';
import { headroomOf } from '@/types/tabs';

import { TabBadge } from './Index';

interface Props {
    tab: CustomerTab;
    history: TabHistoryLine[];
    can_update: boolean;
    can_repay: boolean;
}

const methodLabels = Object.fromEntries(paymentMethods.map((method) => [method.value, method.label]));

export default function CustomerTabShow({ tab, history, can_update, can_repay }: Props) {
    const canWrite = useCanWrite();

    return (
        <TabsFrame>
            <Head title={`Crédit · ${tab.customer_name}`} />
            <PageHeader
                title={`Carnet de crédit · ${tab.customer_name}`}
                description={tab.phone ?? undefined}
                actions={
                    <ButtonLink
                        href={`/establishments/${tab.establishment_id}/customer-tabs`}
                        variant="secondary"
                        icon={ArrowLeft}
                    >
                        Tous les crédits clients
                    </ButtonLink>
                }
            />
            <div className="grid items-start gap-6 lg:grid-cols-[1fr_20rem]">
                <div className="flex flex-col gap-6">
                    <Card className="grid gap-4 p-4 sm:grid-cols-3">
                        <Amount label="Solde dû" value={tab.current_balance_xaf} />
                        <Amount label="Plafond" value={tab.credit_limit_xaf} />
                        <div className="flex flex-col gap-1">
                            <span className="text-sm text-ink-muted">Disponible</span>
                            <span className="text-xl font-semibold tabular-nums">
                                {formatXaf(Math.max(headroomOf(tab), 0))}
                            </span>
                            <TabBadge tab={tab} />
                        </div>
                    </Card>

                    <section className="flex flex-col gap-3">
                        <h2 className="text-base font-semibold text-ink">Historique</h2>
                        {history.length === 0 ? (
                            <Card>
                                <EmptyState icon={HandCoins} title="Aucun mouvement">
                                    Les commandes mises à crédit et les remboursements s'affichent ici.
                                </EmptyState>
                            </Card>
                        ) : (
                            <Table>
                                <thead>
                                    <tr>
                                        <Th>Date</Th>
                                        <Th>Opération</Th>
                                        <Th>Saisi par</Th>
                                        <Th className="text-right">Montant</Th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {history.map((line) => (
                                        <Tr key={line.id}>
                                            <Td className="whitespace-nowrap tabular-nums">
                                                {formatDateTime(line.created_at)}
                                            </Td>
                                            <Td>
                                                {line.type === 'charge'
                                                    ? `Commande n° ${line.order_number ?? '—'}`
                                                    : `Remboursement (${methodLabels[line.payment_method ?? ''] ?? '—'})`}
                                            </Td>
                                            <Td className="text-ink-muted">{line.recorded_by ?? '—'}</Td>
                                            <Td
                                                className={`text-right tabular-nums ${line.type === 'repayment' ? 'text-success-ink' : ''}`}
                                            >
                                                {line.type === 'repayment' ? '− ' : '+ '}
                                                {formatXaf(line.amount_xaf)}
                                            </Td>
                                        </Tr>
                                    ))}
                                </tbody>
                            </Table>
                        )}
                    </section>
                </div>

                {canWrite && (
                    <div className="flex flex-col gap-6">
                        {can_repay && tab.current_balance_xaf > 0 && (
                            <Repayment key={tab.current_balance_xaf} tab={tab} />
                        )}
                        {can_update && <EditTab tab={tab} />}
                    </div>
                )}
            </div>
        </TabsFrame>
    );
}

function Amount({ label, value }: { label: string; value: number }) {
    return (
        <div className="flex flex-col gap-1">
            <span className="text-sm text-ink-muted">{label}</span>
            <span className="text-xl font-semibold tabular-nums">{formatXaf(value)}</span>
        </div>
    );
}

function Repayment({ tab }: { tab: CustomerTab }) {
    // One key per repayment the cashier means to record: kept across a double click or a retry,
    // renewed once it went through or when the amount or the method changes.
    const [idempotencyKey, setIdempotencyKey] = useState(uuid);
    const renewKey = () => setIdempotencyKey(uuid());

    return (
        <Card className="p-4">
            <h2 className="mb-1 text-sm font-semibold text-ink">Encaisser un remboursement</h2>
            <p className="mb-3 text-sm text-ink-muted">
                Le montant entre dans la caisse ouverte et compte à sa clôture.
            </p>
            <Form
                action={`/customer-tabs/${tab.id}/repayments`}
                method="post"
                resetOnSuccess
                onSuccess={renewKey}
                onChange={renewKey}
                className="flex flex-col gap-3"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="idempotency_key" value={idempotencyKey} />
                        <SelectField
                            label="Moyen de paiement"
                            name="payment_method"
                            id="repayment-method"
                            defaultValue="cash"
                            error={errors.payment_method}
                        >
                            {paymentMethods.map((method) => (
                                <option key={method.value} value={method.value}>
                                    {method.label}
                                </option>
                            ))}
                        </SelectField>
                        <Field
                            label="Montant (FCFA)"
                            name="amount_xaf"
                            id="repayment-amount"
                            type="number"
                            inputMode="numeric"
                            min={1}
                            max={tab.current_balance_xaf}
                            step={1}
                            required
                            defaultValue={tab.current_balance_xaf}
                            error={errors.amount_xaf}
                            className="tabular-nums"
                        />
                        <Button type="submit" icon={HandCoins} disabled={processing}>
                            Enregistrer le remboursement
                        </Button>
                    </>
                )}
            </Form>
        </Card>
    );
}

function EditTab({ tab }: { tab: CustomerTab }) {
    return (
        <Card className="p-4">
            <h2 className="mb-3 text-sm font-semibold text-ink">Fiche client</h2>
            <Form action={`/customer-tabs/${tab.id}`} method="put" className="flex flex-col gap-3">
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Client"
                            name="customer_name"
                            id="tab-name"
                            required
                            maxLength={100}
                            defaultValue={tab.customer_name}
                            error={errors.customer_name}
                        />
                        <Field
                            label="Téléphone (facultatif)"
                            name="phone"
                            id="tab-phone"
                            inputMode="tel"
                            maxLength={30}
                            defaultValue={tab.phone ?? ''}
                            error={errors.phone}
                        />
                        <Field
                            label="Plafond (FCFA)"
                            name="credit_limit_xaf"
                            id="tab-limit"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            step={1}
                            required
                            defaultValue={tab.credit_limit_xaf}
                            error={errors.credit_limit_xaf}
                            className="tabular-nums"
                        />
                        <SelectField
                            label="État"
                            name="is_active"
                            id="tab-active"
                            defaultValue={tab.is_active ? '1' : '0'}
                            error={errors.is_active}
                        >
                            <option value="1">Ouverte aux commandes</option>
                            <option value="0">Fermée (remboursements seulement)</option>
                        </SelectField>
                        <Button type="submit" icon={Check} disabled={processing}>
                            Enregistrer
                        </Button>
                    </>
                )}
            </Form>
        </Card>
    );
}
