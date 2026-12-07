import { formatDate, Icon, type IconName } from './Interface';

export function MetricCard({ label, value, icon }: { label: string; value: number; icon: IconName }) {
    return (
        <article className="metric-card">
            <div className="metric-head">
                <span>{label}</span>
                <Icon name={icon} size={17} />
            </div>
            <strong>{value.toLocaleString('en')}</strong>
        </article>
    );
}

export function ChartCard({
    title,
    points,
    previous,
}: {
    title: string;
    points: { day: string; value: number }[];
    previous?: number;
}) {
    const max = Math.max(1, ...points.map((point) => point.value));
    const total = points.reduce((sum, point) => sum + point.value, 0);
    const change = previous === undefined ? null : total - previous;
    return (
        <figure>
            <figcaption>{title}</figcaption>
            <p>{total.toLocaleString('en')} in this period</p>
            {change !== null && (
                <p>
                    {change === 0
                        ? 'Same as previous 7 days'
                        : `${Math.abs(change)} ${change > 0 ? 'more' : 'fewer'} than previous 7 days`}
                </p>
            )}
            <div className="bars" aria-hidden="true">
                {points.map(({ day, value }) => (
                    <div className="bar-slot" key={day} title={`${formatDate(day)} · ${value}`}>
                        <div className="bar" style={{ height: `${(value / max) * 100}%` }} />
                    </div>
                ))}
            </div>
            <div className="chart-axis">
                <span>{formatDate(points[0]?.day)}</span>
                <span>{formatDate(points.at(-1)?.day)}</span>
            </div>
            <details className="chart-data">
                <summary>View daily values</summary>
                <ul>
                    {points.map(({ day, value }) => (
                        <li key={day}>
                            {formatDate(day)} · {value}
                        </li>
                    ))}
                </ul>
            </details>
        </figure>
    );
}

export function Distribution({ title, rows }: { title: string; rows: { label: string; value: number }[] }) {
    const total = Math.max(
        1,
        rows.reduce((sum, row) => sum + row.value, 0),
    );
    return (
        <figure>
            <figcaption>{title}</figcaption>
            <ul className="distribution">
                {rows.map((row) => (
                    <li key={row.label}>
                        <span>{row.label}</span>
                        <meter value={row.value} max={total} aria-label={`${row.label}: ${row.value}`} />
                        <strong>{row.value}</strong>
                    </li>
                ))}
            </ul>
        </figure>
    );
}
