import type { ReactNode } from 'react';

function safeUrl(url: string) {
    if (/^\/(?![\\/])[^\\]*$/.test(url)) return url;
    try {
        const parsed = new URL(url);
        return parsed.protocol === 'https:' || parsed.protocol === 'http:' ? parsed.href : undefined;
    } catch {
        return undefined;
    }
}

function inline(text: string): ReactNode[] {
    const pattern = /(!?\[([^\]\n]{1,250})\]\(([^\s)]+)\)|\*\*([^*]+)\*\*|\*([^*]+)\*|`([^`]+)`)/g;
    const result: ReactNode[] = [];
    let last = 0;
    for (const match of text.matchAll(pattern)) {
        const index = match.index;
        result.push(text.slice(last, index));
        if (match[2]) {
            const href = safeUrl(match[3]);
            if (!href) result.push(match[2]);
            else if (match[0].startsWith('!'))
                result.push(<img key={index} src={href} alt={match[2]} loading="lazy" referrerPolicy="no-referrer" />);
            else
                result.push(
                    <a key={index} href={href} rel="nofollow noreferrer">
                        {match[2]}
                    </a>,
                );
        } else if (match[4]) result.push(<strong key={index}>{match[4]}</strong>);
        else if (match[5]) result.push(<em key={index}>{match[5]}</em>);
        else result.push(<code key={index}>{match[6]}</code>);
        last = index + match[0].length;
    }
    result.push(text.slice(last));
    return result;
}

function cells(line: string) {
    return line
        .trim()
        .replace(/^\||\|$/g, '')
        .split('|')
        .map((cell) => cell.trim());
}

function tableStart(header: string, separator?: string) {
    if (!header.includes('|') || !separator?.includes('|')) return false;
    const columns = cells(header);
    const rule = cells(separator);
    return columns.length === rule.length && rule.every((cell) => /^:?-{3,}:?$/.test(cell));
}

export function Markdown({ content }: { content: string }) {
    const lines = content.replace(/\r\n/g, '\n').split('\n');
    const blocks: ReactNode[] = [];
    let index = 0;
    while (index < lines.length) {
        const key = index;
        const line = lines[index++];
        if (!line.trim()) continue;
        const imageLine = /^!\[([^\]]+)\]\(([^\s)]+)\)$/.exec(line.trim());
        const image = imageLine && safeUrl(imageLine[2]);
        if (image && imageLine) {
            blocks.push(
                <figure key={key}>
                    <img src={image} alt={imageLine[1]} loading="lazy" decoding="async" referrerPolicy="no-referrer" />
                    <figcaption>{imageLine[1]}</figcaption>
                </figure>,
            );
        } else if (tableStart(line, lines[index])) {
            const headers = cells(line);
            index++;
            const rows: string[][] = [];
            while (index < lines.length && lines[index].includes('|')) rows.push(cells(lines[index++]));
            blocks.push(
                <div className="markdown-table" key={key} tabIndex={0} role="region" aria-label="Article table">
                    <table>
                        <thead>
                            <tr>
                                {headers.map((header, i) => (
                                    <th scope="col" key={i}>
                                        {inline(header)}
                                    </th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {rows.map((row, i) => (
                                <tr key={i}>
                                    {headers.map((_, column) => (
                                        <td key={column}>{inline(row[column] ?? '')}</td>
                                    ))}
                                </tr>
                            ))}
                        </tbody>
                    </table>
                </div>,
            );
        } else if (line.startsWith('```')) {
            const code: string[] = [];
            while (index < lines.length && !lines[index].startsWith('```')) code.push(lines[index++]);
            index++;
            blocks.push(
                <pre key={key}>
                    <code>{code.join('\n')}</code>
                </pre>,
            );
        } else if (/^#{1,6} /.test(line)) {
            const level = Math.min(line.indexOf(' '), 4);
            const Heading = level === 1 ? 'h2' : level === 2 ? 'h3' : level === 3 ? 'h4' : 'h5';
            blocks.push(<Heading key={key}>{inline(line.slice(line.indexOf(' ') + 1))}</Heading>);
        } else if (/^(?:[-*]|\d+\.) /.test(line)) {
            const ordered = /^\d/.test(line);
            const List = ordered ? 'ol' : 'ul';
            const rule = ordered ? /^\d+\. / : /^[-*] /;
            const items = [line.replace(rule, '')];
            while (index < lines.length && rule.test(lines[index])) items.push(lines[index++].replace(rule, ''));
            blocks.push(
                <List key={key}>
                    {items.map((item, i) => (
                        <li key={i}>{inline(item)}</li>
                    ))}
                </List>,
            );
        } else if (line.startsWith('> ')) {
            const quote = [line.slice(2)];
            while (index < lines.length && lines[index].startsWith('> ')) quote.push(lines[index++].slice(2));
            blocks.push(<blockquote key={key}>{inline(quote.join(' '))}</blockquote>);
        } else {
            const paragraph = [line];
            while (
                index < lines.length &&
                lines[index].trim() &&
                !tableStart(lines[index], lines[index + 1]) &&
                !lines[index].startsWith('![') &&
                !/^(?:```|#{1,6} |[-*] |\d+\. |> )/.test(lines[index])
            )
                paragraph.push(lines[index++]);
            blocks.push(<p key={key}>{inline(paragraph.join(' '))}</p>);
        }
    }
    return <div className="article-copy">{blocks}</div>;
}
