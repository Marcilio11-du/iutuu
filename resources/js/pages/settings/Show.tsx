import { Head } from '@inertiajs/react';

interface Props {
    registrationOpen: boolean;
}

export default function Show({ registrationOpen }: Props) {
    return (
        <>
            <Head title="Definições" />

            <p>{registrationOpen ? 'A chave de registo está ligada.' : 'A chave de registo está desligada.'}</p>
        </>
    );
}
