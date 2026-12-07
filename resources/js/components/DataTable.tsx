import { type ReactNode, useState } from 'react';
import { Icon } from './Interface';

type Column<T> = { name: string; cell: (row: T) => ReactNode; sort?: (row: T) => string };

export function DataTable<T extends { id: number }>({
    label,
    rows,
    columns,
}: {
    label: string;
    rows: T[];
    columns: Column<T>[];
}) {
    const [sort, setSort] = useState<{ column: number; descending: boolean }>();
    const read = sort && columns[sort.column]?.sort;
    const sorted =
        read && sort ? [...rows].sort((a, b) => read(a).localeCompare(read(b)) * (sort.descending ? -1 : 1)) : rows;
    return (
        <div className="table-scroll" tabIndex={0} role="region" aria-label={label}>
            <table className="data-table">
                <caption className="sr-only">{label}. Sorting applies to the current page.</caption>
                <thead>
                    <tr>
                        {columns.map(({ name, sort: key }, index) => (
                            <th
                                key={name}
                                scope="col"
                                aria-sort={
                                    sort?.column === index ? (sort.descending ? 'descending' : 'ascending') : undefined
                                }
                            >
                                {key ? (
                                    <button
                                        type="button"
                                        onClick={() =>
                                            setSort({
                                                column: index,
                                                descending: sort?.column === index && !sort.descending,
                                            })
                                        }
                                        title={`Sort this page by ${name}`}
                                    >
                                        {name}
                                        <Icon name="down" size={12} />
                                    </button>
                                ) : (
                                    name
                                )}
                            </th>
                        ))}
                    </tr>
                </thead>
                <tbody>
                    {sorted.map((row) => (
                        <tr key={row.id}>
                            {columns.map((column) => (
                                <td key={column.name}>{column.cell(row)}</td>
                            ))}
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
