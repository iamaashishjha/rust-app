import { Form, Link, router, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useRef, useState } from 'react';
import { Avatar, Icon, type IconName } from './Interface';

export type Viewer = { name: string; role: string; username: string };
type Entry = [label: string, href: string, icon: IconName];
type Group = { title: string; links: Entry[] };

const reading: Group = {
    title: 'Library',
    links: [
        ['Community', '/community', 'people'],
        ['Articles', '/audience', 'book'],
        ['Categories', '/audience/categories', 'tag'],
        ['Tags', '/audience/tags', 'tag'],
        ['Bookmarks', '/audience/bookmarks', 'bookmark'],
        ['Reading history', '/audience/history', 'clock'],
    ],
};
const author: Group[] = [
    {
        title: 'Publishing studio',
        links: [
            ['Overview', '/author', 'grid'],
            ['My articles', '/author/posts', 'file'],
            ['Submissions', '/author/submissions', 'clock'],
            ['Comments', '/author/comments', 'chat'],
            ['Analytics', '/author/analytics', 'chart'],
        ],
    },
];
const admin: Group[] = [
    {
        title: 'Administration',
        links: [
            ['Overview', '/admin', 'grid'],
            ['Users', '/admin/users', 'people'],
            ['Authors', '/admin/authors', 'people'],
            ['Audience', '/admin/audience', 'people'],
        ],
    },
    {
        title: 'Publishing',
        links: [
            ['Articles', '/admin/posts', 'file'],
            ['Approval queue', '/admin/posts/pending', 'clock'],
            ['Categories', '/admin/categories', 'tag'],
            ['Tags', '/admin/tags', 'tag'],
        ],
    },
    {
        title: 'Moderation',
        links: [
            ['Comments', '/admin/comments', 'chat'],
            ['Reports', '/admin/reports', 'shield'],
            ['Member reports', '/admin/member-reports', 'shield'],
            ['Audit log', '/admin/audit-logs', 'file'],
        ],
    },
];

function activeLink(path: string, href: string) {
    return (
        path === href ||
        (href !== '/admin' && href !== '/author' && href !== '/audience' && path.startsWith(`${href}/`)) ||
        (href === '/audience' && (/^\/(posts|authors)\//.test(path) || path === '/audience/feed'))
    );
}

function Brand({ viewer, publicPage }: { viewer?: Viewer; publicPage?: boolean }) {
    return (
        <Link className="brand" href={publicPage || !viewer ? '/' : '/dashboard'}>
            <span className="brand-icon">
                <Icon name="book" size={20} />
            </span>
            <span className="brand-name">Folio</span>
        </Link>
    );
}

function Navigation({ groups, path, close }: { groups: Group[]; path: string; close?: () => void }) {
    return (
        <nav className="workspace-nav" aria-label="Workspace">
            {groups.map((group) => (
                <details key={group.title} open>
                    <summary>
                        <span>{group.title}</span>
                        <Icon name="down" size={13} />
                    </summary>
                    <div className="nav-links">
                        {group.links.map(([label, href, icon]) => {
                            const active =
                                activeLink(path, href) &&
                                !group.links.some(
                                    ([, other]) =>
                                        other !== href && other.startsWith(`${href}/`) && activeLink(path, other),
                                );
                            return (
                                <Link
                                    className={active ? 'nav-active' : ''}
                                    href={href}
                                    key={href}
                                    title={label}
                                    aria-label={label}
                                    aria-current={active ? (path === href ? 'page' : 'location') : undefined}
                                    onSuccess={close}
                                >
                                    <Icon name={icon} />
                                    <span>{label}</span>
                                </Link>
                            );
                        })}
                    </div>
                </details>
            ))}
        </nav>
    );
}

function AccountMenu({ viewer }: { viewer: Viewer }) {
    const menu = useRef<HTMLDetailsElement>(null);
    return (
        <details
            ref={menu}
            className="account-menu"
            onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget)) event.currentTarget.open = false;
            }}
            onKeyDown={(event) => {
                if (event.key === 'Escape') {
                    event.currentTarget.open = false;
                    event.currentTarget.querySelector('summary')?.focus();
                }
            }}
        >
            <summary aria-label={`Account menu for ${viewer.name}`}>
                <Avatar name={viewer.name} />
                <Icon name="down" size={14} />
            </summary>
            <div className="account-popover">
                <div className="account-identity">
                    <strong>{viewer.name}</strong>
                    <span>{viewer.role}</span>
                </div>
                <Link
                    href="/profile"
                    onSuccess={() => {
                        if (menu.current) menu.current.open = false;
                    }}
                >
                    Profile
                </Link>
                <Link
                    href="/settings"
                    onSuccess={() => {
                        if (menu.current) menu.current.open = false;
                    }}
                >
                    Account settings
                </Link>
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <button type="submit" disabled={processing}>
                            Sign out
                        </button>
                    )}
                </Form>
            </div>
        </details>
    );
}

