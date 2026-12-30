import { Head } from '@inertiajs/react';

interface Props {
    module: {
        id: number;
        title: string;
    };
}

export default function Create({ module }: Props) {
    return (
        <>
            <Head title="Criar aula" />

            <p>{module.title}</p>
        </>
    );
}
