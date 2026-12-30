import { Head } from '@inertiajs/react';

interface Props {
    registrationOpen: boolean;
    status?: string;
}

export default function Login({ status }: Props) {
    return (
        <>
            <Head title="Entrar" />

            {status && <p>{status}</p>}
        </>
    );
}
