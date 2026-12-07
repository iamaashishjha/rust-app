import { Form, Link, router, usePage } from '@inertiajs/react';
import { type ReactNode, useEffect, useState } from 'react';
import { Avatar, Icon, type IconName } from './Interface';
import type { Viewer } from './Journal';

export type SocialViewer = Viewer & { id?: number; has_avatar?: boolean };
type Notification = { id: number; message: string; read_at?: string };
type Item = [string, string, IconName];

export function UserAvatar({
    viewer,
    size = 'normal',
}: {
    viewer: { name: string; id?: number; has_avatar?: boolean };
    size?: 'normal' | 'large';
}) {
    return (
        <span className={`social-avatar ${size}`}>
            {viewer.id && viewer.has_avatar ? (
                <img src={`/community/profile-images/${viewer.id}/avatar`} alt="" />
            ) : (
                <Avatar name={viewer.name} />
            )}
        </span>
    );
}

function SearchInput({ href, q, item, sort }: { href: string; q: string; item?: string; sort?: string }) {
    return (
        <Form key={href + q} className="social-search" method="get" action={href}>
            {item && <input type="hidden" name="item" value={item} />}
            {sort && <input type="hidden" name="sort" value={sort} />}
            <button type="submit" aria-label="Submit search">
                <Icon name="search" size={17} />
            </button>
            <input
                type="search"
                name="q"
                aria-label="Global search"
                placeholder={href === '/community' ? 'Search Folio' : 'Search articles'}
                autoComplete="off"
                defaultValue={q}
            />
        </Form>
    );
}

function Dropdown({
    label,
    icon,
    children,
    avatar,
}: {
    label: string;
    icon?: IconName;
    children: ReactNode;
    avatar?: SocialViewer;
}) {
    return (
        <details
            className="social-dropdown"
            onBlur={(event) => {
                if (event.relatedTarget && !event.currentTarget.contains(event.relatedTarget))
                    event.currentTarget.open = false;
            }}
            onKeyDown={(event) => {
                if (event.key === 'Escape' && event.currentTarget.open) {
                    event.currentTarget.open = false;
                    event.currentTarget.querySelector('summary')?.focus();
                }
            }}
        >
            <summary className="social-circle" aria-label={label} title={label}>
                {avatar ? <UserAvatar viewer={avatar} /> : icon && <Icon name={icon} size={19} />}
            </summary>
            <div className="social-popover">{children}</div>
        </details>
    );
}

function NotificationDropdown({ rows }: { rows: Notification[] }) {
    return (
        <Dropdown
            label={rows.some((row) => !row.read_at) ? 'Notifications, unread updates' : 'Notifications'}
            icon="bell"
        >
            <h2>Notifications</h2>
            {!rows.length && <p className="muted">No recent updates.</p>}
            {!!rows.length && (
                <ul className="social-notifications">
                    {rows.map((row) => (
                        <li key={row.id}>
                            {row.message}
                            {!row.read_at && <span className="notification-dot" aria-label="Unread" />}
                        </li>
                    ))}
                </ul>
            )}
            <Link href="/notifications">View all notifications</Link>
        </Dropdown>
    );
}

function destinations(viewer?: SocialViewer): Item[] {
    return viewer
        ? [
              ['News Feed', '/community', 'home'],
              ['Following', '/community?following=true', 'people'],
              ['Articles', '/audience/feed', 'book'],
              ['Saved posts', '/audience/bookmarks', 'bookmark'],
              ['Categories', '/audience/categories', 'tag'],
              ['Trending', '/audience/feed?sort=trending', 'chart'],
              ['My profile', `/community/members/${viewer.username}`, 'people'],
              ['Settings', '/settings', 'panel'],
          ]
        : [
              ['Home', '/', 'home'],
              ['Articles', '/blog', 'book'],
              ['Categories', '/blog/categories', 'tag'],
              ['Trending', '/blog?sort=trending', 'chart'],
              ['Tags', '/blog/tags', 'tag'],
          ];
}

function navigationActive(url: string, href: string) {
    const [path, search] = url.split('?');
    const [target, parameters] = href.split('?');
    const current = new URLSearchParams(search);
    if (parameters)
        return (
            path === target && [...new URLSearchParams(parameters)].every(([key, value]) => current.get(key) === value)
        );
    if (target === '/community') return path === target && !current.has('following');
    if (target === '/blog' || target === '/audience/feed') {
        return (
            !current.has('sort') &&
            (path === target || path.startsWith('/posts/') || (target === '/audience/feed' && path === '/audience'))
        );
    }
    return path === target;
}

function NavigationLinks({ items, url, iconsOnly = false }: { items: Item[]; url: string; iconsOnly?: boolean }) {
    return items.map(([label, href, icon]) => (
        <Link
            key={href}
            href={href}
            title={label}
            aria-label={label}
            aria-current={navigationActive(url, href) ? 'page' : undefined}
        >
            <Icon name={icon} size={iconsOnly ? 24 : 20} />
            <span className={iconsOnly ? 'sr-only' : undefined}>{label}</span>
        </Link>
    ));
}

