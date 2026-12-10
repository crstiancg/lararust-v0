import { Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import type { SharedProps } from '../types/auth';

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const { toast } = page.flash;
    const user = page.props.auth.user;

    return (
        <div className="min-h-screen bg-gray-50 text-gray-900">
            <header className="border-b border-gray-200 bg-white">
                <nav className="mx-auto flex max-w-5xl items-center gap-6 px-4 py-3 text-sm">
                    <Link href="/" className="font-semibold">
                        Home
                    </Link>
                    <Link href="/products" className="text-gray-700 hover:text-gray-900">
                        Products
                    </Link>
                    <Link href="/posts" className="text-gray-700 hover:text-gray-900">
                        Posts
                    </Link>
                    <Link href="/tasks" className="text-gray-700 hover:text-gray-900">
                        Tasks
                    </Link>

                    {user && (
                        <div className="ml-auto flex items-center gap-3">
                            <span className="text-gray-700">{user.name}</span>
                            {user.is_admin && (
                                <span className="rounded-full bg-gray-900 px-2 py-0.5 text-xs font-medium text-white">
                                    Admin
                                </span>
                            )}
                            <button
                                type="button"
                                onClick={() => router.post('/logout')}
                                className="rounded-md border border-gray-300 px-3 py-1 hover:bg-gray-50"
                            >
                                Log out
                            </button>
                        </div>
                    )}
                </nav>
            </header>

            <main className="mx-auto max-w-5xl px-4 py-8">
                {typeof toast === 'string' && (
                    <div
                        role="status"
                        className="mb-6 rounded-md border border-green-200 bg-green-50 px-4 py-3 text-sm text-green-800"
                    >
                        {toast}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
