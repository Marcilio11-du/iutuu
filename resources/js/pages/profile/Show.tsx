import { Head } from '@inertiajs/react';

import AiKeySection from './AiKeySection';

interface Props {
    user: {
        name: string;
        email: string;
    };
    status?: string;
}

export default function Show({ user, status }: Props) {
    return (
        <>
            <Head title="Perfil" />

            <p>{user.name}</p>
            <p>{user.email}</p>
            {status && <p>{status}</p>}

            <AiKeySection />
        </>
    );
}
