import { Head, Link, usePage } from '@inertiajs/react';
import { UserPlus, Users } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { EmptyState } from '@/components/ui/EmptyState';
import { PageHeader } from '@/components/ui/PageHeader';
import { Table, Td, Th, Tr } from '@/components/ui/Table';
import PilotageLayout from '@/layouts/PilotageLayout';
import { roleLabels } from '@/lib/roles';
import type { Role } from '@/types';

export interface Member {
    id: number;
    name: string;
    email: string;
    phone: string | null;
    role: Role;
    establishment_id: number | null;
    is_active: boolean;
}

export default function UsersIndex({ users }: { users: Member[] }) {
    const { tenant } = usePage().props;
    const siteName = (id: number | null) => tenant?.establishments.find((site) => site.id === id)?.name ?? '—';

    return (
        <>
            <Head title="Équipe" />
            <PageHeader
                title="Équipe"
                description="Les comptes rattachés à vos établissements."
                actions={
                    <ButtonLink href="/users/create" icon={UserPlus}>
                        Ajouter un employé
                    </ButtonLink>
                }
            />
            {users.length === 0 ? (
                <Card>
                    <EmptyState icon={Users} title="Aucun compte" />
                </Card>
            ) : (
                <Table>
                    <thead>
                        <tr>
                            <Th>Nom</Th>
                            <Th>Rôle</Th>
                            <Th>Établissement</Th>
                            <Th>État</Th>
                        </tr>
                    </thead>
                    <tbody>
                        {users.map((member) => (
                            <Tr key={member.id}>
                                <Td>
                                    <Link href={`/users/${member.id}`} className="font-medium hover:text-primary">
                                        {member.name}
                                    </Link>
                                    <p className="text-xs text-ink-subtle">{member.email}</p>
                                </Td>
                                <Td className="text-ink-muted">{roleLabels[member.role]}</Td>
                                <Td className="text-ink-muted">{siteName(member.establishment_id)}</Td>
                                <Td>
                                    <Badge tone={member.is_active ? 'success' : 'neutral'}>
                                        {member.is_active ? 'Actif' : 'Désactivé'}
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

UsersIndex.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
