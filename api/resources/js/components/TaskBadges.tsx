import type { TaskPriority, TaskStatus, TaskableType } from '../types/task';

const base = 'inline-block rounded-full px-2 py-0.5 text-xs font-medium';

const statusStyles: Record<TaskStatus, string> = {
    pending: 'bg-gray-100 text-gray-700',
    in_progress: 'bg-blue-100 text-blue-800',
    done: 'bg-green-100 text-green-800',
};

const priorityStyles: Record<TaskPriority, string> = {
    low: 'bg-gray-100 text-gray-700',
    medium: 'bg-amber-100 text-amber-800',
    high: 'bg-red-100 text-red-800',
};

export function TaskStatusBadge({ status }: { status: TaskStatus }) {
    return <span className={`${base} ${statusStyles[status]}`}>{status.replace('_', ' ')}</span>;
}

export function PriorityBadge({ priority }: { priority: TaskPriority }) {
    return <span className={`${base} ${priorityStyles[priority]}`}>{priority}</span>;
}

export function TypeBadge({ type }: { type: TaskableType }) {
    return <span className="rounded border border-gray-200 px-1.5 py-0.5 text-xs text-gray-500">{type}</span>;
}
