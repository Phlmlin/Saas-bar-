import { Form, Head, usePage } from '@inertiajs/react';
import { LogIn } from 'lucide-react';
import type { ReactNode } from 'react';

import { Banner } from '@/components/ui/Banner';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Field } from '@/components/ui/Field';
import AuthLayout from '@/layouts/AuthLayout';

export default function Login() {
    const { status } = usePage().props;

    return (
        <>
            <Head title="Connexion" />
            <Card className="flex flex-col gap-6 p-6 shadow-sm">
                <div className="flex flex-col gap-1">
                    <h1 className="text-lg font-semibold tracking-tight">Connexion</h1>
                    <p className="text-sm text-ink-muted">Accédez à l'espace de votre établissement.</p>
                </div>

                {status && <Banner tone="success">{status}</Banner>}

                <Form action="/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                    {({ errors, processing }) => (
                        <>
                            <Field
                                label="Adresse e-mail"
                                name="email"
                                type="email"
                                autoComplete="username"
                                autoFocus
                                required
                                error={errors.email}
                            />
                            <Field
                                label="Mot de passe"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                error={errors.password}
                            />
                            <label className="flex items-center gap-2 text-sm text-ink-muted">
                                <input
                                    type="checkbox"
                                    name="remember"
                                    value="1"
                                    className="size-4 rounded border-line-strong accent-primary"
                                />
                                Rester connecté sur cet appareil
                            </label>
                            <Button type="submit" icon={LogIn} disabled={processing} className="mt-2 w-full">
                                {processing ? 'Connexion…' : 'Se connecter'}
                            </Button>
                        </>
                    )}
                </Form>
            </Card>
            <p className="text-center text-xs text-ink-subtle">
                Sur une caisse partagée, ne cochez pas « Rester connecté ».
            </p>
        </>
    );
}

Login.layout = (page: ReactNode) => <AuthLayout>{page}</AuthLayout>;