function Breadcrumbs({ path, groups }: { path: string; groups: Group[] }) {
    const entries = groups.flatMap((group) => group.links);
    const current = entries.filter(([, href]) => activeLink(path, href)).sort((a, b) => b[1].length - a[1].length)[0];
    const page = usePage<{ title?: string }>().props.title;
    return (
        <nav className="breadcrumbs" aria-label="Breadcrumb">
            <Link href="/dashboard">Workspace</Link>
            <Icon name="chevron" size={12} />
            {current && current[1] !== path && current[0] !== page ? (
                <Link href={current[1]}>{current[0]}</Link>
            ) : (
                <span aria-current="page">
                    {current?.[0] ?? page ?? path.split('/').filter(Boolean).at(-1)?.replaceAll('-', ' ')}
                </span>
            )}
        </nav>
    );
}

function StatusToast({ message }: { message: string }) {
    const [dismissed, setDismissed] = useState(false);
    if (dismissed) return null;
    return (
        <div className="status-toast">
            <div role="status">
                <Icon name="check" />
                <span>{message}</span>
            </div>
            <button
                type="button"
                className="icon-button"
                aria-label="Dismiss message"
                onClick={() => setDismissed(true)}
            >
                <Icon name="close" size={15} />
            </button>
        </div>
    );
}

