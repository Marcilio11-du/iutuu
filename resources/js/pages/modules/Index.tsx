import { Head } from '@inertiajs/react';

interface Module {
    id: number;
    title: string;
    position: number;
}

interface Props {
    course: {
        id: number;
        title: string;
    };
    modules: Module[];
}

export default function Index({ course, modules }: Props) {
    return (
        <>
            <Head title={course.title} />

            <p>{modules.length}</p>
        </>
    );
}
