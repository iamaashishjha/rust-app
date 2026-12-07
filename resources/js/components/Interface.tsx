import type { ReactNode } from 'react';

const paths = {
    home: 'M3 10.5 12 3l9 7.5V21h-6v-6H9v6H3z',
    photo: 'M3 5h18v14H3zM3 16l5-5 4 4 3-3 6 6M16 9h.01',

    book: 'M4 19V5a2 2 0 0 1 2-2h13v18H6a2 2 0 0 1 0-4h13M8 7h7m-7 4h5',
    panel: 'M3 5h18v14H3zM9 5v14',
    grid: 'M3 3h7v7H3zm11 0h7v7h-7zM3 14h7v7H3zm11 0h7v7h-7z',
    people: 'M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2m20 0v-2a4 4 0 0 0-3-4M13 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0zm4-4a4 4 0 0 1 0 8',
    file: 'M6 3h8l4 4v14H6zM14 3v5h4M9 13h6m-6 4h6',
    chart: 'M4 4v16h16M8 16v-4m4 4V7m4 9v-6m4 6V5',
    chat: 'M20 11a8 8 0 0 1-8 8H4l1.5-3A8 8 0 1 1 20 11Z',
    clock: 'M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0zm-9-5v5l3 2',
    bookmark: 'M6 4h12v17l-6-4-6 4z',
    tag: 'M3 4h8l10 10-7 7L3 10zM7 8h.01',
    shield: 'M12 22s7-3 7-9V5l-7-3-7 3v8c0 6 7 9 7 9zm-3-10 2 2 4-4',
    search: 'M16 10a6 6 0 1 1-12 0 6 6 0 0 1 12 0zm-2 4 6 6',
    bell: 'M5 17h14l-2-3V9a5 5 0 0 0-10 0v5zm5 3a2 2 0 0 0 4 0',
    sun: 'M16 12a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1m0-14-1 1M6 18l-1 1',
    moon: 'M20 16a9 9 0 0 1-12-12 9 9 0 1 0 12 12z',
    chevron: 'm9 5 7 7-7 7',
    down: 'm6 9 6 6 6-6',
    plus: 'M12 5v14M5 12h14',
    more: 'M5 12h.01m7 0h.01m7 0h.01',
    close: 'm6 6 12 12M18 6 6 18',
    check: 'm5 12 4 4L19 6',
    heart: 'M20 8c0 5-8 10-8 10S4 13 4 8a4 4 0 0 1 8-1 4 4 0 0 1 8 1z',
    share: 'M12 15V3m-4 4 4-4 4 4M5 11v9h14v-9',
    inbox: 'M4 5h16l2 8v6H2v-6zm-2 8h6l2 3h4l2-3h6',
};
export type IconName = keyof typeof paths;

export function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
    return (
        <svg
            width={size}
            height={size}
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.65"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
            className="ui-icon"
        >
            <path d={paths[name]} />
        </svg>
    );
}

export function Avatar({ name }: { name: string }) {
    const initials = name
        .trim()
        .split(/\s+/)
        .slice(0, 2)
        .map((word) => word[0]?.toUpperCase())
        .join('');
    return (
        <span className="avatar" aria-hidden="true">
            {initials || '•'}
        </span>
    );
}

export function Badge({ value, kind = 'status' }: { value: string; kind?: 'status' | 'role' }) {
    return (
        <span className={`status badge-${kind}`} data-value={value}>
            {value.replaceAll('_', ' ')}
        </span>
    );
}

export function PageHeading({
    title,
    description,
    actions,
}: {
    title: string;
    description?: string;
    actions?: ReactNode;
}) {
    return (
        <div className="page-heading">
            <div>
                <h1>{title}</h1>
                {description && <p>{description}</p>}
            </div>
            {actions && <div className="page-actions">{actions}</div>}
        </div>
    );
}

export function formatDate(value?: string) {
    if (!value) return undefined;
    const date = new Date(value);
    if (Number.isNaN(date.valueOf())) return value;
    return new Intl.DateTimeFormat('en', { month: 'short', day: 'numeric', year: 'numeric', timeZone: 'UTC' }).format(
        date,
    );
}
