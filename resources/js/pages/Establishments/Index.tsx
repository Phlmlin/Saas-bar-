import { Head, Link } from '@inertiajs/react';
import { Store } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Card } from '@/components/ui/Card';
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

export default function EstablishmentsIndex({ establishments }: { establishments: Establishment[] }) {
    return (
        <>
            <Head title="Établissements" />
            <PageHeader title="Établissements" description="Les sites de votre organisation." />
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
        </>
    );
}

EstablishmentsIndex.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
