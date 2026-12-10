import { Form, Head, Link } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import StatusBadge from '../../components/StatusBadge';
import AppLayout from '../../layouts/AppLayout';
import type { Paginated } from '../../types/pagination';
import type { Product, ProductStatus } from '../../types/product';

interface Props {
    products: Paginated<Product>;
    filters: { search: string; status: ProductStatus | null };
    can_create: boolean;
}

export default function Index({ products, filters, can_create }: Props) {
    return (
        <AppLayout>
            <Head title="Products" />

            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-xl font-semibold">Products</h1>
                {can_create && (
                    <Link
                        href="/products/create"
                        className="rounded-md border border-gray-900 bg-gray-900 px-3 py-1.5 text-sm text-white hover:bg-gray-700"
                    >
                        New product
                    </Link>
                )}
            </div>

            <Form action="/products" method="get" className="mb-4 flex gap-2 text-sm">
                <input
                    name="search"
                    placeholder="Search by name"
                    defaultValue={filters.search}
                    className="rounded-md border border-gray-300 bg-white px-3 py-1.5"
                />
                <select
                    name="status"
                    defaultValue={filters.status ?? ''}
                    className="rounded-md border border-gray-300 bg-white px-3 py-1.5"
                >
                    <option value="">All statuses</option>
                    <option value="draft">Draft</option>
                    <option value="active">Active</option>
                    <option value="archived">Archived</option>
                </select>
                <button type="submit" className="rounded-md border border-gray-300 px-3 py-1.5 hover:bg-gray-50">
                    Filter
                </button>
            </Form>

            <div className="overflow-hidden rounded-md border border-gray-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-gray-200 bg-gray-50 text-gray-500">
                        <tr>
                            <th className="px-4 py-2 font-medium">Name</th>
                            <th className="px-4 py-2 font-medium">Price</th>
                            <th className="px-4 py-2 font-medium">Stock</th>
                            <th className="px-4 py-2 font-medium">Status</th>
                            <th className="px-4 py-2 font-medium">Open tasks</th>
                            <th className="px-4 py-2" />
                        </tr>
                    </thead>
                    <tbody>
                        {products.data.length === 0 && (
                            <tr>
                                <td colSpan={6} className="px-4 py-6 text-center text-gray-400">
                                    No products found.
                                </td>
                            </tr>
                        )}
                        {products.data.map((product) => (
                            <tr key={product.id} className="border-b border-gray-100 last:border-0">
                                <td className="px-4 py-2">
                                    <Link href={`/products/${product.id}`} className="font-medium hover:underline">
                                        {product.name}
                                    </Link>
                                </td>
                                <td className="px-4 py-2">${product.price}</td>
                                <td className="px-4 py-2">{product.stock}</td>
                                <td className="px-4 py-2">
                                    <StatusBadge status={product.status} />
                                </td>
                                <td className="px-4 py-2">{product.open_tasks_count ?? 0}</td>
                                <td className="flex justify-end gap-3 px-4 py-2">
                                    {product.can?.update && (
                                        <Link
                                            href={`/products/${product.id}/edit`}
                                            className="text-gray-700 hover:text-gray-900"
                                        >
                                            Edit
                                        </Link>
                                    )}
                                    {product.can?.delete && (
                                        <Link
                                            href={`/products/${product.id}`}
                                            method="delete"
                                            as="button"
                                            onBefore={() => confirm(`Delete ${product.name}?`)}
                                            className="text-red-700 hover:text-red-900"
                                        >
                                            Delete
                                        </Link>
                                    )}
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            <div className="mt-4 flex items-center justify-between text-sm text-gray-500">
                <span>{products.total} products</span>
                <Pagination links={products.links} />
            </div>
        </AppLayout>
    );
}