export function Shell({
    children,
    variant = 'workspace',
    publicPage = false,
}: {
    children: ReactNode;
    variant?: string;
    publicPage?: boolean;
}) {
    const { props, url } = usePage<{ viewer?: Viewer; status?: string }>();
    const viewer = props.viewer;
    const workspace = !!viewer && !publicPage;
    const path = url.split('?')[0];
    const groups = [...(viewer?.role === 'admin' ? admin : viewer?.role === 'author' ? author : []), reading];
    const [collapsed, setCollapsed] = useState(false);
    const [dark, setDark] = useState(false);
    const [loading, setLoading] = useState(false);
    const drawer = useRef<HTMLDialogElement>(null);
    const search = useRef<HTMLInputElement>(null);
    useEffect(() => {
        setCollapsed(localStorage.getItem('folio-sidebar') === 'collapsed');
        const media = matchMedia('(prefers-color-scheme: dark)');
        const sync = () =>
            setDark((localStorage.getItem('folio-theme') ?? (media.matches ? 'dark' : 'light')) === 'dark');
        sync();
        media.addEventListener('change', sync);
        return () => media.removeEventListener('change', sync);
    }, []);
    useEffect(() => {
        let timer: ReturnType<typeof setTimeout> | undefined;
        const stop = () => {
            clearTimeout(timer);
            setLoading(false);
        };
        const start = router.on('start', ({ detail }) => {
            stop();
            if (detail.visit.method === 'get') timer = setTimeout(() => setLoading(true), 200);
        });
        const finish = router.on('finish', stop);
        function shortcut(event: KeyboardEvent) {
            if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k' && search.current?.offsetParent) {
                event.preventDefault();
                search.current.focus();
            }
        }
        window.addEventListener('keydown', shortcut);
        return () => {
            clearTimeout(timer);
            start();
            finish();
            window.removeEventListener('keydown', shortcut);
        };
    }, []);
    const toggleTheme = () => {
        localStorage.setItem('folio-theme', dark ? 'light' : 'dark');
        setDark(!dark);
    };
    const theme = (
        <button
            className="icon-button"
            type="button"
            aria-label={dark ? 'Use light theme' : 'Use dark theme'}
            onClick={toggleTheme}
            title={dark ? 'Light theme' : 'Dark theme'}
        >
            <Icon name={dark ? 'sun' : 'moon'} />
        </button>
    );
    const closeDrawer = () => drawer.current?.close();
    return (
        <div
            className="folio workbench"
            data-theme={dark ? 'dark' : 'light'}
            data-view={variant}
            data-collapsed={collapsed}
        >
            <a className="skip-link" href="#folio-main">
                Skip to content
            </a>
            {workspace && viewer && (
                <aside className="folio-sidebar">
                    <div className="sidebar-top">
                        <Brand viewer={viewer} />
                        <button
                            type="button"
                            className="icon-button sidebar-toggle"
                            aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
                            aria-expanded={!collapsed}
                            onClick={() => {
                                localStorage.setItem('folio-sidebar', collapsed ? 'expanded' : 'collapsed');
                                setCollapsed(!collapsed);
                            }}
                        >
                            <Icon name="panel" />
                        </button>
                    </div>
                    <Navigation key={collapsed ? 'compact' : 'expanded'} groups={groups} path={path} />
                    <div className="sidebar-account">
                        <Link href="/profile" title="Your profile">
                            <Avatar name={viewer.name} />
                            <span>
                                <strong>{viewer.name}</strong>
                                <small>{viewer.role}</small>
                            </span>
                        </Link>
                        {theme}
                    </div>
                </aside>
            )}
            <div className="workspace-content">
                <header className="folio-header">
                    {workspace && viewer ? (
                        <>
                            <button
                                className="icon-button mobile-toggle"
                                type="button"
                                aria-label="Open workspace navigation"
                                aria-haspopup="dialog"
                                onClick={() => drawer.current?.showModal()}
                            >
                                <Icon name="panel" />
                            </button>
                            <Breadcrumbs path={path} groups={groups} />
                            <Form
                                className="global-search"
                                action={variant === 'community' ? '/community' : '/audience/feed'}
                                method="get"
                            >
                                <Icon name="search" size={16} />
                                <input
                                    ref={search}
                                    type="search"
                                    name="q"
                                    required
                                    aria-label={
                                        variant === 'community' ? 'Search community' : 'Search published articles'
                                    }
                                    placeholder={variant === 'community' ? 'Search community' : 'Search articles'}
                                />
                                <kbd>⌘/Ctrl K</kbd>
                            </Form>
                            <div className="account-nav">
                                <Link
                                    className="icon-button"
                                    href="/notifications"
                                    aria-label="Notifications"
                                    title="Notifications"
                                >
                                    <Icon name="bell" />
                                </Link>
                                {theme}
                                <AccountMenu viewer={viewer} />
                            </div>
                        </>
                    ) : (
                        <>
                            <Brand viewer={viewer} publicPage />
                            <nav className="public-nav" aria-label="Public navigation">
                                <Link href="/blog">Articles</Link>
                                <Link href="/blog/categories">Categories</Link>
                                <Link href="/blog/tags">Tags</Link>
                            </nav>
                            <div className="account-nav">
                                {theme}
                                {viewer ? (
                                    <Link className="secondary" href="/dashboard">
                                        Dashboard
                                    </Link>
                                ) : (
                                    <>
                                        {path !== '/login' && (
                                            <Link className="secondary" href="/login">
                                                Sign in
                                            </Link>
                                        )}
                                        {path !== '/register' && (
                                            <Link className="primary" href="/register">
                                                Join Folio
                                            </Link>
                                        )}
                                    </>
                                )}
                            </div>
                        </>
                    )}
                </header>
                {workspace && viewer && (
                    <dialog
                        ref={drawer}
                        className="navigation-drawer"
                        aria-label="Workspace navigation"
                        onClick={(event) => {
                            if (event.target === event.currentTarget) closeDrawer();
                        }}
                    >
                        <div className="drawer-inner">
                            <div className="sidebar-top">
                                <Brand viewer={viewer} />
                                <button
                                    className="icon-button"
                                    type="button"
                                    aria-label="Close navigation"
                                    onClick={closeDrawer}
                                >
                                    <Icon name="close" />
                                </button>
                            </div>
                            <Form
                                className="global-search drawer-search"
                                action="/audience/feed"
                                method="get"
                                onSuccess={closeDrawer}
                            >
                                <Icon name="search" size={16} />
                                <input
                                    name="q"
                                    type="search"
                                    required
                                    aria-label={
                                        variant === 'community' ? 'Search community' : 'Search published articles'
                                    }
                                    placeholder={variant === 'community' ? 'Search community' : 'Search articles'}
                                />
                            </Form>
                            <Navigation groups={groups} path={path} close={closeDrawer} />
                        </div>
                    </dialog>
                )}
                <main
                    id="folio-main"
                    className={workspace || publicPage ? 'folio-main' : 'folio-main folio-guest'}
                    aria-busy={loading}
                >
                    {loading && (
                        <div className="folio-loading" role="status">
                            <span className="sr-only">Loading page</span>
                            <span />
                            <span />
                            <span />
                        </div>
                    )}
                    {props.status && <StatusToast key={`${url}:${props.status}`} message={props.status} />}
                    {children}
                </main>
            </div>
        </div>
    );
}

export function Empty({ children = 'Nothing here yet.' }: { children?: ReactNode }) {
    return (
        <div className="empty">
            <Icon name="inbox" size={24} />
            <p>{children}</p>
        </div>
    );
}
