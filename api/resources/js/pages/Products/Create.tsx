import { Head } from '@inertiajs/react';

import ProductForm from '../../components/ProductForm';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout>
            <Head title="New product" />

            <h1 className="mb-6 text-xl font-semibold">New product</h1>

            <ProductForm action="/products" method="post" submitLabel="Create product" />
        </AppLayout>
    );
}
