import { Form, Link, router } from '@inertiajs/react';
import { useEffect, useId, useState, type ReactNode } from 'react';
import { formatDate, Icon } from './Interface';
import { Markdown } from './Markdown';
import { ReactionPicker, ReactionTotals } from './ReactionPicker';
import { UserAvatar } from './SocialLayout';

export type FeedPost = {
    id: number;
    slug: string;
    name: string;
    username?: string;
    author_id?: number;
    kind?: string;
    title?: string;
    excerpt?: string;
    content?: string;
    category?: string;
    visibility?: string;
    published_at?: string;
    has_image?: boolean;
    has_avatar?: boolean;
    likes?: number;
    comments?: number;
    shares?: number;
    liked?: boolean;
    bookmarked?: boolean;
    reaction?: string;
    reactions?: Record<string, number>;
};
type Comment = {
    id: number;
    parent_id: number | null;
    name: string;
    content: string | null;
    status: string;
    created_at: string;
};
const audiences: Record<string, string> = {
    public: 'Public',
    members: 'Members',
    followers: 'Followers',
    only_me: 'Only me',
};

function PostAction({
    endpoint,
    action,
    pressed,
    children,
}: {
    endpoint: string;
    action: string;
    pressed: boolean;
    children: ReactNode;
}) {
    return (
        <Form action={endpoint} method="post" options={{ preserveScroll: true }} className="social-post-action">
            {({ processing, errors }) => (
                <>
                    <button type="submit" name="action" value={action} aria-pressed={pressed} disabled={processing}>
                        {children}
                    </button>
                    {!!Object.keys(errors).length && (
                        <p className="field-error" role="alert">
                            This action couldn’t be saved.
                        </p>
                    )}
                </>
            )}
        </Form>
    );
}

function CommentInput({ post, parent, onSuccess }: { post: number; parent?: number; onSuccess: () => void }) {
    return (
        <Form
            action={`/posts/${post}/comments`}
            method="post"
            resetOnSuccess={['content']}
            onSuccess={onSuccess}
            options={{ preserveScroll: true }}
            className="social-comment-input"
        >
            {({ processing, errors }) => (
                <>
                    {parent !== undefined && <input type="hidden" name="parent_id" value={parent} />}
                    <input
                        name="content"
                        aria-label={parent ? 'Write a reply' : 'Write a comment'}
                        placeholder={parent ? 'Write a reply…' : 'Write a comment…'}
                        maxLength={4000}
                        required
                    />
                    <button type="submit" disabled={processing}>
                        {parent ? 'Reply' : 'Post'}
                    </button>
                    {!!Object.keys(errors).length && (
                        <p className="field-error" role="alert">
                            Your comment couldn’t be saved.
                        </p>
                    )}
                </>
            )}
        </Form>
    );
}

function Discussion({ post }: { post: number }) {
    const [result, setResult] = useState<Comment[]>();
    const [error, setError] = useState(false);
    const [revision, setRevision] = useState(0);
    const [reply, setReply] = useState<number>();
    const refresh = () => {
        setReply(undefined);
        setRevision((count) => count + 1);
    };
    useEffect(() => {
        const controller = new AbortController();
        setError(false);
        void fetch(`/community/posts/${post}/comments`, {
            headers: { Accept: 'application/json' },
            signal: controller.signal,
        })
            .then((response) => {
                if (!response.ok || !response.headers.get('content-type')?.includes('application/json'))
                    throw Error('Discussion unavailable');
                return response.json() as Promise<Comment[]>;
            })
            .then(setResult)
            .catch(() => {
                if (!controller.signal.aborted) setError(true);
            });
        return () => controller.abort();
    }, [post, revision]);
    const groups = new Map<number | null, Comment[]>();
    for (const comment of result ?? []) {
        const siblings = groups.get(comment.parent_id);
        if (siblings) siblings.push(comment);
        else groups.set(comment.parent_id, [comment]);
    }
    function thread(parent: number | null, depth = 0): ReactNode {
        const comments = groups.get(parent);
        if (!comments?.length) return null;
        return (
            <ul className={depth > 0 && depth <= 3 ? 'social-thread nested' : 'social-thread'}>
                {comments.map((comment) => (
                    <li key={comment.id}>
                        <div className="social-comment">
                            <UserAvatar viewer={comment} />
                            <div className="social-comment-body">
                                <div className="social-comment-bubble">
                                    <strong>{comment.name}</strong>
                                    <p>{comment.content ?? 'Comment removed.'}</p>
                                </div>
                                <div className="social-comment-meta">
                                    <time dateTime={comment.created_at}>{formatDate(comment.created_at)}</time>
                                    {comment.status === 'visible' && (
                                        <button
                                            type="button"
                                            onClick={() => setReply(reply === comment.id ? undefined : comment.id)}
                                        >
                                            Reply
                                        </button>
                                    )}
                                </div>
                                {reply === comment.id && (
                                    <CommentInput post={post} parent={comment.id} onSuccess={refresh} />
                                )}
                                {thread(comment.id, depth + 1)}
                            </div>
                        </div>
                    </li>
                ))}
            </ul>
        );
    }
    return (
        <div className="social-discussion">
            {error ? (
                <p role="alert">
                    Comments are unavailable.{' '}
                    <button type="button" onClick={refresh}>
                        Retry
                    </button>
                </p>
            ) : result ? (
                result.length ? (
                    thread(null)
                ) : (
                    <p className="muted">No comments yet.</p>
                )
            ) : (
                <p role="status" className="muted">
                    Loading comments…
                </p>
            )}
            <CommentInput post={post} onSuccess={refresh} />
        </div>
    );
}

