import { Form, Head, Link, router, usePage } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useEffect, useId, useMemo, useRef, useState } from 'react';
import { Empty, Shell, type Viewer } from '../components/Journal';
import { Markdown } from '../components/Markdown';
import { ReactionPicker, ReactionTotals } from '../components/ReactionPicker';
import { SocialLayout } from '../components/SocialLayout';
import { SocialPostCard, type FeedPost } from '../components/SocialPostCard';
import { Avatar, Badge, formatDate, Icon, PageHeading } from '../components/Interface';
import { Dashboard } from '../components/PublishingDashboard';
import { DataTable } from '../components/DataTable';

type Taxon = { id: number; name: string; slug: string };
type Row = Omit<Partial<FeedPost>, 'comments'> & {
    id: number;
    title: string;
    slug: string;
    status: string;
    name?: string;
    username?: string;
    email?: string;
    excerpt?: string;
    author?: string;
    category?: string;
    reading_time?: number;
    kind?: string;
    published_at?: string;
    submitted_at?: string;
    comment_count?: number;
    has_image?: boolean;
    likes?: number;
    role?: string;
    content?: string;
    reason?: string;
    scheduled_at?: string;
    moderation_reason?: string;
    views?: number;
    message?: string;
    read_at?: string;
    created_at?: string;
    commenter?: string;
    comment_id?: number;
    reporter?: string;
    administrator?: string;
    action?: string;
    resource?: string;
    target_id?: number;
    post_id?: number;
    previous_status?: string;
    previous_state?: unknown;
    new_state?: unknown;
};
type Comment = {
    id: number;
    parent_id: number | null;
    name: string;
    content: string | null;
    status: string;
    owned: boolean;
    created_at: string;
};
type Post = Row & {
    category_id?: number;
    bio?: string;
    related?: Row[];
    tag_names?: string[];
    tags?: number[];
    seo_title?: string;
    seo_description?: string;
    bookmarked?: boolean;
    liked?: boolean;
    reaction?: string;
    reactions?: Record<string, number>;
    comments?: Comment[];
};
export type PublishingData = {
    rows?: Row[];
    categories?: Taxon[];
    tags?: Taxon[];
    section?: string;
    profile?: {
        name: string;
        username: string;
        bio: string;
        can_favorite: boolean;
        favorited: boolean;
    };
    favorites?: { name: string; username: string }[];
    activity?: { title: string; slug: string; action: string; time: string }[];
    recent_users?: Row[];
    popular?: Row[];
    active_authors?: (Row & { total: number })[];
    recent_reports?: Row[];
    recent_actions?: Row[];
    post?: Post;
    options?: { categories: Taxon[]; tags: Taxon[] };
    metrics?: { label: string; value: number }[];
    chart?: { day: string; views: number; published: number; registrations?: number }[];
};
type Props = { title: string; mode: string; data: PublishingData | Post | Row[] };

function label(value: string) {
    return value.replaceAll('_', ' ');
}

function Errors({ errors }: { errors: Record<string, string> }) {
    return (
        <>
            {Object.entries(errors).map(([name, message]) => (
                <p className="field-error" key={name} role="alert">
                    {message}
                </p>
            ))}
        </>
    );
}

function Submit({
    action,
    method = 'post',
    children,
    confirmation,
}: {
    action: string;
    method?: 'post' | 'patch' | 'delete';
    children: ReactNode;
    confirmation?: string;
}) {
    const dialog = useRef<HTMLDialogElement>(null);
    const pending = useRef<{ form: HTMLFormElement; submitter: HTMLElement | null }>(null);
    const approved = useRef(false);
    const labelId = useId();
    function intercept(event: FormEvent<HTMLDivElement>) {
        if (!confirmation || approved.current || !(event.target instanceof HTMLFormElement)) return;
        if (!dialog.current?.showModal) {
            if (!window.confirm(confirmation)) {
                event.preventDefault();
                event.stopPropagation();
            }
            return;
        }
        event.preventDefault();
        event.stopPropagation();
        pending.current = { form: event.target, submitter: (event.nativeEvent as SubmitEvent).submitter };
        dialog.current.showModal();
    }
    return (
        <div onSubmitCapture={intercept}>
            <Form action={action} method={method} className="compact-form" options={{ preserveScroll: true }}>
                {({ processing, errors }) => (
                    <fieldset disabled={processing}>
                        {children}
                        <Errors errors={errors} />
                    </fieldset>
                )}
            </Form>
            {confirmation && (
                <dialog
                    ref={dialog}
                    className="confirm-dialog"
                    aria-labelledby={labelId}
                    onClose={() => {
                        pending.current = null;
                    }}
                >
                    <h2 id={labelId}>Confirm action</h2>
                    <p>{confirmation}</p>
                    <div className="dialog-actions">
                        <button type="button" autoFocus onClick={() => dialog.current?.close()}>
                            Cancel
                        </button>
                        <button
                            type="button"
                            className="danger-button"
                            onClick={() => {
                                const request = pending.current;
                                dialog.current?.close();
                                if (!request) return;
                                approved.current = true;
                                request.form.requestSubmit(request.submitter ?? undefined);
                                approved.current = false;
                            }}
                        >
                            Confirm
                        </button>
                    </div>
                </dialog>
            )}
        </div>
    );
}

