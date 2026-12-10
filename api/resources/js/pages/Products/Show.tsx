import { Head, Link } from '@inertiajs/react';

import StatusBadge from '../../components/StatusBadge';
import TaskList from '../../components/TaskList';
import AppLayout from '../../layouts/AppLayout';
import type { Abilities } from '../../types/auth';
import type { Product } from '../../types/product';

export default function Show({ product, can }: { product: Product; can: Abilities }) {
    return (
        <AppLayout>
            <Head title={product.name} />

            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-xl font-semibold">{product.name}</h1>
                <div className="flex items-center gap-3 text-sm">
                    {can.update && (
                        <Link
                            href={`/products/${product.id}/edit`}
                            className="rounded-md border border-gray-300 px-3 py-1.5 hover:bg-gray-50"
                        >
                            Edit
                        </Link>
                    )}
                    {can.delete && (
                        <Link
                            href={`/products/${product.id}`}
                            method="delete"
                            as="button"
                            onBefore={() => confirm('Delete this product?')}
                            className="rounded-md border border-red-300 px-3 py-1.5 text-red-700 hover:bg-red-50"
                        >
                            Delete
                        </Link>
                    )}
                </div>
            </div>

            <dl className="grid max-w-xl grid-cols-[8rem_1fr] gap-y-3 rounded-md border border-gray-200 bg-white p-4 text-sm">
                <dt className="text-gray-500">Slug</dt>
                <dd>{product.slug}</dd>
                <dt className="text-gray-500">Price</dt>
                <dd>${product.price}</dd>
                <dt className="text-gray-500">Stock</dt>
                <dd>{product.stock}</dd>
                <dt className="text-gray-500">Status</dt>
                <dd>
                    <StatusBadge status={product.status} />
                </dd>
                <dt className="text-gray-500">Description</dt>
                <dd className="whitespace-pre-line">{product.description ?? '—'}</dd>
            </dl>

            <h2 className="mb-3 mt-8 text-sm font-semibold">Featured in</h2>
            {product.posts && product.posts.length > 0 ? (
                <ul className="max-w-xl divide-y divide-gray-100 rounded-md border border-gray-200 bg-white text-sm">
                    {product.posts.map((post) => (
                        <li key={post.id} className="px-4 py-2">
                            <Link href={`/posts/${post.id}`} className="font-medium hover:underline">
                                {post.title}
                            </Link>
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="text-sm text-gray-400">No posts feature this product.</p>
            )}

            <TaskList tasks={product.tasks} type="product" id={product.id} />

            <Link href="/products" className="mt-6 inline-block text-sm text-gray-700 hover:text-gray-900">
                Back to products
            </Link>
        </AppLayout>
    );
}
