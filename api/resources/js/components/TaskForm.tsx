import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import type { Option } from '../types/post';
import type { PostOption, Prefill, Task, TaskableType } from '../types/task';

interface Props {
    action: string;
    method: 'post' | 'put';
    users: Option[];
    posts: PostOption[];
    products: Option[];
    task?: Task;
    prefill?: Prefill;
    submitLabel: string;
}

const inputClass = 'w-full rounded-md border border-gray-300 bg-white px-3 py-1.5 text-sm';

export default function TaskForm({ action, method, users, posts, products, task, prefill, submitLabel }: Props) {
    const [type, setType] = useState<TaskableType | ''>(task?.taskable_type ?? prefill?.taskable_type ?? '');
    const initialId = task?.taskable_id ?? (prefill?.taskable_id || '');

    const items =
        type === 'post'
            ? posts.map((p) => ({ id: p.id, label: p.title }))
            : products.map((p) => ({ id: p.id, label: p.name }));

    return (
        <Form action={action} method={method} className="flex max-w-2xl flex-col gap-4">
            {({ errors, processing }) => (
                <>
                    <Field label="Title" error={errors.title}>
                        <input name="title" defaultValue={task?.title} className={inputClass} />
                    </Field>

                    <Field label="Description" error={errors.description}>
                        <textarea
                            name="description"
                            rows={4}
                            defaultValue={task?.description ?? ''}
                            className={inputClass}
                        />
                    </Field>

                    <div className="grid grid-cols-2 gap-4">
                        <Field label="Related to" error={errors.taskable_type}>
                            <select
                                name="taskable_type"
                                value={type}
                                onChange={(event) => setType(event.target.value as TaskableType | '')}
                                className={inputClass}
                            >
                                <option value="">Select a type</option>
                                <option value="post">Post</option>
                                <option value="product">Product</option>
                            </select>
                        </Field>

                        <Field label="Item" error={errors.taskable_id}>
                            <select
                                key={type}
                                name="taskable_id"
                                defaultValue={
                                    task?.taskable_type === type || prefill?.taskable_type === type ? initialId : ''
                                }
                                className={inputClass}
                            >
                                <option value="">{type === '' ? 'Select a type first' : 'Select an item'}</option>
                                {items.map((item) => (
                                    <option key={item.id} value={item.id}>
                                        {item.label}
                                    </option>
                                ))}
                            </select>
                        </Field>
                    </div>

                    <div className="grid grid-cols-2 gap-4">
                        <Field label="Status" error={errors.status}>
                            <select name="status" defaultValue={task?.status ?? 'pending'} className={inputClass}>
                                <option value="pending">Pending</option>
                                <option value="in_progress">In progress</option>
                                <option value="done">Done</option>
                            </select>
                        </Field>

                        <Field label="Priority" error={errors.priority}>
                            <select name="priority" defaultValue={task?.priority ?? 'medium'} className={inputClass}>
                                <option value="low">Low</option>
                                <option value="medium">Medium</option>
                                <option value="high">High</option>
                            </select>
                        </Field>
                    </div>

                    <div className="grid grid-cols-2 gap-4">
                        <Field label="Assignee" error={errors.user_id}>
                            <select name="user_id" defaultValue={task?.user_id ?? ''} className={inputClass}>
                                <option value="">Unassigned</option>
                                {users.map((user) => (
                                    <option key={user.id} value={user.id}>
                                        {user.name}
                                    </option>
                                ))}
                            </select>
                        </Field>

                        <Field label="Due date" error={errors.due_date}>
                            <input
                                name="due_date"
                                type="date"
                                defaultValue={task?.due_date ?? ''}
                                className={inputClass}
                            />
                        </Field>
                    </div>

                    <div className="flex items-center gap-3">
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md border border-gray-900 bg-gray-900 px-3 py-1.5 text-sm text-white hover:bg-gray-700 disabled:opacity-50"
                        >
                            {processing ? 'Saving...' : submitLabel}
                        </button>
                        <Link href="/tasks" className="text-sm text-gray-700 hover:text-gray-900">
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
