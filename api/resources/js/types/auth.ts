export interface AuthUser {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
}

export interface Abilities {
    update: boolean;
    delete: boolean;
}

export type SharedProps = {
    auth: { user: AuthUser | null };
};
