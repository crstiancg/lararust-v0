import { Head } from '@inertiajs/react';

import PostForm from '../../components/PostForm';
import AppLayout from '../../layouts/AppLayout';
import type { Option, Post } from '../../types/post';

interface Props {
    post: Post;
    products: Option[];
}

export default function Edit({ post, products }: Props) {
    return (
        <AppLayout>
            <Head title={`Edit ${post.title}`} />

            <h1 className="mb-6 text-xl font-semibold">Edit {post.title}</h1>

            <PostForm
                action={`/posts/${post.id}`}
                method="put"
                products={products}
                post={post}
                submitLabel="Save changes"
            />
        </AppLayout>
    );
}
