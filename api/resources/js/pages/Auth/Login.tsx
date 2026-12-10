import { Form, Head } from '@inertiajs/react';

const inputClass = 'w-full rounded-md border border-gray-300 bg-white px-3 py-1.5 text-sm';

export default function Login() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-gray-50 px-4 text-gray-900">
            <Head title="Log in" />

            <div className="w-full max-w-sm">
                <h1 className="mb-6 text-xl font-semibold">Log in</h1>

                <Form
                    action="/login"
                    method="post"
                    resetOnSuccess={['password']}
                    className="flex flex-col gap-4 rounded-md border border-gray-200 bg-white p-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <label className="flex flex-col gap-1 text-sm font-medium">
                                Email
                                <input
                                    name="email"
                                    type="email"
                                    autoComplete="email"
                                    autoFocus
                                    className={inputClass}
                                />
                                {errors.email && (
                                    <span className="text-xs font-normal text-red-600">{errors.email}</span>
                                )}
                            </label>

                            <label className="flex flex-col gap-1 text-sm font-medium">
                                Password
                                <input
                                    name="password"
                                    type="password"
                                    autoComplete="current-password"
                                    className={inputClass}
                                />
                                {errors.password && (
                                    <span className="text-xs font-normal text-red-600">{errors.password}</span>
                                )}
                            </label>

                            <label className="flex items-center gap-2 text-sm">
                                <input type="checkbox" name="remember" value="1" />
                                Remember me
                            </label>

                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-md border border-gray-900 bg-gray-900 px-3 py-1.5 text-sm text-white hover:bg-gray-700 disabled:opacity-50"
                            >
                                {processing ? 'Logging in...' : 'Log in'}
                            </button>
                        </>
                    )}
                </Form>
            </div>
        </div>
    );
}
