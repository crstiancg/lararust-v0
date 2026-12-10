import { Form, Link } from '@inertiajs/react';

import type { Product } from '../types/product';

interface Props {
    action: string;
    method: 'post' | 'put';
    product?: Product;
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-gray-300 bg-white px-3 py-1.5 text-sm';

export default function ProductForm({ action, method, product, submitLabel }: Props) {
    return (
        <Form action={action} method={method} className="flex max-w-xl flex-col gap-4">
            {({ errors, processing }) => (
                <>
                    <Field label="Name" error={errors.name}>
                        <input name="name" defaultValue={product?.name} className={inputClass} />
                    </Field>

                    <Field label="Slug" error={errors.slug}>
                        <input name="slug" defaultValue={product?.slug} className={inputClass} />
                    </Field>

                    <Field label="Description" error={errors.description}>
                        <textarea
                            name="description"
                            rows={4}
                            defaultValue={product?.description ?? ''}
                            className={inputClass}
                        />
                    </Field>

                    <div className="grid grid-cols-2 gap-4">
                        <Field label="Price" error={errors.price}>
                            <input
                                name="price"
                                inputMode="decimal"
                                defaultValue={product?.price}
                                className={inputClass}
                            />
                        </Field>

                        <Field label="Stock" error={errors.stock}>
                            <input
                                name="stock"
                                type="number"
                                min={0}
                                defaultValue={product?.stock ?? 0}
                                className={inputClass}
                            />
                        </Field>
                    </div>

                    <Field label="Status" error={errors.status}>
                        <select name="status" defaultValue={product?.status ?? 'draft'} className={inputClass}>
                            <option value="draft">Draft</option>
                            <option value="active">Active</option>
                            <option value="archived">Archived</option>
                        </select>
                    </Field>

                    <div className="flex items-center gap-3">
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md border border-gray-900 bg-gray-900 px-3 py-1.5 text-sm text-white hover:bg-gray-700 disabled:opacity-50"
                        >
                            {processing ? 'Saving...' : submitLabel}
                        </button>
                        <Link href="/products" className="text-sm text-gray-700 hover:text-gray-900">
                            Cancel
                        </Link>
                    </div>
                </>
            )}
        </Form>
    );
}

function Field({ label, error, children }: { label: string; error?: string; children: React.ReactNode }) {
    return (
        <label className="flex flex-col gap-1 text-sm font-medium">
            {label}
            {children}
            {error && <span className="text-xs font-normal text-red-600">{error}</span>}
        </label>
    );
}
