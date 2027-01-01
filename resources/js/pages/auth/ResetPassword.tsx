import { Head } from '@inertiajs/react';

interface Props {
    token: string;
    email: string;
}

export default function ResetPassword({ token, email }: Props) {
    return (
        <>
            <Head title="Redefinir palavra-passe" />

            <input type="hidden" name="token" value={token} />
            <p>{email}</p>
        </>
    );
}
