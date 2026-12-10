import { Form, Head, Link } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import { PriorityBadge, TaskStatusBadge, TypeBadge } from '../../components/TaskBadges';
import AppLayout from '../../layouts/AppLayout';
import type { Paginated } from '../../types/pagination';
import type { Task, TaskFilters } from '../../types/task';
import { isOverdue, taskableHref, taskableName } from '../../types/task';

interface Props {
    tasks: Paginated<Task>;
    filters: TaskFilters;
}

const selectClass = 'rounded-md border border-gray-300 bg-white px-3 py-1.5';

export default function Index({ tasks, filters }: Props) {
    return (
        <AppLayout>
            <Head title="Tasks" />

            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-xl font-semibold">Tasks</h1>
                <Link
                    href="/tasks/create"
                    className="rounded-md border border-gray-900 bg-gray-900 px-3 py-1.5 text-sm text-white hover:bg-gray-700"
                >
                    New task
                </Link>
            </div>

            <Form action="/tasks" method="get" className="mb-4 flex flex-wrap gap-2 text-sm">
                <input
                    name="search"
                    placeholder="Search by title"
                    defaultValue={filters.search}
                    className={selectClass}
                />
                <select name="status" defaultValue={filters.status ?? ''} className={selectClass}>
                    <option value="">Any status</option>
                    <option value="pending">Pending</option>
                    <option value="in_progress">In progress</option>
                    <option value="done">Done</option>
                </select>
                <select name="priority" defaultValue={filters.priority ?? ''} className={selectClass}>
                    <option value="">Any priority</option>
                    <option value="low">Low</option>
                    <option value="medium">Medium</option>
                    <option value="high">High</option>
                </select>
                <select name="type" defaultValue={filters.type ?? ''} className={selectClass}>
                    <option value="">Posts and products</option>
                    <option value="post">Posts</option>
                    <option value="product">Products</option>
                </select>
                <label className="flex items-center gap-2">
                    <input type="checkbox" name="mine" value="1" defaultChecked={filters.mine} />
                    Assigned to me
                </label>
                <button type="submit" className="rounded-md border border-gray-300 px-3 py-1.5 hover:bg-gray-50">
                    Filter
                </button>
            </Form>

            <div className="overflow-hidden rounded-md border border-gray-200 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="border-b border-gray-200 bg-gray-50 text-gray-500">
                        <tr>
                            <th className="px-4 py-2 font-medium">Title</th>
                            <th className="px-4 py-2 font-medium">On</th>
                            <th className="px-4 py-2 font-medium">Assignee</th>
                            <th className="px-4 py-2 font-medium">Priority</th>
                            <th className="px-4 py-2 font-medium">Status</th>
                            <th className="px-4 py-2 font-medium">Due</th>
                            <th className="px-4 py-2" />
                        </tr>
                    </thead>
                    <tbody>
                        {tasks.data.length === 0 && (
                            <tr>
                                <td colSpan={7} className="px-4 py-6 text-center text-gray-400">
                                    No tasks found.
                                </td>
                            </tr>
                        )}
                        {tasks.data.map((task) => (
                            <tr key={task.id} className="border-b border-gray-100 last:border-0">
                                <td className="px-4 py-2">
                                    <Link href={`/tasks/${task.id}`} className="font-medium hover:underline">
                                        {task.title}
                                    </Link>
                                </td>
                                <td className="px-4 py-2">
                                    <span className="flex items-center gap-2">
                                        <TypeBadge type={task.taskable_type} />
                                        {task.taskable ? (
                                            <Link href={taskableHref(task)} className="hover:underline">
                                                {taskableName(task)}
                                            </Link>
                                        ) : (
                                            <span className="text-gray-400">Deleted</span>
                                        )}
                                    </span>
                                </td>
                                <td className="px-4 py-2">{task.assignee?.name ?? '—'}</td>
                                <td className="px-4 py-2">
                                    <PriorityBadge priority={task.priority} />
                                </td>
                                <td className="px-4 py-2">
                                    <TaskStatusBadge status={task.status} />
                                </td>
                                <td className={`px-4 py-2 ${isOverdue(task) ? 'font-medium text-red-700' : ''}`}>
                                    {task.due_date ?? '—'}
                                </td>
                                <td className="flex justify-end gap-3 px-4 py-2">
                                    <Link href={`/tasks/${task.id}/edit`} className="text-gray-700 hover:text-gray-900">
                                        Edit
                                    </Link>
                                    <Link
                                        href={`/tasks/${task.id}`}
                                        method="delete"
                                        as="button"
                                        onBefore={() => confirm(`Delete ${task.title}?`)}
                                        className="text-red-700 hover:text-red-900"
                                    >
                                        Delete
                                    </Link>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>

            <div className="mt-4 flex items-center justify-between text-sm text-gray-500">
                <span>{tasks.total} tasks</span>
                <Pagination links={tasks.links} />
            </div>
        </AppLayout>
    );
}