const postStatuses = ['draft', 'pending_review', 'approved', 'published', 'rejected', 'disabled', 'archived'];
function Filters({
    feed = false,
    statuses = [],
    people = false,
}: {
    feed?: boolean;
    statuses?: string[];
    people?: boolean;
}) {
    const {
        url,
        props: { viewer },
    } = usePage<{ viewer?: Viewer }>();
    const [path, query] = url.split('?');
    const params = new URLSearchParams(query);
    return (
        <div className="filters">
            <Form
                className="filters"
                action={path}
                method="get"
                key={url}
                transform={(values) => Object.fromEntries(Object.entries(values).filter(([, value]) => value !== ''))}
            >
                <input
                    type="search"
                    name="q"
                    aria-label={feed ? 'Search articles' : 'Search records'}
                    placeholder={feed ? 'Search articles…' : 'Search records…'}
                    defaultValue={params.get('q') ?? ''}
                />
                {feed && (
                    <select name="sort" aria-label="Sort articles" defaultValue={params.get('sort') ?? ''}>
                        <option value="">Latest</option>
                        <option value="trending">Trending</option>
                        <option value="popular">Popular</option>
                        {viewer && <option value="personalized">For you</option>}
                    </select>
                )}
                {people && path === '/admin/users' && (
                    <select name="role" aria-label="Filter by role" defaultValue={params.get('role') ?? ''}>
                        <option value="">All roles</option>
                        <option value="admin">Admin</option>
                        <option value="author">Author</option>
                        <option value="audience">Audience</option>
                    </select>
                )}
                {!!statuses.length && (
                    <select name="status" aria-label="Filter by status" defaultValue={params.get('status') ?? ''}>
                        <option value="">All statuses</option>
                        {statuses.map((status) => (
                            <option key={status} value={status}>
                                {label(status)}
                            </option>
                        ))}
                    </select>
                )}
                {params.has('item') && <input type="hidden" name="item" value={params.get('item') ?? ''} />}
                <button type="submit">
                    <Icon name="search" size={15} />
                    Search
                </button>
            </Form>
            {people && (
                <div className="chips" aria-label="Filter people by role">
                    {(
                        [
                            ['All roles', '/admin/users'],
                            ['Authors', '/admin/authors'],
                            ['Audience', '/admin/audience'],
                        ] as const
                    ).map(([name, href]) => (
                        <Link
                            key={href}
                            href={
                                href +
                                (query
                                    ? `?${new URLSearchParams([...params].filter(([key]) => key !== 'page' && key !== 'role'))}`
                                    : '')
                            }
                            aria-current={path === href ? 'page' : undefined}
                        >
                            {name}
                        </Link>
                    ))}
                </div>
            )}
        </div>
    );
}

function Pagination({ count }: { count: number }) {
    const { url } = usePage();
    const [path, query] = url.split('?');
    const params = new URLSearchParams(query);
    const current = Math.max(1, Number(params.get('page')) || 1);
    function href(page: number) {
        const next = new URLSearchParams(params);
        next.set('page', String(page));
        return `${path}?${next}`;
    }
    if (current === 1 && count < 20) return null;
    return (
        <nav className="pagination" aria-label="Pagination">
            {current > 1 && <Link href={href(current - 1)}>Previous</Link>}
            <span>Page {current}</span>
            {count === 20 && <Link href={href(current + 1)}>Next</Link>}
        </nav>
    );
}

function Feed({ data, mode }: { data: PublishingData; mode: string }) {
    const rows = data.rows ?? [];

    const { props, url } = usePage<{ viewer?: Viewer }>();
    const query = new URLSearchParams(url.split('?')[1]);
    const sort = query.get('sort') ?? '';
    const base = url === '/' || url.startsWith('/?') || url.startsWith('/blog') ? '/blog' : '/audience';
    const feed = base === '/blog' ? '/blog' : '/audience/feed';

    const authors = [
        ...new Map(rows.filter((row) => row.username && row.author).map((row) => [row.username, row])).values(),
    ].slice(0, 4);
    return (
        <>
            {mode === 'feed' && <h1 className="sr-only">Articles</h1>}
            {data.profile && (
                <p className="deck profile-intro">
                    <Avatar name={data.profile.name} />
                    {data.profile.bio || `@${data.profile.username}`}
                </p>
            )}
            {data.profile?.can_favorite && (
                <Submit action={`/authors/${data.profile.username}/favorite`}>
                    <button name="action" value={data.profile.favorited ? 'unfavorite' : 'favorite'}>
                        {data.profile.favorited ? 'Remove from favorites' : 'Favorite author'}
                    </button>
                </Submit>
            )}
            {mode === 'feed' && (
                <nav className="social-feed-tabs" aria-label="Article feeds">
                    {(
                        [
                            ['Latest', ''],
                            ['For you', 'personalized'],
                            ['Trending', 'trending'],
                            ['Popular', 'popular'],
                        ] as const
                    )
                        .filter(([, key]) => props.viewer || key !== 'personalized')
                        .map(([label, key]) => (
                            <Link
                                key={key}
                                href={key ? `${feed}?sort=${key}` : feed}
                                aria-current={sort === key ? 'page' : undefined}
                            >
                                {label}
                            </Link>
                        ))}
                </nav>
            )}
            <div className="social-feed-grid">
                <section className="social-stream" aria-label="Articles">
                    {!rows.length && <Empty>No articles match this view.</Empty>}
                    {rows.map((row) => (
                        <SocialPostCard
                            key={row.id}
                            signedIn={!!props.viewer}
                            post={{ ...row, name: row.author ?? row.name ?? 'Member', comments: row.comment_count }}
                        />
                    ))}
                    <Pagination count={rows.length} />
                </section>
                {['feed', 'categories', 'tags'].includes(mode) && (
                    <aside className="social-right social-article-topics">
                        <h2>Browse topics</h2>
                        <div className="chips">
                            {data.categories?.map((category) => (
                                <Link
                                    key={category.id}
                                    aria-current={
                                        mode === 'categories' && query.get('item') === category.slug
                                            ? 'page'
                                            : undefined
                                    }
                                    href={`${base}/categories?item=${encodeURIComponent(category.slug)}`}
                                >
                                    {category.name}
                                </Link>
                            ))}
                        </div>
                        <h2>Tags</h2>
                        <div className="chips">
                            {data.tags?.map((tag) => (
                                <Link key={tag.id} href={`${base}/tags?item=${encodeURIComponent(tag.slug)}`}>
                                    #{tag.name}
                                </Link>
                            ))}
                        </div>
                        {!!authors.length && (
                            <>
                                <h2>Authors in this feed</h2>
                                <ul className="author-list">
                                    {authors.map((author) => (
                                        <li key={author.username}>
                                            <Link href={`/authors/${author.username}`}>
                                                <Avatar name={author.author ?? ''} />
                                                {author.author}
                                            </Link>
                                        </li>
                                    ))}
                                </ul>
                            </>
                        )}
                        {!!data.favorites?.length && (
                            <>
                                <h2>Favorite authors</h2>
                                <div className="chips">
                                    {data.favorites.map((author) => (
                                        <Link key={author.username} href={`/authors/${author.username}`}>
                                            {author.name}
                                        </Link>
                                    ))}
                                </div>
                            </>
                        )}
                        {!!data.activity?.length && (
                            <>
                                <h2>Recent activity</h2>
                                <ul className="activity">
                                    {data.activity.map((entry) => (
                                        <li key={`${entry.action}-${entry.slug}-${entry.time}`}>
                                            <span>{entry.action}</span>{' '}
                                            <Link href={`/posts/${entry.slug}`}>{entry.title}</Link>
                                        </li>
                                    ))}
                                </ul>
                            </>
                        )}
                    </aside>
                )}
            </div>
        </>
    );
}

