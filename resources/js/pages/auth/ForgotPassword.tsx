import { Head } from '@inertiajs/react';

interface Props {
    status?: string;
}

export default function ForgotPassword({ status }: Props) {
    return (
        <>
            <Head title="Recuperar palavra-passe" />

            {status && <p>{status}</p>}
        </>
    );
}
