import { Head } from '@inertiajs/react';

interface Props {
    registrationOpen: boolean;
    status?: string;
    flash: {
        sessionRevoked?: boolean;
    };
}

export default function Login({ status, flash }: Props) {
    return (
        <>
            <Head title="Entrar" />

            {status && <p>{status}</p>}
            {flash.sessionRevoked && (
                <p role="alert">
                    Entraste noutro dispositivo e esta sessão foi terminada, porque a conta permite duas sessões ao
                    mesmo tempo.
                </p>
            )}
        </>
    );
}