function Article({ post, preview }: { post: Post; preview: boolean }) {
    const [shareNotice, setShareNotice] = useState('');
    const { props } = usePage<{ viewer?: Viewer }>();
    const commentGroups = useMemo(() => {
        const groups = new Map<number | null, Comment[]>();
        for (const comment of post.comments ?? []) {
            const siblings = groups.get(comment.parent_id);
            if (siblings) siblings.push(comment);
            else groups.set(comment.parent_id, [comment]);
        }
        return groups;
    }, [post.comments]);
    const engagement = `/posts/${post.id}/engagement`;
    function share(native: boolean) {
        const url = window.location.href;
        const request = native ? navigator.share({ url, title: post.title }) : navigator.clipboard?.writeText(url);
        if (!request) {
            setShareNotice('Copy the article URL from your address bar.');
            return;
        }
        void request
            .then(() => {
                setShareNotice(native ? 'Article shared.' : 'Link copied.');
                if (props.viewer) router.post(engagement, { action: 'share' }, { preserveScroll: true });
            })
            .catch(() => setShareNotice('The browser could not complete sharing.'));
    }
    return (
        <article className="article-detail">
            {preview ? (
                <div className="review-context">
                    <div className="article-meta">
                        <Badge value={post.status} />
                        {post.author && (
                            <span className="author-link">
                                <Avatar name={post.author} />
                                {post.author}
                            </span>
                        )}
                        {post.category && <span>{post.category}</span>}
                        {post.submitted_at && <span>Submitted {formatDate(post.submitted_at)}</span>}
                    </div>
                    {!!post.tag_names?.length && (
                        <p className="muted">{post.tag_names.map((tag) => `#${tag}`).join(' · ')}</p>
                    )}
                    {props.viewer?.role === 'admin' && <Workflow post={post} admin />}
                </div>
            ) : (
                <div className="article-meta">
                    {post.kind === 'update' && !props.viewer && <span>{post.author}</span>}
                    {post.username && (post.kind !== 'update' || props.viewer) && (
                        <Link
                            className="author-link"
                            href={`${post.kind === 'update' && props.viewer ? '/community/members' : '/authors'}/${post.username}`}
                        >
                            <Avatar name={post.author ?? ''} />
                            {post.author}
                        </Link>
                    )}
                    {post.published_at && <time dateTime={post.published_at}>{formatDate(post.published_at)}</time>}
                    <span>{post.reading_time} min read</span>
                </div>
            )}
            {post.kind !== 'update' && <p className="deck">{post.excerpt}</p>}
            {post.has_image && <img className="featured" src={`/post-images/${post.id}`} alt="" />}
            <Markdown content={post.content ?? ''} />
            {!preview && (
                <>
                    <div className="engagement">
                        {!props.viewer && (
                            <Link className="primary" href="/login">
                                Sign in to join the discussion
                            </Link>
                        )}
                        {props.viewer && (
                            <>
                                <Submit action={engagement}>
                                    <button
                                        name="action"
                                        value={post.liked ? 'unlike' : 'like'}
                                        aria-pressed={!!post.liked}
                                    >
                                        <Icon name="heart" size={15} />
                                        {post.liked ? 'Unlike' : 'Like'} · {post.likes ?? 0}
                                    </button>
                                </Submit>
                                <ReactionPicker endpoint={engagement} selected={post.reaction} />
                                <Submit action={engagement}>
                                    <button
                                        name="action"
                                        value={post.bookmarked ? 'unbookmark' : 'bookmark'}
                                        aria-pressed={!!post.bookmarked}
                                    >
                                        <Icon name="bookmark" size={15} />
                                        {post.bookmarked ? 'Remove bookmark' : 'Bookmark'}
                                    </button>
                                </Submit>
                                <a className="secondary" href="#discussion">
                                    <Icon name="chat" size={15} />
                                    Discuss
                                </a>
                            </>
                        )}
                        <button type="button" onClick={() => share(false)}>
                            <Icon name="share" size={15} />
                            Copy link
                        </button>
                        {typeof navigator !== 'undefined' && typeof navigator.share === 'function' && (
                            <button type="button" onClick={() => share(true)}>
                                Share
                            </button>
                        )}
                        {shareNotice && <span role="status">{shareNotice}</span>}
                    </div>
                    <ReactionTotals counts={post.reactions} />
                    {post.author && post.username && (post.kind !== 'update' || props.viewer) && (
                        <div className="author-bio">
                            <Avatar name={post.author} />
                            <div>
                                <strong>
                                    <Link
                                        href={`${post.kind === 'update' && props.viewer ? '/community/members' : '/authors'}/${post.username}`}
                                    >
                                        {post.author}
                                    </Link>
                                </strong>
                                {post.bio && <p>{post.bio}</p>}
                            </div>
                        </div>
                    )}
                    {props.viewer && (
                        <>
                            <Report action={engagement} />
                            <section className="discussion" id="discussion">
                                <h2>Discussion</h2>
                                <CommentForm post={post.id} />
                                <CommentTree comments={commentGroups} post={post.id} parent={null} depth={0} />
                            </section>
                        </>
                    )}
                    {!!post.related?.length && (
                        <section className="related-stories">
                            <h2>Related articles</h2>
                            {post.related.map((related) => (
                                <article key={related.id}>
                                    <h3>
                                        <Link href={`/posts/${related.slug}`}>{related.title}</Link>
                                    </h3>
                                    <p>{related.excerpt}</p>
                                </article>
                            ))}
                        </section>
                    )}
                </>
            )}
        </article>
    );
}

