import { Head } from '@inertiajs/react';

interface Props {
    module: {
        id: number;
        course_id: number;
        title: string;
        position: number;
    };
}

export default function Edit({ module }: Props) {
    return (
        <>
            <Head title="Editar módulo" />

            <p>{module.title}</p>
        </>
    );
}
