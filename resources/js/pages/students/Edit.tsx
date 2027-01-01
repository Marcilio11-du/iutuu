import { Head } from '@inertiajs/react';

interface Props {
    student: {
        id: number;
        name: string;
        email: string;
        active: boolean;
    };
}

export default function Edit({ student }: Props) {
    return (
        <>
            <Head title="Editar aluno" />

            <p>{student.name}</p>
        </>
    );
}