function CommentForm({ post, parent }: { post: number; parent?: number }) {
    return (
        <Form action={`/posts/${post}/comments`} method="post" resetOnSuccess={['content']} className="stack">
            {({ errors, processing }) => (
                <>
                    {parent && <input type="hidden" name="parent_id" value={parent} />}
                    <label>
                        {parent ? 'Your reply' : 'Your comment'}
                        <textarea name="content" maxLength={4000} required rows={3} />
                    </label>
                    <Errors errors={errors} />
                    <button disabled={processing}>{parent ? 'Post reply' : 'Post comment'}</button>
                </>
            )}
        </Form>
    );
}

function Report({ action, comment }: { action: string; comment?: number }) {
    return (
        <details className="report">
            <summary>{comment ? 'Report comment' : 'Report article'}</summary>
            <Submit action={action}>
                {comment && <input type="hidden" name="comment_id" value={comment} />}
                <label>
                    Reason
                    <input name="value" required maxLength={1000} />
                </label>
                <button name="action" value="report">
                    Send report
                </button>
            </Submit>
        </details>
    );
}

function CommentTree({
    comments,
    post,
    parent,
    depth,
}: {
    comments: Map<number | null, Comment[]>;
    post: number;
    parent: number | null;
    depth: number;
}) {
    return (
        <div className={depth > 0 && depth < 7 ? 'comment-replies' : undefined}>
            {(comments.get(parent) ?? []).map((comment) => (
                <section className="comment" key={comment.id}>
                    <div className="article-meta">
                        <Avatar name={comment.name} />
                        <strong>{comment.name}</strong>
                        <time dateTime={comment.created_at}>{formatDate(comment.created_at)}</time>
                    </div>
                    <p>{comment.content ?? 'Comment removed.'}</p>
                    {comment.status === 'visible' && (
                        <>
                            <details>
                                <summary>Reply</summary>
                                <CommentForm post={post} parent={comment.id} />
                            </details>
                            {comment.owned && (
                                <>
                                    <details>
                                        <summary>Edit comment</summary>
                                        <Submit action={`/comments/${comment.id}`} method="patch">
                                            <label>
                                                Comment
                                                <textarea
                                                    required
                                                    name="content"
                                                    defaultValue={comment.content ?? ''}
                                                    maxLength={4000}
                                                />
                                            </label>
                                            <button>Save comment</button>
                                        </Submit>
                                    </details>
                                    <Submit
                                        action={`/comments/${comment.id}`}
                                        method="delete"
                                        confirmation="Delete this comment?"
                                    >
                                        <button>Delete</button>
                                    </Submit>
                                </>
                            )}
                            <Report action={`/posts/${post}/engagement`} comment={comment.id} />
                        </>
                    )}
                    <CommentTree comments={comments} post={post} parent={comment.id} depth={depth + 1} />
                </section>
            ))}
        </div>
    );
}

const workflow: Record<string, [string, string][]> = {
    draft: [
        ['submit', 'Submit for review'],
        ['delete_draft', 'Delete draft'],
    ],
    pending_review: [['withdraw', 'Withdraw submission']],
    approved: [
        ['publish', 'Publish now'],
        ['schedule', 'Schedule'],
        ['revise', 'Return to draft'],
    ],
    published: [
        ['unpublish', 'Unpublish'],
        ['archive', 'Archive'],
    ],
};
const moderation: Record<string, [string, string][]> = {
    pending_review: [
        ['approve', 'Approve'],
        ['reject', 'Reject'],
    ],
    published: [['disable', 'Disable']],
    disabled: [['restore', 'Restore']],
};

function Workflow({ post, admin = false }: { post: Row; admin?: boolean }) {
    const actions = admin
        ? [...(moderation[post.status] ?? []), ['delete', 'Delete article']]
        : (workflow[post.status] ?? []);
    const [selected, setSelected] = useState('');
    if (!actions.length) return null;
    const path = `/${admin ? 'admin' : 'author'}/posts/${post.id}/workflow`;
    return (
        <details>
            <summary>{admin ? 'Moderate article' : 'Publishing actions'}</summary>
            <Submit
                action={path}
                confirmation={
                    ['delete', 'delete_draft', 'archive', 'disable'].includes(selected)
                        ? 'Apply this change to the article?'
                        : undefined
                }
            >
                <label>
                    Action
                    <select
                        name="action"
                        value={selected}
                        required
                        onChange={(event) => setSelected(event.target.value)}
                    >
                        <option value="">Choose action</option>
                        {actions.map(([id, display]) => (
                            <option key={id} value={id}>
                                {display}
                            </option>
                        ))}
                    </select>
                </label>
                {selected === 'schedule' && (
                    <label>
                        Publish at (UTC)
                        <input name="scheduled_at" placeholder="2027-01-05T09:00:00Z" required />
                    </label>
                )}
                {admin && (
                    <label>
                        Reason
                        <input name="reason" maxLength={1000} required />
                    </label>
                )}
                <button>Apply</button>
            </Submit>
        </details>
    );
}

