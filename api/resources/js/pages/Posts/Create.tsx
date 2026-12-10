import { Head } from '@inertiajs/react';

import PostForm from '../../components/PostForm';
import AppLayout from '../../layouts/AppLayout';
import type { Option } from '../../types/post';

export default function Create({ products }: { products: Option[] }) {
    return (
        <AppLayout>
            <Head title="New post" />

            <h1 className="mb-6 text-xl font-semibold">New post</h1>

            <PostForm action="/posts" method="post" products={products} submitLabel="Create post" />
        </AppLayout>
    );
}
