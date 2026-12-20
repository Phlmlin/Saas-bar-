import { Form, Head, Link } from '@inertiajs/react';
import { NotebookPen, Plus } from 'lucide-react';

import { TabsFrame } from '@/components/tabs/TabsFrame';
import { Badge } from '@/components/ui/Badge';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { Field } from '@/components/ui/Field';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import { useCanWrite } from '@/hooks/useCanWrite';
import { formatXaf } from '@/lib/format';
import type { CatalogEstablishment } from '@/types/catalog';
import type { CustomerTab } from '@/types/tabs';
import { headroomOf } from '@/types/tabs';

interface Props {
    establishment: CatalogEstablishment;
    tabs: CustomerTab[];
    can_create: boolean;
    outstanding_xaf: number;
}

export default function CustomerTabsIndex({ establishment, tabs, can_create, outstanding_xaf }: Props) {
    const canWrite = useCanWrite();

    return (
        <TabsFrame>
            <Head title="Crédits clients" />
            <PageHeader
                title="Crédits clients"
                description={`Carnets de crédit des clients réguliers de ${establishment.name}. Total dû : ${formatXaf(outstanding_xaf)}.`}
            />
            <div className="grid items-start gap-6 lg:grid-cols-[1fr_20rem]">
                {tabs.length === 0 ? (
                    <Card>
                        <EmptyState icon={NotebookPen} title="Aucun crédit client">
                            Le gérant ouvre un carnet de crédit pour un client régulier, avec le plafond qu'il lui
                            accorde.
                        </EmptyState>
                    </Card>
                ) : (
                    <Table>
                        <thead>
                            <tr>
                                <Th>Client</Th>
                                <Th className="text-right">Solde dû</Th>
                                <Th className="text-right">Plafond</Th>
                                <Th>État</Th>
                            </tr>
                        </thead>
                        <tbody>
                            {tabs.map((tab) => (
                                <Tr key={tab.id}>
                                    <Td>
                                        <Link
                                            href={`/customer-tabs/${tab.id}`}
                                            className="font-medium text-ink hover:text-primary"
                                        >
                                            {tab.customer_name}
                                        </Link>
                                        {tab.phone && (
                                            <span className="block text-xs text-ink-subtle">{tab.phone}</span>
                                        )}
                                    </Td>
                                    <Td className="text-right tabular-nums">{formatXaf(tab.current_balance_xaf)}</Td>
                                    <Td className="text-right tabular-nums">{formatXaf(tab.credit_limit_xaf)}</Td>
                                    <Td>
                                        <TabBadge tab={tab} />
                                    </Td>
                                </Tr>
                            ))}
                        </tbody>
                    </Table>
                )}
                {can_create && canWrite && <NewTab establishmentId={establishment.id} />}
            </div>
        </TabsFrame>
    );
}

export function TabBadge({ tab }: { tab: CustomerTab }) {
    if (!tab.is_active) {
        return <Badge tone="neutral">Fermée</Badge>;
    }
    if (headroomOf(tab) < 0) {
        return <Badge tone="danger">Plafond dépassé</Badge>;
    }
    if (tab.current_balance_xaf > 0 && headroomOf(tab) <= tab.credit_limit_xaf * 0.2) {
        return <Badge tone="warning">Proche du plafond</Badge>;
    }
    return <Badge tone="success">Ouverte</Badge>;
}

function NewTab({ establishmentId }: { establishmentId: number }) {
    return (
        <Card className="p-4">
            <h2 className="mb-3 text-sm font-semibold text-ink">Nouveau crédit client</h2>
            <Form
                action={`/establishments/${establishmentId}/customer-tabs`}
                method="post"
                resetOnSuccess
                className="flex flex-col gap-3"
            >
                {({ errors, processing }) => (
                    <>
                        <Field
                            label="Client"
                            name="customer_name"
                            id="new-tab-name"
                            required
                            maxLength={100}
                            error={errors.customer_name}
                        />
                        <Field
                            label="Téléphone (facultatif)"
                            name="phone"
                            id="new-tab-phone"
                            inputMode="tel"
                            maxLength={30}
                            error={errors.phone}
                        />
                        <Field
                            label="Plafond (FCFA)"
                            name="credit_limit_xaf"
                            id="new-tab-limit"
                            type="number"
                            inputMode="numeric"
                            min={0}
                            step={1}
                            required
                            error={errors.credit_limit_xaf}
                            className="tabular-nums"
                        />
                        <Button type="submit" icon={Plus} disabled={processing}>
                            Ouvrir le crédit
                        </Button>
                    </>
                )}
            </Form>
        </Card>
    );
}
