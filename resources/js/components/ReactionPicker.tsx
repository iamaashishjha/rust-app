import { Form } from '@inertiajs/react';
import { useRef } from 'react';
import { Icon } from './Interface';

const reactions = [
    ['like', '👍', 'Like'],
    ['love', '❤️', 'Love'],
    ['haha', '😂', 'Haha'],
    ['wow', '😮', 'Wow'],
    ['sad', '😢', 'Sad'],
    ['angry', '😡', 'Angry'],
] as const;

export function ReactionPicker({ endpoint, selected }: { endpoint: string; selected?: string }) {
    const picker = useRef<HTMLDetailsElement>(null);
    const current = reactions.find(([key]) => key === selected);

    function close() {
        if (!picker.current) return;
        picker.current.open = false;
        picker.current.querySelector('summary')?.focus();
    }

    return (
        <details
            ref={picker}
            className="reaction-picker"
            onKeyDown={(event) => {
                if (event.key === 'Escape' && event.currentTarget.open) close();
            }}
            onBlur={(event) => {
                if (event.relatedTarget && !event.currentTarget.contains(event.relatedTarget))
                    event.currentTarget.open = false;
            }}
        >
            <summary
                className={`secondary reaction-trigger${current ? ' selected' : ''}`}
                aria-label={current ? `Change reaction: ${current[2]}` : 'Choose a reaction'}
            >
                <span aria-hidden="true">{current?.[1] ?? '🙂'}</span>
                <span>{current?.[2] ?? 'React'}</span>
                <Icon name="down" size={12} />
            </summary>
            <div className="reaction-menu">
                <Form action={endpoint} method="post" options={{ preserveScroll: true }} onSuccess={close}>
                    {({ processing, errors }) => (
                        <>
                            <fieldset disabled={processing} className="reaction-options">
                                <legend className="sr-only">Choose an emoji reaction</legend>
                                <input type="hidden" name="action" value="react" />
                                {reactions.map(([key, emoji, name]) => (
                                    <button
                                        key={key}
                                        type="submit"
                                        name="value"
                                        value={key}
                                        title={name}
                                        aria-label={name}
                                        aria-pressed={selected === key}
                                    >
                                        <span aria-hidden="true">{emoji}</span>
                                    </button>
                                ))}
                            </fieldset>
                            {!!Object.keys(errors).length && (
                                <p className="field-error" role="alert">
                                    Couldn’t save your reaction.
                                </p>
                            )}
                        </>
                    )}
                </Form>
                {current && (
                    <Form action={endpoint} method="post" options={{ preserveScroll: true }} onSuccess={close}>
                        {({ processing, errors }) => (
                            <>
                                <button
                                    className="remove-reaction"
                                    type="submit"
                                    name="action"
                                    value="unreact"
                                    disabled={processing}
                                >
                                    Remove reaction
                                </button>
                                {!!Object.keys(errors).length && (
                                    <p className="field-error" role="alert">
                                        Couldn’t remove your reaction.
                                    </p>
                                )}
                            </>
                        )}
                    </Form>
                )}
            </div>
        </details>
    );
}

export function ReactionTotals({ counts }: { counts?: Record<string, number> }) {
    const active = reactions.filter(([key]) => (counts?.[key] ?? 0) > 0);
    if (!active.length) return null;
    return (
        <ul className="reaction-totals" aria-label="Article reactions">
            {active.map(([key, emoji, name]) => (
                <li key={key} title={`${name}: ${counts?.[key]}`}>
                    <span aria-hidden="true">{emoji}</span>
                    <span className="sr-only">{name}: </span> {counts?.[key]}
                </li>
            ))}
        </ul>
    );
}
