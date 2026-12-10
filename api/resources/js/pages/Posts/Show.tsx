import { Head, Link } from '@inertiajs/react';

import PublishedBadge from '../../components/PublishedBadge';
import TaskList from '../../components/TaskList';
import AppLayout from '../../layouts/AppLayout';
import type { Abilities } from '../../types/auth';
import type { Post } from '../../types/post';

export default function Show({ post, can }: { post: Post; can: Abilities }) {
    return (
        <AppLayout>
            <Head title={post.title} />

            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-xl font-semibold">{post.title}</h1>
                <div className="flex items-center gap-3 text-sm">
                    {can.update && (
                        <Link
                            href={`/posts/${post.id}/edit`}
                            className="rounded-md border border-gray-300 px-3 py-1.5 hover:bg-gray-50"
                        >
                            Edit
                        </Link>
                    )}
                    {can.delete && (
                        <Link
                            href={`/posts/${post.id}`}
                            method="delete"
                            as="button"
                            onBefore={() => confirm('Delete this post?')}
                            className="rounded-md border border-red-300 px-3 py-1.5 text-red-700 hover:bg-red-50"
                        >
                            Delete
                        </Link>
                    )}
                </div>
            </div>

            <dl className="grid max-w-2xl grid-cols-[8rem_1fr] gap-y-3 rounded-md border border-gray-200 bg-white p-4 text-sm">
                <dt className="text-gray-500">Author</dt>
                <dd>{post.author?.name}</dd>
                <dt className="text-gray-500">Slug</dt>
                <dd>{post.slug}</dd>
                <dt className="text-gray-500">State</dt>
                <dd>
                    <PublishedBadge post={post} />
                </dd>
                <dt className="text-gray-500">Published at</dt>
                <dd>{post.published_at ?? '—'}</dd>
                <dt className="text-gray-500">Body</dt>
                <dd className="whitespace-pre-line">{post.body}</dd>
            </dl>

            <h2 className="mb-3 mt-8 text-sm font-semibold">Featured products</h2>
            {post.products && post.products.length > 0 ? (
                <ol className="max-w-2xl divide-y divide-gray-100 rounded-md border border-gray-200 bg-white text-sm">
                    {post.products.map((product) => (
                        <li key={product.id} className="flex gap-3 px-4 py-2">
                            <span className="w-6 text-gray-400">{product.join.position}.</span>
                            <div>
                                <Link href={`/products/${product.id}`} className="font-medium hover:underline">
                                    {product.name}
                                </Link>
                                {product.join.note && <p className="text-gray-500">{product.join.note}</p>}
                            </div>
                        </li>
                    ))}
                </ol>
            ) : (
                <p className="text-sm text-gray-400">No products featured.</p>
            )}

            <TaskList tasks={post.tasks} type="post" id={post.id} />

            <Link href="/posts" className="mt-6 inline-block text-sm text-gray-700 hover:text-gray-900">
                Back to posts
            </Link>
        </AppLayout>
    );
}
