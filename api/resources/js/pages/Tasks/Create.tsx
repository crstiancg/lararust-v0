import { Head } from '@inertiajs/react';

import TaskForm from '../../components/TaskForm';
import AppLayout from '../../layouts/AppLayout';
import type { Option } from '../../types/post';
import type { PostOption, Prefill } from '../../types/task';

interface Props {
    users: Option[];
    posts: PostOption[];
    products: Option[];
    prefill: Prefill;
}

export default function Create({ users, posts, products, prefill }: Props) {
    return (
        <AppLayout>
            <Head title="New task" />

            <h1 className="mb-6 text-xl font-semibold">New task</h1>

            <TaskForm
                action="/tasks"
                method="post"
                users={users}
                posts={posts}
                products={products}
                prefill={prefill}
                submitLabel="Create task"
            />
        </AppLayout>
    );
}
