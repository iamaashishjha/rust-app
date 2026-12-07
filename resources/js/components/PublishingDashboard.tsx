import { Link, usePage } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';
import type { PublishingData } from '../pages/Publishing';
import { ChartCard, Distribution, MetricCard } from './Analytics';
import { Badge, formatDate, Icon, type IconName, PageHeading } from './Interface';
import { Empty, type Viewer } from './Journal';

export function Dashboard({ data }: { data: PublishingData }) {
    const { props } = usePage<{ viewer?: Viewer }>();
    const admin = props.viewer?.role === 'admin';
    const [range, setRange] = useState(14);
    const history = data.chart ?? [];
    const days = history.slice(-range);
    const previous = range === 7 && history.length >= 14 ? history.slice(-14, -7) : null;
    const series = admin ? (['registrations', 'published', 'views'] as const) : (['views', 'published'] as const);
    const titles = { registrations: 'User registrations', published: 'Articles published', views: 'Article views' };
    const count = (name: string) => data.metrics?.find((metric) => metric.label === name)?.value;
    const cards: [string, string, IconName][] = admin
        ? [
              ['Users', 'Total users', 'people'],
              ['Authors', 'Authors', 'people'],
              ['Audience', 'Audience', 'people'],
              ['Published', 'Published articles', 'book'],
              ['Pending Review', 'Pending approvals', 'clock'],
              ['Comments', 'Comments', 'chat'],
              ['Reactions', 'Reactions', 'heart'],
              ['Reports', 'Open reports', 'shield'],
          ]
        : [
              ['Articles', 'Articles', 'file'],
              ['Published', 'Published', 'book'],
              ['Draft', 'Drafts', 'file'],
              ['Pending Review', 'Pending review', 'clock'],
              ['Views', 'Total views', 'chart'],
              ['Likes', 'Likes', 'heart'],
              ['Comments', 'Comments', 'chat'],
              ['Reactions', 'Reactions', 'heart'],
          ];
    const statuses = ['Draft', 'Pending Review', 'Approved', 'Published', 'Rejected', 'Disabled', 'Archived'];
    return (
        <>
            <PageHeading
                title={admin ? 'Administration' : 'Publishing studio'}
                description={`Welcome, ${props.viewer?.name ?? 'reader'}. ${admin ? 'Monitor accounts, publishing, and moderation.' : 'Manage your articles and see how readers engage.'}`}
                actions={
                    admin ? (
                        <>
                            <Link className="secondary" href="/admin/users">
                                <Icon name="people" />
                                Manage users
                            </Link>
                            <Link className="primary" href="/admin/posts/pending">
                                Review submissions
                            </Link>
                        </>
                    ) : (
                        <Link className="primary" href="/author/posts/create">
                            <Icon name="plus" />
                            New article
                        </Link>
                    )
                }
            />
            <div className="metrics">
                {cards.map(([key, label, icon]) => {
                    const value = count(key);
                    return value === undefined ? null : (
                        <MetricCard key={key} label={label} value={value} icon={icon} />
                    );
                })}
            </div>
            <div className="chart-title">
                <div>
                    <h2 className="section-title">Activity</h2>
                    <span className="dashboard-date">{formatDate(data.chart?.at(-1)?.day)}</span>
                </div>
                <label className="chart-range">
                    Chart period
                    <select value={range} onChange={(event) => setRange(Number(event.target.value))}>
                        <option value={7}>Last 7 days</option>
                        <option value={14}>Last 14 days</option>
                    </select>
                </label>
            </div>
            <div className="charts">
                {series.map((kind) => (
                    <ChartCard
                        key={kind}
                        title={titles[kind]}
                        points={days.map((day) => ({ day: day.day, value: day[kind] ?? 0 }))}
                        previous={previous?.reduce((total, day) => total + (day[kind] ?? 0), 0)}
                    />
                ))}
            </div>
            <div className="charts">
                {admin && (
                    <Distribution
                        title="People by role"
                        rows={[
                            {
                                label: 'Admin',
                                value: Math.max(
                                    0,
                                    (count('Users') ?? 0) - (count('Authors') ?? 0) - (count('Audience') ?? 0),
                                ),
                            },
                            { label: 'Author', value: count('Authors') ?? 0 },
                            { label: 'Audience', value: count('Audience') ?? 0 },
                        ]}
                    />
                )}
                <Distribution
                    title="Articles by status"
                    rows={statuses.flatMap((label) => {
                        const value = count(label);
                        return value === undefined ? [] : [{ label, value }];
                    })}
                />
            </div>
            <section className="dashboard-panel">
                <div className="chart-title">
                    <h2 className="section-title">Recent articles</h2>
                    <Link href={admin ? '/admin/posts' : '/author/posts'}>View articles</Link>
                </div>
                {!data.rows?.length && <Empty>No articles yet.</Empty>}
                {data.rows?.map((row) => (
                    <div className="dashboard-row" key={row.id}>
                        <Link href={`/${admin ? 'admin' : 'author'}/posts/${row.id}/preview`}>{row.title}</Link>
                        <Badge value={row.status} />
                        <span>{row.views} views</span>
                    </div>
                ))}
            </section>
            {admin && (
                <div className="overview-grid">
                    <Overview title="Recent users" href="/admin/users">
                        {data.recent_users?.map((user) => (
                            <li key={user.username}>
                                {user.name} · {user.role}
                            </li>
                        ))}
                    </Overview>
                    <Overview title="Popular articles" href="/admin/posts">
                        {data.popular?.map((post) => (
                            <li key={post.id}>
                                <Link href={`/posts/${post.slug}`}>{post.title}</Link> · {post.views} views
                            </li>
                        ))}
                    </Overview>
                    <Overview title="Active authors" href="/admin/authors">
                        {data.active_authors?.map((author) => (
                            <li key={author.username}>
                                <Link href={`/authors/${author.username}`}>{author.name}</Link> · {author.total}{' '}
                                articles
                            </li>
                        ))}
                    </Overview>
                    <Overview title="Recent reports" href="/admin/reports">
                        {data.recent_reports?.map((report) => (
                            <li key={report.id}>
                                {report.reason} · {report.status}
                            </li>
                        ))}
                    </Overview>
                    <Overview title="Recent actions" href="/admin/audit-logs">
                        {data.recent_actions?.map((entry, index) => (
                            <li key={index}>
                                {entry.administrator} · {entry.action} {entry.resource}
                            </li>
                        ))}
                    </Overview>
                    <Overview title="Pending moderation" href="/admin/posts/pending">
                        {data.rows
                            ?.filter((row) => row.status === 'pending_review')
                            .map((row) => (
                                <li key={row.id}>
                                    <Link href={`/admin/posts/${row.id}/preview`}>{row.title}</Link>
                                </li>
                            ))}
                    </Overview>
                </div>
            )}
        </>
    );
}

function Overview({ title, href, children }: { title: string; href: string; children: ReactNode }) {
    return (
        <section>
            <h2>
                <Link href={href}>{title}</Link>
            </h2>
            {Array.isArray(children) && children.length ? (
                <ul>{children}</ul>
            ) : (
                <p className="muted">No activity yet.</p>
            )}
        </section>
    );
}
