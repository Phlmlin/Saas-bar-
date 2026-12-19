import { Form, Head } from '@inertiajs/react';
import { ArrowLeft, LockKeyhole } from 'lucide-react';
import type { ReactNode } from 'react';

import { AmountField } from '@/components/shifts/AmountField';
import { Banner } from '@/components/ui/Banner';
import { Button, ButtonLink } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import TerrainLayout from '@/layouts/TerrainLayout';
import { formatDateTime } from '@/lib/dates';
import type { OpenTill } from '@/types/shifts';

interface Props {
    shift: OpenTill;
}

/**
 * The blind count. This page never receives an expected amount: the gap is worked out by the
 * server once the count is recorded, and shown on the recap that follows.
 */
export default function ShiftClose({ shift }: Props) {
    return (
        <>
            <Head title="Clôture de caisse" />
            <div className="flex flex-col gap-1">
                <ButtonLink href="/terrain" variant="ghost" size="sm" icon={ArrowLeft} className="self-start">
                    Retour
                </ButtonLink>
                <h1 className="text-xl font-semibold">Clôture de caisse</h1>
                <p className="text-sm text-ink-muted">
                    Caisse ouverte le {formatDateTime(shift.opened_at)}
                    {shift.opened_by && ` par ${shift.opened_by}`}. Comptez le contenu réel avant de valider : le
                    montant attendu ne s'affiche qu'après la clôture.
                </p>
            </div>
            <Card className="mx-auto w-full max-w-2xl p-5">
                <Form action={`/shifts/${shift.id}/closure`} method="post" className="flex flex-col gap-5">
                    {({ errors, processing }) => (
                        <>
                            {errors.shift && <Banner tone="danger">{errors.shift}</Banner>}
                            <AmountField
                                label="Espèces comptées"
                                name="declared_cash_xaf"
                                required
                                autoFocus
                                error={errors.declared_cash_xaf}
                            />
                            <AmountField
                                label="Total Airtel Money et Moov Money"
                                name="declared_mobile_money_xaf"
                                required
                                error={errors.declared_mobile_money_xaf}
                            />
                            <AmountField
                                label="Total carte bancaire"
                                name="declared_card_xaf"
                                required
                                error={errors.declared_card_xaf}
                            />
                            <div className="flex flex-col gap-1.5">
                                <label htmlFor="closing_note" className="text-base font-medium text-ink">
                                    Commentaire <span className="font-normal text-ink-subtle">(facultatif)</span>
                                </label>
                                <textarea
                                    id="closing_note"
                                    name="closing_note"
                                    rows={3}
                                    maxLength={1000}
                                    aria-invalid={errors.closing_note ? true : undefined}
                                    className="rounded-control border border-line-strong bg-surface px-3 py-2 text-base text-ink focus:border-primary focus:ring-2 focus:ring-primary/20 focus:outline-none"
                                />
                                {errors.closing_note && (
                                    <p className="text-sm text-danger-ink">{errors.closing_note}</p>
                                )}
                            </div>
                            <Button type="submit" size="touch" icon={LockKeyhole} disabled={processing}>
                                {processing ? 'Validation…' : 'Valider la clôture'}
                            </Button>
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}

ShiftClose.layout = (page: ReactNode) => <TerrainLayout>{page}</TerrainLayout>;
