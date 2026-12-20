import { Form, Head, Link } from '@inertiajs/react';
import { ArrowLeft, Building2 } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Field } from '@/components/ui/Field';
import { Icon } from '@/components/ui/Icon';
import { PageHeader } from '@/components/ui/PageHeader';
import { SelectField } from '@/components/ui/SelectField';
import AdminLayout from '@/layouts/AdminLayout';

export default function AdminOrganizationsCreate() {
    return (
        <>
            <Head title="Nouvelle organisation" />
            <Link
                href="/admin/organizations"
                className="inline-flex items-center gap-1.5 text-sm text-ink-muted hover:text-ink"
            >
                <Icon icon={ArrowLeft} />
                Organisations
            </Link>
            <PageHeader
                title="Nouvelle organisation"
                description="Créez un client et son compte propriétaire pour lui permettre de se connecter."
            />
            <Card className="p-5">
                <Form action="/admin/organizations" method="post" className="grid gap-4 sm:grid-cols-2">
                    {({ errors, processing }) => (
                        <>
                            <div className="sm:col-span-2">
                                <h2 className="text-sm font-semibold text-ink">Organisation</h2>
                            </div>
                            <Field
                                label="Nom de l'organisation"
                                name="name"
                                required
                                maxLength={255}
                                placeholder="Ex. Groupe Le Maquis"
                                error={errors.name}
                            />
                            <Field
                                label="Nom du propriétaire"
                                name="owner_name"
                                required
                                maxLength={255}
                                placeholder="Ex. Awa Nzé"
                                error={errors.owner_name}
                            />
                            <Field
                                label="Téléphone"
                                name="phone"
                                type="tel"
                                maxLength={50}
                                placeholder="+241 77 12 34 56"
                                error={errors.phone}
                            />
                            <Field
                                label="E-mail de l'organisation (facultatif)"
                                name="email"
                                type="email"
                                maxLength={255}
                                placeholder="contact@etablissement.ga"
                                error={errors.email}
                            />
                            <SelectField
                                label="Statut initial"
                                name="status"
                                defaultValue="trial"
                                error={errors.status}
                            >
                                <option value="trial">Essai</option>
                                <option value="active">Actif</option>
                            </SelectField>
                            <Field
                                label="Établissements inclus"
                                name="max_establishments"
                                type="number"
                                inputMode="numeric"
                                min={1}
                                max={1000}
                                step={1}
                                required
                                defaultValue={1}
                                error={errors.max_establishments}
                                className="tabular-nums"
                            />
                            <div className="border-t border-line pt-4 sm:col-span-2">
                                <h2 className="text-sm font-semibold text-ink">Compte propriétaire</h2>
                            </div>
                            <Field
                                label="Adresse e-mail de connexion"
                                name="owner_email"
                                type="email"
                                required
                                maxLength={255}
                                placeholder="proprietaire@exemple.ga"
                                error={errors.owner_email}
                            />
                            <Field
                                label="Mot de passe initial"
                                name="owner_password"
                                type="password"
                                required
                                minLength={8}
                                autoComplete="new-password"
                                hint="8 caractères minimum."
                                error={errors.owner_password}
                            />
                            <div className="flex flex-wrap items-center justify-end gap-3 border-t border-line pt-4 sm:col-span-2">
                                <Button type="submit" icon={Building2} disabled={processing}>
                                    {processing ? 'Création…' : "Créer l'organisation"}
                                </Button>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}

AdminOrganizationsCreate.layout = (page: ReactNode) => <AdminLayout>{page}</AdminLayout>;
