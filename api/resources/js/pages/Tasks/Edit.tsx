import { Head } from '@inertiajs/react';

import TaskForm from '../../components/TaskForm';
import AppLayout from '../../layouts/AppLayout';
import type { Option } from '../../types/post';
import type { PostOption, Task } from '../../types/task';

interface Props {
    task: Task;
    users: Option[];
    posts: PostOption[];
    products: Option[];
}

export default function Edit({ task, users, posts, products }: Props) {
    return (
        <AppLayout>
            <Head title={`Edit ${task.title}`} />

            <h1 className="mb-6 text-xl font-semibold">Edit {task.title}</h1>

            <TaskForm
                action={`/tasks/${task.id}`}
                method="put"
                users={users}
                posts={posts}
                products={products}
                task={task}
                submitLabel="Save changes"
            />
        </AppLayout>
    );
}
