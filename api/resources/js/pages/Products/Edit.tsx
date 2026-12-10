import { Head } from '@inertiajs/react';

import ProductForm from '../../components/ProductForm';
import AppLayout from '../../layouts/AppLayout';
import type { Product } from '../../types/product';

export default function Edit({ product }: { product: Product }) {
    return (
        <AppLayout>
            <Head title={`Edit ${product.name}`} />

            <h1 className="mb-6 text-xl font-semibold">Edit {product.name}</h1>

            <ProductForm action={`/products/${product.id}`} method="put" product={product} submitLabel="Save changes" />
        </AppLayout>
    );
}
