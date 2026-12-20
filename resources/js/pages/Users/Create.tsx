import { Form, Head, Link } from '@inertiajs/react';
import { ArrowLeft, UserPlus } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Field } from '@/components/ui/Field';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import { SelectField } from '@/components/ui/SelectField';
import PilotageLayout from '@/layouts/PilotageLayout';
import { roleLabels } from '@/lib/roles';
import type { EstablishmentSummary, Role } from '@/types';

interface Props {
    establishments: EstablishmentSummary[];
    /** The roles this user may give: every local role for an owner, floor roles for a manager. */
    roles: Role[];
}

export default function UserCreate({ establishments, roles }: Props) {
    return (
        <>
            <Head title="Ajouter un employé" />
            <Link href="/users" className="inline-flex items-center gap-1.5 text-sm text-ink-muted hover:text-ink">
                <Icon icon={ArrowLeft} />
                Équipe
            </Link>
            <PageHeader
                title="Ajouter un employé"
                description="Le compte se connecte avec son adresse e-mail. Le code secret du gérant se définit ensuite depuis sa fiche."
            />
            <Card className="p-5">
                <Form action="/users" method="post" resetOnError={['password']} className="grid gap-4 sm:grid-cols-2">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Nom complet" name="name" required error={errors.name} />
                            <Field label="Téléphone" name="phone" type="tel" error={errors.phone} />
                            <Field
                                label="Adresse e-mail"
                                name="email"
                                type="email"
                                autoComplete="off"
                                required
                                error={errors.email}
                            />
                            <Field
                                label="Mot de passe provisoire"
                                name="password"
                                type="password"
                                autoComplete="new-password"
                                minLength={8}
                                required
                                error={errors.password}
                                hint="8 caractères au minimum."
                            />
                            <SelectField label="Rôle" name="role" required defaultValue="" error={errors.role}>
                                <option value="" disabled>
                                    Choisir un rôle
                                </option>
                                {roles.map((role) => (
                                    <option key={role} value={role}>
                                        {roleLabels[role]}
                                    </option>
                                ))}
                            </SelectField>
                            <SelectField
                                label="Établissement"
                                name="establishment_id"
                                required
                                defaultValue={establishments.length === 1 ? String(establishments[0].id) : ''}
                                error={errors.establishment_id}
                            >
                                <option value="" disabled>
                                    Choisir un établissement
                                </option>
                                {establishments.map((site) => (
                                    <option key={site.id} value={site.id}>
                                        {site.name}
                                    </option>
                                ))}
                            </SelectField>
                            <div className="sm:col-span-2">
                                <Button type="submit" icon={UserPlus} disabled={processing}>
                                    Créer le compte
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}

UserCreate.layout = (page: ReactNode) => <PilotageLayout>{page}</PilotageLayout>;
