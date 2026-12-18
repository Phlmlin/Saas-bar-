import { Form, Head, Link } from '@inertiajs/react';
import { Plus, Store } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Banner } from '@/components/ui/Banner';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Field } from '@/components/ui/Field';
import { EmptyState } from '@/components/ui/EmptyState';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import PilotageLayout from '@/layouts/PilotageLayout';

export interface Establishment {
    id: number;
    name: string;
    city: string | null;
    address: string | null;
    phone: string | null;
    is_active: boolean;
}

/** How many sites the plan allows, sent to the owner only. Deactivated sites count too. */
interface PlanUsage {
    used: number;
    max: number;
}

interface Props {
    establishments: Establishment[];
    plan: PlanUsage | null;
}

export default function EstablishmentsIndex({ establishments, plan }: Props) {
    return (
        <>
            <Head title="Établissements" />
            <PageHeader
                title="Établissements"
                description="Les sites de votre organisation."
                actions={
                    plan && (
                        <Badge tone={plan.used >= plan.max ? 'warning' : 'neutral'}>
                            <span className="tabular-nums">
                                {`${plan.used} sur ${plan.max} ${plan.max > 1 ? 'établissements' : 'établissement'}`}
                            </span>
                        </Badge>
                    )
                }
            />
            {establishments.length === 0 ? (
                <Card>
                    <EmptyState icon={Store} title="Aucun établissement" />
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th>Nom</Th>
                            <Th>Ville</Th>
                            <Th>Téléphone</Th>
                            <Th>État</Th>
                        </tr>
                    </thead>
                    <tbody>
                        {establishments.map((establishment) => (
                            <Tr key={establishment.id}>
                                <Td className="font-medium">
                                    <Link href={`/establishments/${establishment.id}`} className="hover:text-primary">
                                        {establishment.name}
                                    </Link>
                                </Td>
                                <Td className="text-ink-muted">{establishment.city ?? '—'}</Td>
                                <Td className="text-ink-muted tabular-nums">{establishment.phone ?? '—'}</Td>
                                <Td>
                                    <Badge tone={establishment.is_active ? 'success' : 'neutral'}>
                                        {establishment.is_active ? 'Ouvert' : 'Fermé'}
                                    </Badge>
                                </Td>
                            </Tr>
                        ))}
                    </tbody>
                </Table>
            )}
            {plan && <OpenEstablishment plan={plan} />}
        </>
    );
}

function OpenEstablishment({ plan }: { plan: PlanUsage }) {
    if (plan.used >= plan.max) {
        return (
            <Banner tone="warning" title="Plafond de votre forfait atteint">
                Votre forfait inclut {plan.max} {plan.max > 1 ? 'établissements' : 'établissement'}, y compris les
                établissements fermés. Pour en ouvrir un autre, passez à un forfait supérieur depuis la page Abonnement.
            </Banner>
        );
    }

    return (
        <Card className="p-5">
            <h2 className="text-base font-semibold text-ink">Ouvrir un établissement</h2>
            <Form action="/establishments" method="post" resetOnSuccess className="mt-4 grid gap-4 sm:grid-cols-2">
                {({ errors, processing }) => (
                    <>
                        <Field label="Nom" name="name" required error={errors.name} />
                        <Field label="Ville" name="city" error={errors.city} />
                        <Field label="Adresse" name="address" error={errors.address} />
                        <Field label="Téléphone" name="phone" type="tel" error={errors.phone} />
                        <div className="sm:col-span-2">
                            <Button type="submit" icon={Plus} disabled={processing}>
                                Ouvrir l'établissement
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </Card>
    );
}

EstablishmentsIndex.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
