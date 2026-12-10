import type { Abilities } from './auth';
import type { Product } from './product';
import type { Task } from './task';

export interface Option {
    id: number;
    name: string;
}

export interface FeaturedProduct extends Product {
    join: { position: number; note: string | null };
}

export interface Post {
    id: number;
    user_id: number;
    title: string;
    slug: string;
    body: string;
    published_at: string | null;
    created_at: string;
    updated_at: string;
    author?: { id: number; name: string; email: string };
    products?: FeaturedProduct[];
    products_count?: number;
    tasks?: Task[];
    open_tasks_count?: number;
    can?: Abilities;
}

export type PostFilter = 'published' | 'draft';

export function isPublished(post: Post): boolean {
    return post.published_at !== null && new Date(post.published_at) <= new Date();
}
