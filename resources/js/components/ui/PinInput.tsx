import { Field } from './Field';

interface Props {
    label: string;
    name: string;
    error?: string;
    hint?: string;
}

/**
 * A 4 to 6 digit PIN field. It only filters what the browser sends: the server checks the
 * format and hashes the code, and never sends it back.
 */
export function PinInput({ label, name, error, hint }: Props) {
    return (
        <Field
            label={label}
            name={name}
            type="password"
            inputMode="numeric"
            autoComplete="off"
            pattern="[0-9]{4,6}"
            minLength={4}
            maxLength={6}
            required
            error={error}
            hint={hint}
            className="max-w-40 tracking-[0.4em] tabular-nums"
        />
    );
}
