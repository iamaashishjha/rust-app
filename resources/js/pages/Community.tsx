import { Form, Head, Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { formatDate, Icon, PageHeading } from '../components/Interface';
import { Empty, Shell, type Viewer } from '../components/Journal';
import { SocialLayout, UserAvatar, type SocialViewer } from '../components/SocialLayout';
import { SocialPostCard, type FeedPost } from '../components/SocialPostCard';

type Member = {
    id: number;
    name: string;
    username: string;
    bio?: string;
    followed: boolean;
    has_avatar: boolean;
    has_cover?: boolean;
    followers?: number;
};
type Post = FeedPost & { visibility: string; content: string };
type MemberReport = {
    reporter_id: number;
    subject_id: number;
    reporter: string;
    subject: string;
    reason: string;
    status: string;
    created_at: string;
};
type Feed = {
    viewer_id: number;
    viewer_has_avatar: boolean;
    contacts: Member[];
    topics: { name: string; slug: string; total: number }[];
    categories: { name: string; slug: string; total: number }[];
    posts: Post[];
    profile?: Member;
    suggestions: Member[];
    notifications: { id: number; message: string; read_at?: string }[];
    blocked: Pick<Member, 'username' | 'name'>[];
    before?: number;
};
type Props = { title: string } & (
    | { mode: 'feed' | 'profile'; data: Feed }
    | { mode: 'edit'; data: Post }
    | { mode: 'reports'; data: { reports: MemberReport[]; before?: number } }
);

const audiences = { public: 'Public', members: 'Members', followers: 'Followers', only_me: 'Only me' };

function Errors({ errors }: { errors: Record<string, string> }) {
    return Object.entries(errors).map(([field, message]) => (
        <p key={field} className="field-error" role="alert">
            {message}
        </p>
    ));
}

function Action({ action, endpoint, children }: { action: string; endpoint: string; children: ReactNode }) {
    return (
        <Form action={endpoint} method="post" options={{ preserveScroll: true }}>
            {({ processing, errors }) => (
                <>
                    <button type="submit" name="action" value={action} disabled={processing}>
                        {children}
                    </button>
                    <Errors errors={errors} />
                </>
            )}
        </Form>
    );
}

function PostForm({ post, onSuccess }: { post?: Post; onSuccess?: () => void }) {
    const [image, setImage] = useState<string>();
    const objectUrl = useRef<string | undefined>(undefined);
    useEffect(
        () => () => {
            if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
        },
        [],
    );
    function preview(file?: File) {
        if (objectUrl.current) URL.revokeObjectURL(objectUrl.current);
        objectUrl.current = file ? URL.createObjectURL(file) : undefined;
        setImage(objectUrl.current);
    }
    return (
        <Form
            action={post ? `/community/posts/${post.id}` : '/community/posts'}
            method="post"
            resetOnSuccess={!post}
            className="stack"
            onSuccess={() => {
                preview();
                onSuccess?.();
            }}
        >
            {({ processing, errors }) => (
                <>
                    <label>
                        Your post
                        <textarea
                            name="content"
                            rows={5}
                            maxLength={4000}
                            defaultValue={post?.content}
                            placeholder="Share an update, idea, or photo…"
                        />
                    </label>
                    <label>
                        Who can see this?
                        <select name="visibility" defaultValue={post?.visibility ?? 'members'}>
                            {Object.entries(audiences).map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </select>
                    </label>
                    <label>
                        {post?.has_image ? 'Replace photo' : 'Add photo'}
                        <input
                            name="image"
                            type="file"
                            accept="image/jpeg,image/png,image/webp,image/gif"
                            onChange={(event) => preview(event.target.files?.[0])}
                        />
                    </label>
                    {image && <img className="community-preview" src={image} alt="Selected post image" />}
                    {!image && post?.has_image && (
                        <img className="community-preview" src={`/post-images/${post.id}`} alt="Current post image" />
                    )}
                    <Errors errors={errors} />
                    <button className="primary" type="submit" disabled={processing}>
                        {processing ? 'Saving…' : post ? 'Save changes' : 'Publish post'}
                    </button>
                </>
            )}
        </Form>
    );
}

function PostComposer({ viewer }: { viewer: SocialViewer }) {
    const dialog = useRef<HTMLDialogElement>(null);
    const firstName = viewer.name.trim().split(/\s+/)[0];
    function open(photo = false) {
        dialog.current?.showModal();
        if (photo) dialog.current?.querySelector<HTMLInputElement>('input[type="file"]')?.click();
    }
    return (
        <section className="social-card social-composer" aria-label="Post composer">
            <h1 className="sr-only">News Feed</h1>
            <div className="social-compose-entry">
                <Link href={`/community/members/${viewer.username}`} aria-label="Your profile">
                    <UserAvatar viewer={viewer} />
                </Link>
                <button className="social-compose-prompt" type="button" onClick={() => open()}>
                    What’s on your mind, {firstName}?
                </button>
            </div>
            <div className="social-compose-actions">
                <button type="button" onClick={() => open(true)}>
                    <span className="media-action">
                        <Icon name="photo" size={21} />
                    </span>
                    Photo
                </button>
                {viewer.role === 'author' && (
                    <Link href="/author/posts/create">
                        <span className="write-action">
                            <Icon name="book" size={21} />
                        </span>
                        Write article
                    </Link>
                )}
            </div>
            <dialog
                ref={dialog}
                className="confirm-dialog compose-dialog social-compose-modal"
                aria-labelledby="compose-title"
            >
                <div className="community-card-heading">
                    <h2 id="compose-title">Create post</h2>
                    <button
                        type="button"
                        className="social-circle"
                        aria-label="Close composer"
                        onClick={() => dialog.current?.close()}
                    >
                        <Icon name="close" />
                    </button>
                </div>
                <div className="social-compose-identity">
                    <UserAvatar viewer={viewer} />
                    <strong>{viewer.name}</strong>
                </div>
                <PostForm onSuccess={() => dialog.current?.close()} />
            </dialog>
        </section>
    );
}

function PostMenu({ post }: { post: Post }) {
    const dialog = useRef<HTMLDialogElement>(null);
    return (
        <details className="social-dropdown social-card-menu">
            <summary className="social-circle" aria-label="Post actions">
                <Icon name="more" />
            </summary>
            <div className="social-popover">
                <Link href={`/posts/${post.slug}`}>Open post</Link>
                <Link href={`/community/posts/${post.id}/edit`}>Edit post</Link>
                <button type="button" onClick={() => dialog.current?.showModal()}>
                    Remove post
                </button>
            </div>
            <dialog className="confirm-dialog" ref={dialog} aria-labelledby={`remove-${post.id}`}>
                <h2 id={`remove-${post.id}`}>Remove this post?</h2>
                <p>It will disappear from profiles and feeds.</p>
                <Form method="delete" action={`/community/posts/${post.id}`} onSuccess={() => dialog.current?.close()}>
                    {({ processing, errors }) => (
                        <>
                            <button type="button" onClick={() => dialog.current?.close()}>
                                Cancel
                            </button>
                            <button type="submit" className="danger-button" disabled={processing}>
                                Remove post
                            </button>
                            <Errors errors={errors} />
                        </>
                    )}
                </Form>
            </dialog>
        </details>
    );
}

function Profile({ member, viewer }: { member: Member; viewer: number }) {
    const owner = member.id === viewer;
    const endpoint = `/community/members/${member.username}/relationship`;
    const dialog = useRef<HTMLDialogElement>(null);
    return (
        <section className="community-card community-profile">
            <div className="community-cover">
                {member.has_cover && <img src={`/community/profile-images/${member.id}/cover`} alt="" />}
            </div>
            <div className="community-profile-body">
                <UserAvatar viewer={member} size="large" />
                <div>
                    <h1>{member.name}</h1>
                    <p className="muted">
                        @{member.username}
                        {member.followers !== undefined && (
                            <>
                                {' '}
                                · {member.followers} {member.followers === 1 ? 'follower' : 'followers'}
                            </>
                        )}
                    </p>
                    {member.bio && <p>{member.bio}</p>}
                </div>
                <div className="community-profile-actions">
                    {owner ? (
                        <Link className="secondary" href="/profile">
                            Edit profile
                        </Link>
                    ) : (
                        <>
                            <Action endpoint={endpoint} action={member.followed ? 'unfollow' : 'follow'}>
                                {member.followed ? 'Unfollow' : 'Follow'}
                            </Action>
                            <button type="button" onClick={() => dialog.current?.showModal()}>
                                Block member
                            </button>
                            <dialog className="confirm-dialog" ref={dialog} aria-labelledby="block-member-title">
                                <h2 id="block-member-title">Block {member.name}?</h2>
                                <p>
                                    This removes any follow relationship between you and hides your updates from each
                                    other while signed in.
                                </p>
                                <button type="button" onClick={() => dialog.current?.close()}>
                                    Cancel
                                </button>
                                <Action endpoint={endpoint} action="block">
                                    Block member
                                </Action>
                            </dialog>
                            <details>
                                <summary>Report member</summary>
                                <Form method="post" action={endpoint} className="stack">
                                    {({ errors, processing }) => (
                                        <>
                                            <label>
                                                Reason
                                                <textarea name="reason" required maxLength={1000} rows={2} />
                                            </label>
                                            <button type="submit" name="action" value="report" disabled={processing}>
                                                Send report
                                            </button>
                                            <Errors errors={errors} />
                                        </>
                                    )}
                                </Form>
                            </details>
                        </>
                    )}
                </div>
            </div>
            {owner && (
                <details className="community-media-settings">
                    <summary>Manage profile images</summary>
                    {(['avatar', 'cover'] as const).map((slot) => (
                        <Form key={slot} action={`/community/profile-images/${slot}`} method="post" resetOnSuccess>
                            {({ processing, errors }) => (
                                <>
                                    <label>
                                        {slot === 'avatar' ? 'Avatar' : 'Cover photo'}
                                        <input
                                            name="image"
                                            type="file"
                                            required
                                            accept="image/jpeg,image/png,image/webp,image/gif"
                                        />
                                    </label>
                                    <button type="submit" disabled={processing}>
                                        Upload
                                    </button>
                                    <Errors errors={errors} />
                                </>
                            )}
                        </Form>
                    ))}
                </details>
            )}
        </section>
    );
}

function MemberList({ members, actions }: { members: Member[]; actions?: boolean }) {
    return (
        <ul className="social-member-list">
            {members.map((member) => (
                <li key={member.id}>
                    <Link className="social-author" href={`/community/members/${member.username}`}>
                        <UserAvatar viewer={member} />
                        <span>
                            <strong>{member.name}</strong>
                            <small>@{member.username}</small>
                        </span>
                    </Link>
                    {actions && (
                        <Action
                            endpoint={`/community/members/${member.username}/relationship`}
                            action={member.followed ? 'unfollow' : 'follow'}
                        >
                            {member.followed ? 'Unfollow' : 'Follow'}
                        </Action>
                    )}
                </li>
            ))}
        </ul>
    );
}

function RightSidebar({ data, q }: { data: Feed; q: string }) {
    return (
        <aside className="social-right" aria-label="Community sidebar">
            {!q && data.topics.length > 0 && (
                <section>
                    <h2>Trending topics</h2>
                    <ul className="social-topic-list">
                        {data.topics.map((topic) => (
                            <li key={topic.slug}>
                                <Link href={`/audience/tags?item=${encodeURIComponent(topic.slug)}&sort=trending`}>
                                    <Icon name="chart" size={17} />
                                    <span>
                                        <strong>{topic.name}</strong>
                                        <small>
                                            {topic.total} {topic.total === 1 ? 'recent article' : 'recent articles'}
                                        </small>
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
            <section>
                <h2>{q ? 'Matching members' : 'Suggested for you'}</h2>
                {data.suggestions.length ? (
                    <MemberList members={q ? data.suggestions : data.suggestions.slice(0, 5)} actions />
                ) : (
                    <p className="muted">{q ? 'No members match.' : 'No new suggestions.'}</p>
                )}
            </section>
            {data.contacts.length > 0 && (
                <section>
                    <h2>Following</h2>
                    <MemberList members={data.contacts} />
                </section>
            )}
            {data.categories.length > 0 && (
                <section>
                    <h2>Popular categories</h2>
                    <div className="social-chips">
                        {data.categories.map((category) => (
                            <Link
                                key={category.slug}
                                href={`/audience/categories?item=${encodeURIComponent(category.slug)}`}
                            >
                                {category.name}
                            </Link>
                        ))}
                    </div>
                </section>
            )}
            {data.blocked.length > 0 && (
                <section>
                    <h2>Blocked accounts</h2>
                    <ul className="community-people">
                        {data.blocked.map((member) => (
                            <li key={member.username}>
                                <span>{member.name}</span>
                                <Action
                                    endpoint={`/community/members/${member.username}/relationship`}
                                    action="unblock"
                                >
                                    Unblock
                                </Action>
                            </li>
                        ))}
                    </ul>
                </section>
            )}
        </aside>
    );
}

function NewsFeed({ data, viewer }: { data: Feed; viewer?: SocialViewer }) {
    const { url } = usePage();
    const [path, query] = url.split('?');
    const params = new URLSearchParams(query);
    const q = params.get('q') ?? '';
    const following = params.get('following') === 'true';
    const about = params.get('tab') === 'about';
    if (data.before) params.set('before', String(data.before));
    return (
        <>
            {data.profile && (
                <div className="social-profile-wrap">
                    <Profile member={data.profile} viewer={data.viewer_id} />
                    <nav className="social-feed-tabs social-profile-tabs" aria-label="Member profile">
                        <Link href={path} aria-current={!about ? 'page' : undefined}>
                            Posts
                        </Link>
                        <Link href={`${path}?tab=about`} aria-current={about ? 'page' : undefined}>
                            About
                        </Link>
                    </nav>
                </div>
            )}
            <div className="social-feed-grid">
                <div className="social-stream">
                    {!data.profile && viewer && <PostComposer viewer={viewer} />}
                    {!data.profile && (
                        <nav className="social-feed-tabs" aria-label="Choose feed">
                            <Link href="/community" aria-current={!following && !q ? 'page' : undefined}>
                                For you
                            </Link>
                            <Link href="/community?following=true" aria-current={following ? 'page' : undefined}>
                                Following
                            </Link>
                            {q && <span role="status">Results for “{q}”</span>}
                        </nav>
                    )}
                    {q && (
                        <section className="social-card social-about social-mobile-results">
                            <h2>Matching members</h2>
                            {data.suggestions.length ? (
                                <MemberList members={data.suggestions} actions />
                            ) : (
                                <p className="muted">No members match.</p>
                            )}
                        </section>
                    )}
                    {about && data.profile ? (
                        <section className="social-card social-about">
                            <h2>About</h2>
                            <p>{data.profile.bio || 'This member hasn’t added a biography.'}</p>
                            <p className="muted">@{data.profile.username}</p>
                            {data.profile.id === data.viewer_id && data.blocked.length > 0 && (
                                <details>
                                    <summary>Blocked accounts</summary>
                                    <ul className="community-people">
                                        {data.blocked.map((member) => (
                                            <li key={member.username}>
                                                <span>{member.name}</span>
                                                <Action
                                                    action="unblock"
                                                    endpoint={`/community/members/${member.username}/relationship`}
                                                >
                                                    Unblock
                                                </Action>
                                            </li>
                                        ))}
                                    </ul>
                                </details>
                            )}
                        </section>
                    ) : (
                        <>
                            {data.posts.length ? (
                                data.posts.map((post) => (
                                    <SocialPostCard
                                        post={post}
                                        signedIn
                                        key={post.id}
                                        actions={
                                            post.author_id === data.viewer_id && post.kind === 'update' ? (
                                                <PostMenu post={post} />
                                            ) : undefined
                                        }
                                    />
                                ))
                            ) : (
                                <Empty>{q ? 'No posts match your search.' : 'No posts in this feed yet.'}</Empty>
                            )}
                            {data.before && (
                                <Link className="secondary" href={`${path}?${params}`}>
                                    Older posts
                                </Link>
                            )}
                        </>
                    )}
                </div>
                <RightSidebar data={data} q={q} />
            </div>
        </>
    );
}

function ModeratorReports({ reports, before }: { reports: MemberReport[]; before?: number }) {
    return (
        <>
            <PageHeading title="Member reports" />
            {!reports.length && <Empty>No member reports.</Empty>}
            <div className="community-stream">
                {reports.map((report) => (
                    <article className="community-card" key={`${report.reporter_id}-${report.subject_id}`}>
                        <h2>{report.subject}</h2>
                        <p>{report.reason}</p>
                        <p className="muted">
                            {report.reporter} · {formatDate(report.created_at)} · {report.status}
                        </p>
                        {report.status === 'open' && (
                            <Form
                                action={`/admin/member-reports/${report.reporter_id}/${report.subject_id}`}
                                method="post"
                                className="stack"
                            >
                                {({ processing, errors }) => (
                                    <>
                                        <label>
                                            Review reason
                                            <textarea name="reason" required maxLength={1000} rows={2} />
                                        </label>
                                        <div className="community-post-actions">
                                            <button name="status" value="resolved" disabled={processing}>
                                                Resolve
                                            </button>
                                            <button name="status" value="dismissed" disabled={processing}>
                                                Dismiss
                                            </button>
                                        </div>
                                        <Errors errors={errors} />
                                    </>
                                )}
                            </Form>
                        )}
                    </article>
                ))}
            </div>
            {before && (
                <Link className="secondary" href={`/admin/member-reports?before=${before}`}>
                    Older reports
                </Link>
            )}
        </>
    );
}

export default function Community(props: Props) {
    const viewer = usePage<{ viewer?: Viewer }>().props.viewer;
    if (props.mode === 'edit' || props.mode === 'reports')
        return (
            <Shell variant="community">
                <Head title={props.title} />
                {props.mode === 'edit' ? (
                    <>
                        <PageHeading title={props.title} />
                        <section className="community-card">
                            <PostForm post={props.data} />
                        </section>
                    </>
                ) : (
                    <ModeratorReports {...props.data} />
                )}
            </Shell>
        );
    const socialViewer = viewer && { ...viewer, id: props.data.viewer_id, has_avatar: props.data.viewer_has_avatar };
    return (
        <SocialLayout viewer={socialViewer} notifications={props.data.notifications}>
            <Head title={props.data.profile?.name ?? 'News Feed'} />
            <NewsFeed data={props.data} viewer={socialViewer} />
        </SocialLayout>
    );
}
