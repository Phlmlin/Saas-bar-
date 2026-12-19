import { unitName } from '@/components/stock/stockLevel';
import { SelectField } from '@/components/ui/SelectField';
import { formatQuantity } from '@/lib/format';
import type { Product } from '@/types/catalog';

interface Props {
    products: Product[];
    value: string;
    onChange: (value: string) => void;
    error?: string;
}

/** The site's products on sale, each with its current stock. */
export function ProductSelect({ products, value, onChange, error }: Props) {
    return (
        <SelectField
            label="Produit"
            name="product_id"
            required
            value={value}
            onChange={(event) => onChange(event.target.value)}
            error={error}
        >
            <option value="" disabled>
                Choisir un produit
            </option>
            {products.map((product) => (
                <option key={product.id} value={product.id}>
                    {product.name} ({formatQuantity(product.stock_quantity)}{' '}
                    {unitName(product.stock_unit, product.stock_quantity)} en stock)
                </option>
            ))}
        </SelectField>
    );
}
