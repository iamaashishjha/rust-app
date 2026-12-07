import { Form, Head, Link } from '@inertiajs/react';
import { Shell } from '../components/Journal';

type Mode = 'login' | 'register' | 'forgot' | 'reset' | 'verify' | 'profile';
type Props = {
    mode: Mode;
    email?: string;
    token?: string;
    name?: string;
    bio?: string;
    verified?: boolean;
};
const titles = {
    login: 'Welcome back',
    register: 'Join Folio',
    forgot: 'Recover your account',
    reset: 'Choose a new password',
    verify: 'Verify your email',
    profile: 'Your profile',
};
const actions = {
    login: '/login',
    register: '/register',
    forgot: '/forgot-password',
    reset: '/reset-password',
    verify: '/verify-email',
    profile: '/profile',
};
const buttons = {
    login: 'Sign in',
    register: 'Create account',
    forgot: 'Send reset link',
    reset: 'Reset password',
    verify: 'Send verification email',
    profile: 'Save profile',
};

export default function Account({ mode, email, token, name, bio, verified }: Props) {
    const registering = mode === 'register';
    const profile = mode === 'profile';
    return (
        <Shell>
            <Head title={titles[mode]} />
            <section className="account-card">
                <h1>{titles[mode]}</h1>
                {mode === 'verify' && <p>Request a verification link for {email}.</p>}
                {profile && (
                    <p>
                        {email} · {verified ? 'Verified' : <Link href="/verify-email">Verify email</Link>}
                    </p>
                )}
                <Form action={actions[mode]} method={profile ? 'patch' : 'post'} className="stack">
                    {({ processing, errors }) => (
                        <>
                            {(registering || profile) && (
                                <label>
                                    Name
                                    <input
                                        name="name"
                                        defaultValue={profile ? name : undefined}
                                        autoComplete="name"
                                        required
                                        maxLength={100}
                                    />
                                </label>
                            )}
                            {registering && (
                                <label>
                                    Username
                                    <input
                                        name="username"
                                        autoComplete="username"
                                        pattern="[A-Za-z0-9_]{3,30}"
                                        required
                                    />
                                </label>
                            )}
                            {!profile && mode !== 'verify' && (
                                <label>
                                    Email
                                    <input
                                        name="email"
                                        type="email"
                                        defaultValue={email}
                                        autoComplete="username"
                                        readOnly={mode === 'reset'}
                                        required
                                    />
                                </label>
                            )}
                            {(mode === 'login' || registering || mode === 'reset') && (
                                <label>
                                    Password
                                    <input
                                        name="password"
                                        type="password"
                                        autoComplete={mode === 'login' ? 'current-password' : 'new-password'}
                                        required
                                    />
                                </label>
                            )}
                            {(registering || mode === 'reset') && (
                                <label>
                                    Confirm password
                                    <input
                                        name="password_confirmation"
                                        type="password"
                                        autoComplete="new-password"
                                        required
                                    />
                                </label>
                            )}
                            {token && <input name="token" type="hidden" value={token} />}
                            {profile && (
                                <label>
                                    Bio
                                    <textarea name="bio" rows={5} maxLength={1000} defaultValue={bio} />
                                </label>
                            )}
                            {Object.entries(errors).map(([field, error]) => (
                                <p key={field} className="field-error" role="alert">
                                    {error}
                                </p>
                            ))}
                            <button className="primary" disabled={processing}>
                                {buttons[mode]}
                            </button>
                        </>
                    )}
                </Form>
                {mode === 'login' ? (
                    <div className="account-links">
                        <Link href="/register">Create an account</Link>
                        <Link href="/forgot-password">Forgot password?</Link>
                    </div>
                ) : mode === 'verify' ? (
                    <Link href="/dashboard">Continue to your dashboard</Link>
                ) : (
                    !profile && <Link href="/login">Back to sign in</Link>
                )}
            </section>
        </Shell>
    );
}
