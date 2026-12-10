import { Form, Head, Link } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import PublishedBadge from '../../components/PublishedBadge';
import AppLayout from '../../layouts/AppLayout';
import type { Paginated } from '../../types/pagination';
import type { Post, PostFilter } from '../../types/post';

interface Props {
    posts: Paginated<Post>;
    filters: { search: string; status: PostFilter | null };
    can_create: boolean;
}

export default function Index({ posts, filters, can_create }: Props) {
    return (
        <AppLayout>
            <Head title="Posts" />

            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-xl font-semibold">Posts</h1>
                {can_create && (
                    <Link
                        href="/posts/create"
                        className="rounded-md border border-gray-900 bg-gray-900 px-3 py-1.5 text-sm text-white hover:bg-gray-700"
                    >
                        New post
                    </Link>
                )}
            </div>

            <Form action="/posts" method="get" className="mb-4 flex gap-2 text-sm">
                <input
                    name="search"
                    placeholder="Search by title"
                    defaultValue={filters.search}
                    className="rounded-md border border-gray-300 bg-white px-3 py-1.5"
                />
                <select
                    name="status"
                    defaultValue={filters.status ?? ''}
                    className="rounded-md border border-gray-300 bg-white px-3 py-1.5"
                >
                    <option value="">All posts</option>
                    <option value="published">Published</option>
                    <option value="draft">Draft</option>
                </select>
                <button type="submit" className="rounded-md border border-gray-300 px-3 py-1.5 hover:bg-gray-50">
                    Filter
                </button>
            </Form>

            <div className="overflow-hidden rounded-md border border-gray-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-gray-200 bg-gray-50 text-gray-500">
                        <tr>
                            <th className="px-4 py-2 font-medium">Title</th>
                            <th className="px-4 py-2 font-medium">Author</th>
                            <th className="px-4 py-2 font-medium">Products</th>
                            <th className="px-4 py-2 font-medium">Open tasks</th>
                            <th className="px-4 py-2 font-medium">State</th>
                            <th className="px-4 py-2" />
                        </tr>
                    </thead>
                    <tbody>
                        {posts.data.length === 0 && (
                            <tr>
                                <td colSpan={6} className="px-4 py-6 text-center text-gray-400">
                                    No posts found.
                                </td>
                            </tr>
                        )}
                        {posts.data.map((post) => (
                            <tr key={post.id} className="border-b border-gray-100 last:border-0">
                                <td className="px-4 py-2">
                                    <Link href={`/posts/${post.id}`} className="font-medium hover:underline">
                                        {post.title}
                                    </Link>
                                </td>
                                <td className="px-4 py-2">{post.author?.name}</td>
                                <td className="px-4 py-2">{post.products_count ?? 0}</td>
                                <td className="px-4 py-2">{post.open_tasks_count ?? 0}</td>
                                <td className="px-4 py-2">
                                    <PublishedBadge post={post} />
                                </td>
                                <td className="flex justify-end gap-3 px-4 py-2">
                                    {post.can?.update && (
                                        <Link
                                            href={`/posts/${post.id}/edit`}
                                            className="text-gray-700 hover:text-gray-900"
                                        >
                                            Edit
                                        </Link>
                                    )}
                                    {post.can?.delete && (
                                        <Link
                                            href={`/posts/${post.id}`}
                                            method="delete"
                                            as="button"
                                            onBefore={() => confirm(`Delete ${post.title}?`)}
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
                <span>{posts.total} posts</span>
                <Pagination links={posts.links} />
            </div>
        </AppLayout>
    );
}