export function SocialLayout({
    children,
    viewer: suppliedViewer,
    notifications,
    searchPath,
}: {
    children: ReactNode;
    viewer?: SocialViewer;
    notifications?: Notification[];
    searchPath?: string;
}) {
    const { props, url } = usePage<{ viewer?: SocialViewer; status?: string }>();
    const viewer = suppliedViewer ?? props.viewer;
    const [path, query] = url.split('?');
    const parameters = new URLSearchParams(query);
    const searchRoute = searchPath ?? (viewer ? '/community' : '/blog');
    const keepFilters = path === searchRoute;
    const [dark, setDark] = useState(false);
    const [loading, setLoading] = useState(false);
    const [dismissed, setDismissed] = useState<string>();
    useEffect(() => {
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
            if (detail.visit.method === 'get') timer = setTimeout(() => setLoading(true), 230);
        });
        const finish = router.on('finish', stop);
        return () => {
            clearTimeout(timer);
            finish();
            start();
        };
    }, []);
    const items = destinations(viewer);
    const primary = items.slice(0, 4);
    const flash = props.status ? `${url}:${props.status}` : undefined;
    const toggleTheme = () => {
        localStorage.setItem('folio-theme', dark ? 'light' : 'dark');
        setDark(!dark);
    };
    const workspace = viewer?.role === 'admin' ? '/admin' : viewer?.role === 'author' ? '/author' : undefined;
    return (
        <div className="folio social-layout" data-theme={dark ? 'dark' : 'light'}>
            <a className="skip-link" href="#social-main">
                Skip to feed
            </a>
            <header className="social-topbar">
                <div className="social-top-start">
                    <Link href={viewer ? '/community' : '/'} className="social-brand" aria-label="Folio home">
                        <span>F</span>
                        <strong>Folio</strong>
                    </Link>
                    <SearchInput
                        href={searchRoute}
                        q={parameters.get('q') ?? ''}
                        item={keepFilters ? (parameters.get('item') ?? undefined) : undefined}
                        sort={keepFilters ? (parameters.get('sort') ?? undefined) : undefined}
                    />
                </div>
                <nav className="social-top-links" aria-label="Primary">
                    <NavigationLinks items={primary} url={url} iconsOnly />
                </nav>
                <div className="social-top-actions">
                    <Dropdown label="Application menu" icon="grid">
                        <h2>Folio</h2>
                        <nav className="social-menu-links" aria-label="Application">
                            <NavigationLinks items={items} url={url} />
                        </nav>
                        {workspace && <Link href={workspace}>Open workspace</Link>}
                    </Dropdown>
                    {viewer &&
                        (notifications ? (
                            <NotificationDropdown rows={notifications} />
                        ) : (
                            <Link
                                href="/notifications"
                                className="social-circle"
                                aria-label="Notifications"
                                title="Notifications"
                            >
                                <Icon name="bell" size={19} />
                            </Link>
                        ))}
                    <button
                        type="button"
                        className="social-circle social-theme"
                        aria-label={dark ? 'Use light theme' : 'Use dark theme'}
                        title={dark ? 'Light theme' : 'Dark theme'}
                        onClick={toggleTheme}
                    >
                        <Icon name={dark ? 'sun' : 'moon'} size={19} />
                    </button>
                    {viewer ? (
                        <Dropdown label="Account menu" avatar={viewer}>
                            <Link className="social-account-label" href={`/community/members/${viewer.username}`}>
                                <UserAvatar viewer={viewer} />
                                <strong>{viewer.name}</strong>
                            </Link>
                            <Link href="/settings">Account settings</Link>
                            {workspace && <Link href={workspace}>Open workspace</Link>}
                            <Form action="/logout" method="post">
                                {({ processing }) => (
                                    <button type="submit" disabled={processing}>
                                        Sign out
                                    </button>
                                )}
                            </Form>
                        </Dropdown>
                    ) : (
                        <Link className="primary social-signin" href="/login">
                            Sign in
                        </Link>
                    )}
                </div>
            </header>
            <aside className="social-left">
                {viewer && (
                    <Link href={`/community/members/${viewer.username}`} className="social-left-account">
                        <UserAvatar viewer={viewer} />
                        <strong>{viewer.name}</strong>
                    </Link>
                )}
                <nav aria-label="Shortcuts">
                    <NavigationLinks items={items} url={url} />
                </nav>
                {workspace && (
                    <Link className="social-workspace-link" href={workspace}>
                        <Icon name="panel" />
                        Open workspace
                    </Link>
                )}
                {!viewer && (
                    <Link className="primary" href="/register">
                        Join Folio
                    </Link>
                )}
            </aside>
            <main id="social-main" className="social-main" aria-busy={loading}>
                {loading && (
                    <div className="social-skeleton" role="status">
                        <span className="sr-only">Loading feed</span>
                        <i />
                        <i />
                        <i />
                    </div>
                )}
                {flash && dismissed !== flash && (
                    <div className="status-toast">
                        <div role="status">
                            <Icon name="check" />
                            {props.status}
                        </div>
                        <button
                            type="button"
                            className="icon-button"
                            aria-label="Dismiss message"
                            onClick={() => setDismissed(flash)}
                        >
                            <Icon name="close" size={15} />
                        </button>
                    </div>
                )}
                {children}
            </main>
            <nav className="social-mobile-nav" aria-label="Mobile navigation">
                <NavigationLinks items={primary} url={path + (query ? `?${query}` : '')} iconsOnly />
            </nav>
        </div>
    );
}
