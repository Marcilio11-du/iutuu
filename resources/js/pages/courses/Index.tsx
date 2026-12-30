import { Head } from '@inertiajs/react';

interface Course {
    id: number;
    title: string;
    published: boolean;
}

interface Props {
    courses: Course[];
}

export default function Index({ courses }: Props) {
    return (
        <>
            <Head title="Cursos" />

            <p>{courses.length}</p>
        </>
    );
}
