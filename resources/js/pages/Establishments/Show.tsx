import { Form, Head, Link, usePage } from '@inertiajs/react';
import { ArrowLeft, Save } from 'lucide-react';
import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/Badge';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { DetailList } from '@/components/ui/DetailList';
import { Field } from '@/components/ui/Field';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import { SelectField } from '@/components/ui/SelectField';
import { useCanWrite } from '@/hooks/useCanWrite';
import PilotageLayout from '@/layouts/PilotageLayout';

import type { Establishment } from './Index';

export default function EstablishmentShow({ establishment }: { establishment: Establishment }) {
    const canWrite = useCanWrite();
    const isOwner = usePage().props.auth.user?.role === 'owner';

    return (
        <>
            <Head title={establishment.name} />
            {isOwner && (
                <Link
                    href="/establishments"
                    className="inline-flex items-center gap-1.5 text-sm text-ink-muted hover:text-ink"
                >
                    <Icon icon={ArrowLeft} />
                    Établissements
                </Link>
            )}
            <PageHeader
                title={establishment.name}
                actions={
                    <Badge tone={establishment.is_active ? 'success' : 'neutral'}>
                        {establishment.is_active ? 'Ouvert' : 'Fermé'}
                    </Badge>
                }
            />
            <DetailList
                items={[
                    { label: 'Ville', value: establishment.city },
                    { label: 'Adresse', value: establishment.address },
                    { label: 'Téléphone', value: establishment.phone },
                ]}
            />
            <Card className="p-5">
                <h2 className="text-base font-semibold text-ink">Modifier l'établissement</h2>
                <Form
                    action={`/establishments/${establishment.id}`}
                    method="patch"
                    className="mt-4 grid gap-4 sm:grid-cols-2"
                >
                    {({ errors, processing }) => (
                        <>
                            <Field
                                label="Nom"
                                name="name"
                                required
                                maxLength={255}
                                defaultValue={establishment.name}
                                disabled={!canWrite}
                                error={errors.name}
                            />
                            <Field
                                label="Ville"
                                name="city"
                                maxLength={255}
                                defaultValue={establishment.city ?? ''}
                                disabled={!canWrite}
                                error={errors.city}
                            />
                            <Field
                                label="Adresse"
                                name="address"
                                maxLength={255}
                                defaultValue={establishment.address ?? ''}
                                disabled={!canWrite}
                                error={errors.address}
                            />
                            <Field
                                label="Téléphone"
                                name="phone"
                                type="tel"
                                maxLength={50}
                                defaultValue={establishment.phone ?? ''}
                                disabled={!canWrite}
                                error={errors.phone}
                            />
                            <SelectField
                                label="État"
                                name="is_active"
                                defaultValue={establishment.is_active ? '1' : '0'}
                                disabled={!canWrite}
                                error={errors.is_active}
                            >
                                <option value="1">Ouvert</option>
                                <option value="0">Fermé</option>
                            </SelectField>
                            <div className="sm:col-span-2">
                                <Button type="submit" icon={Save} disabled={!canWrite || processing}>
                                    {processing ? 'Enregistrement…' : 'Enregistrer'}
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}

EstablishmentShow.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
