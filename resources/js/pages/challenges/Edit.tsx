import { Head } from '@inertiajs/react';

interface Props {
    challenge: {
        id: number;
        title: string;
    };
}

export default function Edit({ challenge }: Props) {
    return (
        <>
            <Head title={`Editar ${challenge.title}`} />
        </>
    );
}
