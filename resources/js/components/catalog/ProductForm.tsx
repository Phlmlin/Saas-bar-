import { Form } from '@inertiajs/react';
import { Save } from 'lucide-react';

import { Button } from '@/components/ui/Button';
import { Field } from '@/components/ui/Field';
import { SelectField } from '@/components/ui/SelectField';
import type { Category, Product } from '@/types/catalog';
import { destinationLabels, stockUnitLabels } from '@/types/catalog';

interface Props {
    action: string;
    method: 'post' | 'put';
    categories: Category[];
    stockUnits: string[];
    product?: Product;
}

/**
 * Prices are whole FCFA (no cents), so the amount fields only take integers. The current stock is
 * shown elsewhere and never edited here: only stock movements change it.
 */
export function ProductForm({ action, method, categories, stockUnits, product }: Props) {
    return (
        <Form action={action} method={method} className="grid gap-4 sm:grid-cols-2">
            {({ errors, processing }) => (
                <>
                    <Field label="Nom" name="name" required defaultValue={product?.name} error={errors.name} />
                    <SelectField
                        label="Catégorie"
                        name="category_id"
                        required
                        defaultValue={product ? String(product.category_id) : ''}
                        error={errors.category_id}
                    >
                        <option value="" disabled>
                            Choisir une catégorie
                        </option>
                        {categories.map((category) => (
                            <option key={category.id} value={category.id}>
                                {category.name}
                            </option>
                        ))}
                    </SelectField>
                    <Field
                        label="Prix de vente (FCFA)"
                        name="sale_price_xaf"
                        type="number"
                        inputMode="numeric"
                        min={0}
                        step={1}
                        required
                        defaultValue={product?.sale_price_xaf}
                        error={errors.sale_price_xaf}
                        className="tabular-nums"
                    />
                    <Field
                        label="Coût d'achat (FCFA)"
                        name="cost_price_xaf"
                        type="number"
                        inputMode="numeric"
                        min={0}
                        step={1}
                        required
                        defaultValue={product?.cost_price_xaf ?? 0}
                        error={errors.cost_price_xaf}
                        className="tabular-nums"
                    />
                    <SelectField
                        label="Destination"
                        name="destination"
                        required
                        defaultValue={product?.destination ?? 'bar'}
                        error={errors.destination}
                        hint="Où la commande est préparée."
                    >
                        {Object.entries(destinationLabels).map(([value, label]) => (
                            <option key={value} value={value}>
                                {label}
                            </option>
                        ))}
                    </SelectField>
                    <Field
                        label="Code produit"
                        name="sku"
                        defaultValue={product?.sku ?? ''}
                        error={errors.sku}
                        hint="Facultatif. Enregistré en majuscules, unique dans l'établissement."
                    />
                    <SelectField
                        label="Unité de stock"
                        name="stock_unit"
                        required
                        defaultValue={product?.stock_unit ?? stockUnits[0]}
                        error={errors.stock_unit}
                    >
                        {stockUnits.map((unit) => (
                            <option key={unit} value={unit}>
                                {stockUnitLabels[unit] ?? unit}
                            </option>
                        ))}
                    </SelectField>
                    <Field
                        label="Casier / carton"
                        name="pack_size"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        step={1}
                        required
                        defaultValue={product?.pack_size ?? 1}
                        error={errors.pack_size}
                        hint="Bouteilles ou unités par casier ou carton, par exemple 12 ou 24."
                        className="tabular-nums"
                    />
                    <Field
                        label="Verres par bouteille"
                        name="doses_per_unit"
                        type="number"
                        inputMode="numeric"
                        min={1}
                        max={1000}
                        step={1}
                        required
                        defaultValue={product?.doses_per_unit ?? 1}
                        error={errors.doses_per_unit}
                        hint="Pour un produit vendu au verre : chaque bouteille reçue ajoute ce nombre de verres au stock. Sinon, 1."
                        className="tabular-nums"
                    />
                    <Field
                        label="Stock faible — à recommander"
                        name="alert_threshold"
                        type="number"
                        inputMode="decimal"
                        min={0}
                        step="0.01"
                        required
                        defaultValue={product?.alert_threshold ?? '0'}
                        error={errors.alert_threshold}
                        hint="Niveau de stock en dessous duquel le produit est signalé."
                        className="tabular-nums"
                    />
                    {product && (
                        <SelectField
                            label="Vente"
                            name="is_active"
                            defaultValue={product.is_active ? '1' : '0'}
                            error={errors.is_active}
                        >
                            <option value="1">Proposé à la vente</option>
                            <option value="0">Retiré de la vente</option>
                        </SelectField>
                    )}
                    <div className="sm:col-span-2">
                        <Button type="submit" icon={Save} disabled={processing}>
                            {product ? 'Enregistrer' : 'Ajouter le produit'}
                        </Button>
                    </div>
                </>
            )}
        </Form>
    );
}
