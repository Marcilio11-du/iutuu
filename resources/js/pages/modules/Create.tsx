import { Head } from '@inertiajs/react';

interface Props {
    course: {
        id: number;
        title: string;
    };
}

export default function Create({ course }: Props) {
    return (
        <>
            <Head title="Criar módulo" />

            <p>{course.title}</p>
        </>
    );
}