type Draft = {
    title: string;
    excerpt: string;
    content: string;
    category: string;
    tags: string[];
    seoTitle: string;
    seoDescription: string;
};
const formatting = [
    ['Heading', '## ', '', 'Heading'],
    ['Bold', '**', '**', 'bold text'],
    ['Italic', '*', '*', 'italic text'],
    ['Link', '[', '](https://)', 'link text'],
    ['List', '- ', '', 'List item'],
    ['Quote', '> ', '', 'Quote'],
    ['Code', '```\n', '\n```', 'code'],
] as const;

function Editor({ data }: { data: PublishingData }) {
    const post = data.post;
    const editable = !post || ['draft', 'rejected'].includes(post.status);
    const { props } = usePage<{ viewer?: Viewer }>();
    const localKey = `folio-draft:${props.viewer?.username}:${post?.id ?? 'new'}`;
    const [initial, setInitial] = useState<Draft>(() => ({
        title: post?.title ?? '',
        excerpt: post?.excerpt ?? '',
        content: post?.content ?? '',
        category: String(post?.category_id ?? ''),
        tags: (post?.tags ?? []).map(String),
        seoTitle: post?.seo_title ?? '',
        seoDescription: post?.seo_description ?? '',
    }));
    const [draft, setDraft] = useState(initial);
    const [preview, setPreview] = useState(false);
    const [local, setLocal] = useState(false);
    const editor = useRef<HTMLTextAreaElement>(null);
    const dirty = JSON.stringify(draft) !== JSON.stringify(initial);
    const words = draft.content.trim() ? draft.content.trim().split(/\s+/).length : 0;

    useEffect(() => {
        if (!editable) return;
        try {
            const cached = sessionStorage.getItem(`${localKey}:fields`);
            if (cached) {
                setDraft(JSON.parse(cached) as Draft);
                setLocal(true);
            } else {
                const previousBody = sessionStorage.getItem(localKey);
                if (previousBody !== null) {
                    setDraft((value) => ({ ...value, content: previousBody }));
                    setLocal(true);
                }
            }
        } catch {
            setLocal(false);
        }
    }, [editable, localKey]);
    useEffect(() => {
        if (!dirty || !editable) return;
        const warn = (event: BeforeUnloadEvent) => {
            event.preventDefault();
            event.returnValue = '';
        };
        window.addEventListener('beforeunload', warn);
        return () => window.removeEventListener('beforeunload', warn);
    }, [dirty, editable]);

    function change<K extends keyof Draft>(key: K, value: Draft[K]) {
        const next = { ...draft, [key]: value };
        setDraft(next);
        try {
            sessionStorage.setItem(`${localKey}:fields`, JSON.stringify(next));
            setLocal(true);
        } catch {
            setLocal(false);
        }
    }

    function insert(prefix: string, suffix: string, example: string) {
        const field = editor.current;
        if (!field) return;
        const { selectionStart: start, selectionEnd: end } = field;
        const selected = draft.content.slice(start, end) || example;
        const replacement = prefix + selected + suffix;
        const value = draft.content.slice(0, start) + replacement + draft.content.slice(end);
        if (value.length > 80000) return;
        change('content', value);
        requestAnimationFrame(() => {
            field.focus();
            field.setSelectionRange(start + prefix.length, start + prefix.length + selected.length);
        });
    }

    return (
        <div className="editor">
            <div className="editor-status">
                <Badge value={post?.status ?? 'draft'} />
                {post && (
                    <Link className="secondary" href={`/author/posts/${post.id}/preview`}>
                        Preview saved article
                    </Link>
                )}
                {post && !dirty && <Workflow post={post} />}
                {dirty && (
                    <span className="muted" role="status">
                        {local ? 'Autosaved in this tab. Save draft to update the server.' : 'Unsaved changes'}
                    </span>
                )}
            </div>
            {post?.moderation_reason && <p className="notice">{post.moderation_reason}</p>}
            <Form
                method={post ? 'patch' : 'post'}
                action={post ? `/author/posts/${post.id}` : '/author/posts'}
                onSuccess={() => {
                    try {
                        sessionStorage.removeItem(localKey);
                        sessionStorage.removeItem(`${localKey}:fields`);
                    } catch {
                        /* Storage may be disabled. */
                    }
                    setInitial(draft);
                    setLocal(false);
                }}
            >
                {({ errors, processing }) => (
                    <fieldset disabled={!editable || processing} className="editor-layout">
                        <div className="writing-panel stack">
                            <label>
                                Title
                                <input
                                    required
                                    name="title"
                                    placeholder="Article title"
                                    maxLength={160}
                                    value={draft.title}
                                    onChange={(event) => change('title', event.target.value)}
                                />
                            </label>
                            <label>
                                Excerpt
                                <textarea
                                    name="excerpt"
                                    placeholder="Introduce the story in a sentence or two"
                                    maxLength={300}
                                    rows={2}
                                    value={draft.excerpt}
                                    onChange={(event) => change('excerpt', event.target.value)}
                                />
                            </label>
                            <div className="editor-toolbar">
                                <div className="editor-tools" role="group" aria-label="Markdown formatting">
                                    {!preview &&
                                        formatting.map(([name, prefix, suffix, example]) => (
                                            <button
                                                key={name}
                                                type="button"
                                                onClick={() => insert(prefix, suffix, example)}
                                            >
                                                {name}
                                            </button>
                                        ))}
                                </div>
                                <button type="button" onClick={() => setPreview(!preview)} aria-pressed={preview}>
                                    {preview ? 'Back to writing' : 'Preview'}
                                </button>
                            </div>
                            <label hidden={preview}>
                                Article body
                                <textarea
                                    ref={editor}
                                    name="content"
                                    placeholder="Start writing in Markdown…"
                                    required={!preview}
                                    maxLength={80000}
                                    rows={17}
                                    value={draft.content}
                                    onChange={(event) => change('content', event.target.value)}
                                />
                            </label>
                            {preview && (
                                <div className="editor-preview">
                                    <Markdown content={draft.content} />
                                </div>
                            )}
                            <div className="editor-count">
                                <span>{words.toLocaleString('en')} words</span>
                                <span>·</span>
                                <span>{Math.max(1, Math.ceil(words / 220))} min read</span>
                            </div>
                            <Errors errors={errors} />
                            {editable && (
                                <button className="primary" disabled={processing || !draft.content.trim()}>
                                    {processing ? 'Saving…' : 'Save draft'}
                                </button>
                            )}
                        </div>
                        <aside className="editor-settings stack">
                            <h2>Article settings</h2>
                            <label>
                                Category
                                <select
                                    name="category_id"
                                    value={draft.category}
                                    onChange={(event) => change('category', event.target.value)}
                                >
                                    <option value="">Uncategorized</option>
                                    {data.options?.categories.map((category) => (
                                        <option key={category.id} value={category.id}>
                                            {category.name}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <fieldset className="tag-choices">
                                <legend>Tags</legend>
                                {data.options?.tags.map((tag) => (
                                    <label key={tag.id}>
                                        <input
                                            name="tags[]"
                                            type="checkbox"
                                            value={tag.id}
                                            checked={draft.tags.includes(String(tag.id))}
                                            onChange={(event) =>
                                                change(
                                                    'tags',
                                                    event.target.checked
                                                        ? [...draft.tags, String(tag.id)]
                                                        : draft.tags.filter((id) => id !== String(tag.id)),
                                                )
                                            }
                                        />
                                        {tag.name}
                                    </label>
                                ))}
                            </fieldset>
                            <details>
                                <summary>Search appearance</summary>
                                <div className="stack">
                                    <label>
                                        SEO title
                                        <input
                                            name="seo_title"
                                            maxLength={70}
                                            value={draft.seoTitle}
                                            onChange={(event) => change('seoTitle', event.target.value)}
                                        />
                                    </label>
                                    <label>
                                        SEO description
                                        <textarea
                                            name="seo_description"
                                            maxLength={160}
                                            rows={3}
                                            value={draft.seoDescription}
                                            onChange={(event) => change('seoDescription', event.target.value)}
                                        />
                                    </label>
                                </div>
                            </details>
                            {post?.has_image && (
                                <img
                                    className="editor-image"
                                    src={`/post-images/${post.id}`}
                                    alt="Current featured image"
                                />
                            )}
                        </aside>
                    </fieldset>
                )}
            </Form>
            {post && editable && (
                <div className="editor-settings editor-cover">
                    <h2>Featured image</h2>
                    <Submit action={`/author/posts/${post.id}/image`}>
                        <label>
                            Image file
                            <input
                                name="image"
                                type="file"
                                accept="image/png,image/jpeg,image/gif,image/webp"
                                required
                            />
                        </label>
                        <button>Upload image</button>
                    </Submit>
                </div>
            )}
        </div>
    );
}

function UserActions({ row }: { row: Row }) {
    const [action, setAction] = useState('');
    const { props } = usePage<{ viewer?: { username: string } }>();
    if (props.viewer?.username === row.username) return null;
    return (
        <details>
            <summary>Manage account</summary>
            <Submit
                action={`/admin/users/${row.id}`}
                confirmation={
                    action === 'ban'
                        ? `Ban ${row.name} and revoke their active sessions?`
                        : action === 'suspend'
                          ? `Suspend ${row.name} and revoke their active sessions?`
                          : action === 'role'
                            ? `Change the permissions assigned to ${row.name}?`
                            : undefined
                }
            >
                <label>
                    Action
                    <select name="action" value={action} onChange={(event) => setAction(event.target.value)} required>
                        <option value="">Choose action</option>
                        <option value="role">Change role</option>
                        <option value="edit">Edit display name</option>
                        <option value="suspend">Suspend</option>
                        <option value="ban">Ban</option>
                        <option value="restore">Restore</option>
                    </select>
                </label>
                {action === 'edit' && (
                    <label>
                        Display name
                        <input name="value" defaultValue={row.name} maxLength={100} required />
                    </label>
                )}
                {action === 'role' && (
                    <label>
                        Role
                        <select name="value" defaultValue={row.role}>
                            <option>audience</option>
                            <option>author</option>
                            <option>admin</option>
                        </select>
                    </label>
                )}
                <label>
                    Reason
                    <input name="reason" maxLength={1000} required />
                </label>
                <button>Save</button>
            </Submit>
        </details>
    );
}

function AdminCreateUser() {
    return (
        <details className="create-form">
            <summary>Create user</summary>
            <Submit action="/admin/users">
                <label>
                    Name
                    <input name="name" maxLength={100} required />
                </label>
                <label>
                    Username
                    <input name="username" pattern="[A-Za-z0-9_]{3,30}" required />
                </label>
                <label>
                    Email
                    <input name="email" type="email" required />
                </label>
                <label>
                    Temporary password
                    <input name="password" type="password" autoComplete="new-password" required />
                </label>
                <label>
                    Confirm password
                    <input name="password_confirmation" type="password" autoComplete="new-password" required />
                </label>
                <label>
                    Reason
                    <input name="reason" required maxLength={1000} />
                </label>
                <button>Create account</button>
            </Submit>
        </details>
    );
}

function Taxonomy({ section, row }: { section: string; row?: Row }) {
    return (
        <details className="create-form">
            <summary>{row ? 'Manage' : 'Add entry'}</summary>
            <Submit
                action={`/admin/${section}/taxonomy`}
                confirmation={row ? 'Apply this taxonomy change?' : undefined}
            >
                {row && <input name="id" type="hidden" value={row.id} />}
                <label>
                    Name
                    <input name="name" defaultValue={row?.name} maxLength={80} required />
                </label>
                <label>
                    Slug
                    <input name="slug" defaultValue={row?.slug} pattern="[a-z0-9-]+" maxLength={80} required />
                </label>
                <label>
                    Reason
                    <input name="reason" required maxLength={1000} />
                </label>
                <button name="action" value={row ? 'edit' : 'create'}>
                    Save
                </button>
                {row && (
                    <button name="action" value="delete">
                        Delete
                    </button>
                )}
            </Submit>
        </details>
    );
}

function Moderate({ section, row }: { section: string; row: Row }) {
    if (section === 'reports' ? row.status !== 'open' : row.status === 'deleted') return null;
    return (
        <details>
            <summary>{section === 'reports' ? 'Review report' : 'Moderate comment'}</summary>
            <Submit action={`/admin/${section}/${row.id}`} confirmation="Apply this moderation decision?">
                <label>
                    Reason
                    <input name="reason" maxLength={1000} required />
                </label>
                {section === 'reports' ? (
                    <>
                        <button name="action" value="resolve">
                            Resolve
                        </button>
                        <button name="action" value="dismiss">
                            Dismiss
                        </button>
                    </>
                ) : (
                    <button name="action" value={row.status === 'visible' ? 'remove' : 'restore'}>
                        {row.status === 'visible' ? 'Remove' : 'Restore'}
                    </button>
                )}
            </Submit>
        </details>
    );
}

function Management({ data, admin }: { data: PublishingData; admin: boolean }) {
    const section = data.section ?? 'posts';
    const rows = data.rows ?? [];
    const people = ['users', 'authors', 'audience'].includes(section);
    const taxonomy = ['categories', 'tags'].includes(section);
    const articles = ['posts', 'pending'].includes(section);
    const statuses = people
        ? ['active', 'suspended', 'banned']
        : articles || section === 'submissions'
          ? postStatuses
          : section === 'reports'
            ? ['open', 'resolved', 'dismissed']
            : section === 'comments' && admin
              ? ['visible', 'deleted', 'removed']
              : [];
    const useTable = people || (articles && section !== 'pending');
    function actions(row: Row) {
        return (
            <>
                {' '}
                {articles && (
                    <>
                        {!admin && <Link href={`/author/posts/${row.id}/edit`}>Open editor</Link>}
                        <Link href={`/${admin ? 'admin' : 'author'}/posts/${row.id}/preview`}>Preview</Link>
                        <Workflow post={row} admin={admin} />
                    </>
                )}
                {((!admin && section === 'comments') || section === 'reports') && row.slug && (
                    <Link href={`/posts/${row.slug}`}>Open article</Link>
                )}
                {row.post_id && <Link href={`/author/posts/${row.post_id}/preview`}>Preview</Link>}
                {admin && people && <UserActions row={row} />}
                {admin && taxonomy && <Taxonomy section={section} row={row} />}
                {admin && ['comments', 'reports'].includes(section) && <Moderate section={section} row={row} />}
            </>
        );
    }
    return (
        <>
            <div className="management-tools">
                <Filters statuses={statuses} people={people} />
                {!admin && section === 'posts' && (
                    <Link className="primary" href="/author/posts/create">
                        New article
                    </Link>
                )}
                {admin && section === 'users' && <AdminCreateUser />}
                {admin && taxonomy && <Taxonomy section={section} />}
            </div>
            {rows.length === 0 && <Empty />}
            {rows.length > 0 && useTable && (
                <DataTable
                    label={people ? 'People' : 'Articles'}
                    rows={rows}
                    columns={
                        people
                            ? [
                                  {
                                      name: 'User',
                                      sort: (row) => row.name ?? '',
                                      cell: (row) => (
                                          <div className="table-identity">
                                              <Avatar name={row.name ?? ''} />
                                              <div>
                                                  <strong>{row.name}</strong>
                                                  <span className="table-secondary">
                                                      {row.email} · @{row.username}
                                                  </span>
                                              </div>
                                          </div>
                                      ),
                                  },
                                  {
                                      name: 'Role',
                                      sort: (row) => row.role ?? '',
                                      cell: (row) => row.role && <Badge kind="role" value={row.role} />,
                                  },
                                  {
                                      name: 'Account status',
                                      sort: (row) => row.status,
                                      cell: (row) => <Badge value={row.status} />,
                                  },
                                  {
                                      name: 'Joined',
                                      sort: (row) => row.created_at ?? '',
                                      cell: (row) => formatDate(row.created_at),
                                  },
                                  {
                                      name: 'Actions',
                                      cell: (row) => <div className="table-actions">{actions(row)}</div>,
                                  },
                              ]
                            : [
                                  {
                                      name: 'Article',
                                      sort: (row) => row.title,
                                      cell: (row) => (
                                          <div className="table-identity">
                                              {row.has_image && (
                                                  <img
                                                      className="table-thumb"
                                                      src={`/post-images/${row.id}`}
                                                      alt=""
                                                      loading="lazy"
                                                  />
                                              )}
                                              <div>
                                                  <strong>{row.title}</strong>
                                                  {(row.author || row.category) && (
                                                      <span className="table-secondary">
                                                          {[row.author, row.category].filter(Boolean).join(' · ')}
                                                      </span>
                                                  )}
                                              </div>
                                          </div>
                                      ),
                                  },
                                  {
                                      name: 'Status',
                                      sort: (row) => row.status,
                                      cell: (row) => <Badge value={row.status} />,
                                  },
                                  {
                                      name: 'Publication',
                                      sort: (row) => row.published_at ?? row.scheduled_at ?? '',
                                      cell: (row) =>
                                          row.status === 'published'
                                              ? formatDate(row.published_at)
                                              : row.scheduled_at
                                                ? `Scheduled ${formatDate(row.scheduled_at)}`
                                                : '—',
                                  },
                                  {
                                      name: 'Engagement',
                                      cell: (row) => (
                                          <span className="table-secondary">
                                              {row.views} views · {row.likes} likes · {row.comment_count} comments
                                          </span>
                                      ),
                                  },
                                  {
                                      name: 'Actions',
                                      cell: (row) => <div className="table-actions">{actions(row)}</div>,
                                  },
                              ]
                    }
                />
            )}
            {rows.length > 0 && !useTable && (
                <div className="record-list">
                    {rows.map((row) => (
                        <article key={row.id} className="record">
                            <div>
                                {section === 'pending' && row.has_image && (
                                    <img
                                        className="review-cover"
                                        src={`/post-images/${row.id}`}
                                        alt=""
                                        loading="lazy"
                                    />
                                )}
                                <h2>{row.title || row.name || row.action || 'Entry'}</h2>
                                {row.status && <Badge value={row.status} />}
                                {people && (
                                    <p>
                                        {row.email} · @{row.username} · {row.role}
                                    </p>
                                )}
                                {row.author && (
                                    <p>
                                        {[
                                            row.author,
                                            row.category,
                                            row.submitted_at && `Submitted ${formatDate(row.submitted_at)}`,
                                        ]
                                            .filter(Boolean)
                                            .join(' · ')}
                                    </p>
                                )}
                                {row.commenter && <p>{row.commenter}</p>}
                                {row.content && <p>{row.content}</p>}
                                {row.reason && <p>{row.reason}</p>}
                                {row.reporter && (
                                    <p>
                                        {row.comment_id ? `Comment #${row.comment_id}` : 'Article report'} · Reported by{' '}
                                        {row.reporter}
                                        {row.created_at && ` · ${formatDate(row.created_at)}`}
                                    </p>
                                )}
                                {row.moderation_reason && <p>{row.moderation_reason}</p>}
                                {row.scheduled_at && <p>Scheduled for {row.scheduled_at}</p>}
                                {row.post_id && (
                                    <p>
                                        {label(row.action ?? '')} · {label(row.previous_status ?? '')} →{' '}
                                        {label(row.status)} · {row.created_at?.slice(0, 10)}
                                    </p>
                                )}
                                {row.administrator && (
                                    <details>
                                        <summary>
                                            {row.administrator} · {row.resource} #{row.target_id} ·{' '}
                                            {row.created_at?.slice(0, 10)}
                                        </summary>
                                        <pre>
                                            {JSON.stringify(
                                                { previous: row.previous_state, current: row.new_state },
                                                null,
                                                2,
                                            )}
                                        </pre>
                                    </details>
                                )}
                            </div>
                            <div className="record-actions">{actions(row)}</div>
                        </article>
                    ))}
                </div>
            )}
            <Pagination count={rows.length} />
        </>
    );
}

function Notifications({ rows }: { rows: Row[] }) {
    const unread = rows.filter((row) => !row.read_at).length;
    return (
        <>
            <PageHeading
                title="Notifications"
                description={
                    unread
                        ? `${unread} unread ${unread === 1 ? 'notification' : 'notifications'}`
                        : 'Updates from your Folio workspace.'
                }
                actions={
                    unread ? (
                        <Submit action="/notifications/read">
                            <button>
                                <Icon name="check" size={16} />
                                Mark all as read
                            </button>
                        </Submit>
                    ) : undefined
                }
            />
            {!rows.length && <Empty>You’re all caught up.</Empty>}
            {!!rows.length && (
                <div className="notifications-list">
                    {rows.map((row) => (
                        <article className="dashboard-row" key={row.id}>
                            <span>{row.message}</span>
                            {row.created_at && <time dateTime={row.created_at}>{formatDate(row.created_at)}</time>}
                            {!row.read_at && (
                                <span className="status" data-value="open">
                                    Unread
                                </span>
                            )}
                        </article>
                    ))}
                </div>
            )}
        </>
    );
}

export default function Publishing({ title, mode, data }: Props) {
    const view = data as PublishingData;
    const post = data as Post;
    const isArticle = mode === 'post' || mode === 'preview';
    const { url } = usePage();
    const path = url.split('?')[0];
    const social = ['feed', 'categories', 'tags', 'bookmarks', 'history', 'profile', 'post'].includes(mode);
    const content = (
        <>
            <Head title={mode === 'post' ? post.seo_title || title : title}>
                {mode === 'post' && post.seo_description && <meta name="description" content={post.seo_description} />}
            </Head>
            {!['dashboard', 'feed', 'notifications'].includes(mode) && (
                <PageHeading
                    title={post.kind === 'update' ? 'Community post' : mode === 'preview' ? post.title : title}
                />
            )}
            {['feed', 'categories', 'tags', 'bookmarks', 'history', 'profile'].includes(mode) && (
                <Feed data={view} mode={mode} />
            )}
            {isArticle && <Article post={post} preview={mode === 'preview'} />}
            {mode === 'editor' && <Editor key={view.post?.id ?? 'new'} data={view} />}
            {mode === 'dashboard' && <Dashboard data={view} />}
            {mode === 'admin-list' && <Management data={view} admin />}
            {mode === 'author-list' && <Management data={view} admin={false} />}
            {mode === 'notifications' && <Notifications rows={data as Row[]} />}
        </>
    );
    const searchPath = isArticle ? undefined : path === '/' ? '/blog' : path;
    return social ? (
        <SocialLayout searchPath={searchPath}>{content}</SocialLayout>
    ) : (
        <Shell variant={mode}>{content}</Shell>
    );
}
