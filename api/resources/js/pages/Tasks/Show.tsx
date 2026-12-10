import { Head, Link } from '@inertiajs/react';

import { PriorityBadge, TaskStatusBadge, TypeBadge } from '../../components/TaskBadges';
import AppLayout from '../../layouts/AppLayout';
import type { Task } from '../../types/task';
import { isOverdue, taskableHref, taskableName } from '../../types/task';

export default function Show({ task }: { task: Task }) {
    return (
        <AppLayout>
            <Head title={task.title} />

            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-xl font-semibold">{task.title}</h1>
                <div className="flex items-center gap-3 text-sm">
                    <Link
                        href={`/tasks/${task.id}/edit`}
                        className="rounded-md border border-gray-300 px-3 py-1.5 hover:bg-gray-50"
                    >
                        Edit
                    </Link>
                    <Link
                        href={`/tasks/${task.id}`}
                        method="delete"
                        as="button"
                        onBefore={() => confirm('Delete this task?')}
                        className="rounded-md border border-red-300 px-3 py-1.5 text-red-700 hover:bg-red-50"
                    >
                        Delete
                    </Link>
                </div>
            </div>

            <dl className="grid max-w-2xl grid-cols-[8rem_1fr] gap-y-3 rounded-md border border-gray-200 bg-white p-4 text-sm">
                <dt className="text-gray-500">Related to</dt>
                <dd className="flex items-center gap-2">
                    <TypeBadge type={task.taskable_type} />
                    {task.taskable ? (
                        <Link href={taskableHref(task)} className="font-medium hover:underline">
                            {taskableName(task)}
                        </Link>
                    ) : (
                        <span className="text-gray-400">Deleted</span>
                    )}
                </dd>
                <dt className="text-gray-500">Assignee</dt>
                <dd>{task.assignee?.name ?? 'Unassigned'}</dd>
                <dt className="text-gray-500">Status</dt>
                <dd>
                    <TaskStatusBadge status={task.status} />
                </dd>
                <dt className="text-gray-500">Priority</dt>
                <dd>
                    <PriorityBadge priority={task.priority} />
                </dd>
                <dt className="text-gray-500">Due date</dt>
                <dd className={isOverdue(task) ? 'font-medium text-red-700' : ''}>
                    {task.due_date ?? '—'}
                    {isOverdue(task) && ' (overdue)'}
                </dd>
                <dt className="text-gray-500">Completed at</dt>
                <dd>{task.completed_at ?? '—'}</dd>
                <dt className="text-gray-500">Description</dt>
                <dd className="whitespace-pre-line">{task.description ?? '—'}</dd>
            </dl>

            <Link href="/tasks" className="mt-6 inline-block text-sm text-gray-700 hover:text-gray-900">
                Back to tasks
            </Link>
        </AppLayout>
    );
}
