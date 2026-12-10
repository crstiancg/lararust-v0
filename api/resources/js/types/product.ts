import type { Abilities } from './auth';
import type { Post } from './post';
import type { Task } from './task';

export type ProductStatus = 'draft' | 'active' | 'archived';

export interface Product {
    id: number;
    name: string;
    slug: string;
    description: string | null;
    price: string;
    stock: number;
    status: ProductStatus;
    created_at: string;
    updated_at: string;
    posts?: Post[];
    tasks?: Task[];
    open_tasks_count?: number;
    can?: Abilities;
}
