import { Head, Link, usePage } from '@inertiajs/react';
import { Shell, type Viewer } from '../components/Journal';
import { PageHeading } from '../components/Interface';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    const viewer = usePage<{ viewer?: Viewer }>().props.viewer;
    const titles: Record<number, string> = {
        403: 'Access restricted',
        404: 'Page not found',
        419: 'Your session expired',
        500: 'Something went wrong',
    };
    const title = titles[error.status] ?? `Error ${error.status}`;
    return (
        <Shell variant="error">
            <Head title={title} />
            <section className="account-card">
                <PageHeading title={title} description={error.message} />
                <Link className="primary" href={viewer ? '/dashboard' : '/login'}>
                    {viewer ? 'Back to workspace' : 'Go to sign in'}
                </Link>
            </section>
        </Shell>
    );
}
