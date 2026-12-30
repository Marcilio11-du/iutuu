import { Head } from '@inertiajs/react';

interface Student {
    id: number;
    name: string;
    email: string;
    active: boolean;
    lastSeenAt: string | null;
}

interface Props {
    students: {
        data: Student[];
    };
    filters: {
        q: string;
    };
}

export default function Index({ students, filters }: Props) {
    return (
        <>
            <Head title="Alunos" />

            <p>{filters.q}</p>
            <p>{students.data.length}</p>
        </>
    );
}
