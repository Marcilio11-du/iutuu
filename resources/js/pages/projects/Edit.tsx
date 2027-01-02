import { Head } from '@inertiajs/react';

interface Props {
    project: {
        id: number;
        title: string;
    };
}

export default function Edit({ project }: Props) {
    return (
        <>
            <Head title={`Editar ${project.title}`} />
        </>
    );
}
