import { Link } from '@inertiajs/react';

import type { Task, TaskableType } from '../types/task';
import { isOverdue } from '../types/task';
import { PriorityBadge, TaskStatusBadge } from './TaskBadges';

interface Props {
    tasks?: Task[];
    type: TaskableType;
    id: number;
}

export default function TaskList({ tasks = [], type, id }: Props) {
    return (
        <section className="mt-8 max-w-2xl">
            <div className="mb-3 flex items-center justify-between">
                <h2 className="text-sm font-semibold">Tasks</h2>
                <Link
                    href={`/tasks/create?taskable_type=${type}&taskable_id=${id}`}
                    className="rounded-md border border-gray-300 px-3 py-1 text-sm hover:bg-gray-50"
                >
                    Add task
                </Link>
            </div>

            {tasks.length > 0 ? (
                <ul className="divide-y divide-gray-100 rounded-md border border-gray-200 bg-white text-sm">
                    {tasks.map((task) => (
                        <li key={task.id} className="flex items-center justify-between gap-3 px-4 py-2">
                            <div>
                                <Link href={`/tasks/${task.id}`} className="font-medium hover:underline">
                                    {task.title}
                                </Link>
                                <p className={isOverdue(task) ? 'text-red-700' : 'text-gray-500'}>
                                    {task.assignee?.name ?? 'Unassigned'}
                                    {task.due_date && ` · due ${task.due_date}`}
                                </p>
                            </div>
                            <div className="flex gap-2">
                                <PriorityBadge priority={task.priority} />
                                <TaskStatusBadge status={task.status} />
                            </div>
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="text-sm text-gray-400">No tasks yet.</p>
            )}
        </section>
    );
}
