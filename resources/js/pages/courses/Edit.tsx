import { Head } from '@inertiajs/react';

interface Props {
    course: {
        id: number;
        title: string;
        description: string;
        published: boolean;
    };
}

export default function Edit({ course }: Props) {
    return (
        <>
            <Head title="Editar curso" />

            <p>{course.title}</p>
        </>
    );
}