export function SocialPostCard({
    post,
    signedIn,
    actions,
}: {
    post: FeedPost;
    signedIn: boolean;
    actions?: ReactNode;
}) {
    const [expanded, setExpanded] = useState(false);
    const [shareStatus, setShareStatus] = useState('');
    const discussion = useId();
    const endpoint = `/posts/${post.id}/engagement`;
    const href = `/posts/${post.slug}`;
    const article = post.kind !== 'update';
    const profile = post.username
        ? signedIn
            ? `/community/members/${post.username}`
            : article
              ? `/authors/${post.username}`
              : undefined
        : undefined;
    const author = (
        <>
            <UserAvatar viewer={{ name: post.name, id: post.author_id, has_avatar: post.has_avatar }} />
            <span>
                <strong>{post.name}</strong>
                <small>
                    {post.published_at && <time dateTime={post.published_at}>{formatDate(post.published_at)}</time>}
                    {post.visibility && <> · {audiences[post.visibility]}</>}
                </small>
            </span>
        </>
    );
    async function share() {
        const link = new URL(href, window.location.origin).href;
        try {
            await navigator.clipboard.writeText(link);
            setShareStatus('Link copied.');
            if (signedIn) router.post(endpoint, { action: 'share' }, { preserveScroll: true });
        } catch {
            setShareStatus('Open the post to copy its address.');
        }
    }
    return (
        <article className="social-card social-post">
            <header className="social-card-head">
                {profile ? (
                    <Link className="social-author" href={profile}>
                        {author}
                    </Link>
                ) : (
                    <span className="social-author">{author}</span>
                )}
                {actions ?? (
                    <details className="social-dropdown social-card-menu">
                        <summary className="social-circle" aria-label="Post actions">
                            <Icon name="more" />
                        </summary>
                        <div className="social-popover">
                            <Link href={href}>Open post</Link>
                            <button type="button" onClick={() => void share()}>
                                Copy link
                            </button>
                        </div>
                    </details>
                )}
            </header>
            <div className="social-post-body">
                {article ? (
                    <>
                        {post.excerpt && <p>{post.excerpt}</p>}
                        <Link className="social-article-link" href={href}>
                            {post.category && <small>{post.category}</small>}
                            <h2>{post.title}</h2>
                        </Link>
                    </>
                ) : (
                    <Markdown content={post.content ?? post.excerpt ?? ''} />
                )}
            </div>
            {post.has_image && (
                <Link href={href} className="social-media" aria-label={post.title ? `Open ${post.title}` : 'Open post'}>
                    <img src={`/post-images/${post.id}`} alt="" loading="lazy" decoding="async" />
                </Link>
            )}
            <div className="social-counts">
                <div>
                    <ReactionTotals counts={post.reactions} />
                    {!!post.likes && (
                        <span>
                            {post.likes} {post.likes === 1 ? 'like' : 'likes'}
                        </span>
                    )}
                </div>
                <div>
                    {post.comments !== undefined &&
                        (signedIn ? (
                            <button
                                type="button"
                                aria-expanded={expanded}
                                aria-controls={discussion}
                                onClick={() => setExpanded(!expanded)}
                            >
                                {post.comments} {post.comments === 1 ? 'comment' : 'comments'}
                            </button>
                        ) : (
                            <Link href={href}>
                                {post.comments} {post.comments === 1 ? 'comment' : 'comments'}
                            </Link>
                        ))}
                    {!!post.shares && (
                        <span>
                            {post.shares} {post.shares === 1 ? 'share' : 'shares'}
                        </span>
                    )}
                </div>
            </div>
            <div className="social-reaction-bar">
                {signedIn ? (
                    <>
                        <div className="social-like-group">
                            <PostAction
                                endpoint={endpoint}
                                action={post.liked ? 'unlike' : 'like'}
                                pressed={!!post.liked}
                            >
                                <Icon name="heart" size={17} />
                                {post.liked ? 'Liked' : 'Like'}
                            </PostAction>
                            <ReactionPicker endpoint={endpoint} selected={post.reaction} />
                        </div>
                        <button
                            type="button"
                            aria-expanded={expanded}
                            aria-controls={discussion}
                            onClick={() => setExpanded(!expanded)}
                        >
                            <Icon name="chat" size={17} />
                            Comment
                        </button>
                        <button type="button" onClick={() => void share()}>
                            <Icon name="share" size={17} />
                            Share
                        </button>
                        <PostAction
                            endpoint={endpoint}
                            action={post.bookmarked ? 'unbookmark' : 'bookmark'}
                            pressed={!!post.bookmarked}
                        >
                            <Icon name="bookmark" size={17} />
                            {post.bookmarked ? 'Saved' : 'Save'}
                        </PostAction>
                    </>
                ) : (
                    <>
                        <Link href={href}>
                            <Icon name="book" size={17} />
                            Read
                        </Link>
                        <button type="button" onClick={() => void share()}>
                            <Icon name="share" size={17} />
                            Share
                        </button>
                        <Link href="/login">
                            <Icon name="chat" size={17} />
                            Join discussion
                        </Link>
                    </>
                )}
            </div>
            {shareStatus && (
                <p className="social-share-status" role="status">
                    {shareStatus}
                </p>
            )}
            {signedIn && (
                <div id={discussion} hidden={!expanded}>
                    {expanded && <Discussion post={post.id} />}
                </div>
            )}
        </article>
    );
}
