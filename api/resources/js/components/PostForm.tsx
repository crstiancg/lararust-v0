import { Form, Link } from '@inertiajs/react';
import { useRef, useState } from 'react';

import type { Option, Post } from '../types/post';

interface Props {
    action: string;
    method: 'post' | 'put';
    products: Option[];
    post?: Post;
    submitLabel: string;
}

interface Row {
    key: number;
    product_id: string;
    position: string;
    note: string;
}

const inputClass = 'w-full rounded-md border border-gray-300 bg-white px-3 py-1.5 text-sm';

export default function PostForm({ action, method, products, post, submitLabel }: Props) {
    const nextKey = useRef(0);
    const newKey = () => nextKey.current++;

    const [rows, setRows] = useState<Row[]>(() =>
        (post?.products ?? []).map((product) => ({
            key: newKey(),
            product_id: String(product.id),
            position: String(product.join.position),
            note: product.join.note ?? '',
        })),
    );

    const addRow = () =>
        setRows((current) => [
            ...current,
            { key: newKey(), product_id: '', position: String(current.length + 1), note: '' },
        ]);
    const removeRow = (key: number) => setRows((current) => current.filter((row) => row.key !== key));

    return (
        <Form action={action} method={method} className="flex max-w-2xl flex-col gap-4">
            {({ errors, processing }) => (
                <>
                    <Field label="Title" error={errors.title}>
                        <input name="title" defaultValue={post?.title} className={inputClass} />
                    </Field>

                    <Field label="Slug" error={errors.slug}>
                        <input name="slug" defaultValue={post?.slug} className={inputClass} />
                    </Field>

                    <Field label="Body" error={errors.body}>
                        <textarea name="body" rows={8} defaultValue={post?.body} className={inputClass} />
                    </Field>

                    <Field label="Publish at (UTC, leave empty for a draft)" error={errors.published_at}>
                        <input
                            name="published_at"
                            type="datetime-local"
                            defaultValue={post?.published_at?.slice(0, 16) ?? ''}
                            className={inputClass}
                        />
                    </Field>

                    <fieldset className="flex flex-col gap-3 rounded-md border border-gray-200 bg-white p-4">
                        <legend className="px-1 text-sm font-medium">Featured products</legend>

                        {errors.products && <span className="text-xs text-red-600">{errors.products}</span>}

                        {rows.length === 0 && <p className="text-sm text-gray-400">No products featured.</p>}

                        {rows.map((row, index) => (
                            <div key={row.key} className="grid grid-cols-[1fr_5rem_1fr_auto] items-start gap-2">
                                <Field label="Product" error={errors[`products.${index}.product_id`]}>
                                    <select
                                        name={`products[${index}][product_id]`}
                                        defaultValue={row.product_id}
                                        className={inputClass}
                                    >
                                        <option value="">Select a product</option>
                                        {products.map((product) => (
                                            <option key={product.id} value={product.id}>
                                                {product.name}
                                            </option>
                                        ))}
                                    </select>
                                </Field>

                                <Field label="Position" error={errors[`products.${index}.position`]}>
                                    <input
                                        name={`products[${index}][position]`}
                                        type="number"
                                        min={1}
                                        defaultValue={row.position}
                                        className={inputClass}
                                    />
                                </Field>

                                <Field label="Note" error={errors[`products.${index}.note`]}>
                                    <input
                                        name={`products[${index}][note]`}
                                        defaultValue={row.note}
                                        className={inputClass}
                                    />
                                </Field>

                                <button
                                    type="button"
                                    onClick={() => removeRow(row.key)}
                                    className="mt-6 text-sm text-red-700 hover:text-red-900"
                                >
                                    Remove
                                </button>
                            </div>
                        ))}

                        <button
                            type="button"
                            onClick={addRow}
                            className="self-start rounded-md border border-gray-300 px-3 py-1.5 text-sm hover:bg-gray-50"
                        >
                            Add product
                        </button>
                    </fieldset>

                    <div className="flex items-center gap-3">
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md border border-gray-900 bg-gray-900 px-3 py-1.5 text-sm text-white hover:bg-gray-700 disabled:opacity-50"
                        >
                            {processing ? 'Saving...' : submitLabel}
                        </button>
                        <Link href="/posts" className="text-sm text-gray-700 hover:text-gray-900">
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
