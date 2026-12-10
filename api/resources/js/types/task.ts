import type { Post } from './post';
import type { Product } from './product';

export type TaskStatus = 'pending' | 'in_progress' | 'done';
export type TaskPriority = 'low' | 'medium' | 'high';
export type TaskableType = 'post' | 'product';

export interface Task {
    id: number;
    user_id: number | null;
    taskable_type: TaskableType;
    taskable_id: number;
    title: string;
    description: string | null;
    status: TaskStatus;
    priority: TaskPriority;
    due_date: string | null;
    completed_at: string | null;
    created_at: string;
    updated_at: string;
    assignee?: { id: number; name: string };
    taskable?: Post | Product;
}

export interface TaskFilters {
    search: string;
    status: TaskStatus | null;
    priority: TaskPriority | null;
    type: TaskableType | null;
    mine: boolean;
}

export interface Prefill {
    taskable_type: TaskableType | null;
    taskable_id: number;
}

export interface PostOption {
    id: number;
    title: string;
}

export function taskableName(task: Task): string {
    const taskable = task.taskable;
    if (!taskable) {
        return 'Deleted';
    }

    return 'title' in taskable ? taskable.title : taskable.name;
}

export function taskableHref(task: Pick<Task, 'taskable_type' | 'taskable_id'>): string {
    return `/${task.taskable_type}s/${task.taskable_id}`;
}

export function isOverdue(task: Task): boolean {
    if (task.status === 'done' || task.due_date === null) {
        return false;
    }

    return task.due_date < new Date().toISOString().slice(0, 10);
}
