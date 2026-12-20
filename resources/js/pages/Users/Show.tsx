import { Form, Head, usePage } from '@inertiajs/react';
import { KeyRound, Trash2 } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { DetailList } from '@/components/ui/DetailList';
import { PageHeader } from '@/components/ui/PageHeader';
import { PinInput } from '@/components/ui/PinInput';
import PilotageLayout from '@/layouts/PilotageLayout';
import { roleLabels } from '@/lib/roles';

import type { Member } from './Index';

interface Props {
    user: Member;
    has_pin: boolean;
    can_manage_pin: boolean;
}

export default function UserShow({ user, has_pin, can_manage_pin }: Props) {
    const { tenant } = usePage().props;
    const site = tenant?.establishments.find((site) => site.id === user.establishment_id);

    return (
        <>
            <Head title={user.name} />
            <PageHeader
                title={user.name}
                description={roleLabels[user.role]}
                actions={
                    <Badge tone={user.is_active ? 'success' : 'neutral'}>
                        {user.is_active ? 'Actif' : 'Désactivé'}
                    </Badge>
                }
            />
            <DetailList
                items={[
                    { label: 'Adresse e-mail', value: user.email },
                    { label: 'Téléphone', value: user.phone },
                    { label: 'Établissement', value: site?.name ?? (user.role === 'owner' ? 'Tous' : null) },
                    {
                        label: 'Code secret',
                        value: (
                            <Badge tone={has_pin ? 'success' : 'neutral'}>{has_pin ? 'Défini' : 'Non défini'}</Badge>
                        ),
                    },
                ]}
            />
            {can_manage_pin && <PinPanel userId={user.id} hasPin={has_pin} />}
        </>
    );
}

function PinPanel({ userId, hasPin }: { userId: number; hasPin: boolean }) {
    return (
        <Card className="flex flex-col gap-4 p-5">
            <div className="flex flex-col gap-1">
                <h2 className="text-base font-semibold text-ink">Code secret du gérant</h2>
                <p className="text-sm text-ink-muted">
                    4 à 6 chiffres, pour changer d'utilisateur en caisse et valider les opérations sensibles. Le code
                    est conservé sous forme hachée : il ne peut plus être affiché, seulement remplacé.
                </p>
            </div>
            <Form
                action={`/users/${userId}/pin`}
                method="put"
                resetOnSuccess
                resetOnError
                className="flex flex-wrap items-end gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <PinInput label={hasPin ? 'Nouveau code' : 'Code'} name="pin" error={errors.pin} />
                        <PinInput label="Confirmation" name="pin_confirmation" />
                        <Button type="submit" icon={KeyRound} disabled={processing}>
                            {hasPin ? 'Réinitialiser le code' : 'Définir le code'}
                        </Button>
                    </>
                )}
            </Form>
            {hasPin && (
                <Form action={`/users/${userId}/pin`} method="delete">
                    {({ processing }) => (
                        <Button type="submit" variant="ghost" size="sm" icon={Trash2} disabled={processing}>
                            Retirer le code secret
                        </Button>
                    )}
                </Form>
            )}
        </Card>
    );
}

UserShow.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
