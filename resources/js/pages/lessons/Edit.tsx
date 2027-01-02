import { Head } from '@inertiajs/react';

interface Props {
    lesson: {
        id: number;
        module_id: number;
        title: string;
        description: string;
        position: number;
        published: boolean;
    };
}

export default function Edit({ lesson }: Props) {
    return (
        <>
            <Head title="Editar aula" />

            <p>{lesson.title}</p>
        </>
    );
}
