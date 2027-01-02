import { Head } from '@inertiajs/react';

interface Lesson {
    id: number;
    title: string;
    position: number;
    published: boolean;
}

interface Props {
    module: {
        id: number;
        title: string;
    };
    lessons: Lesson[];
}

export default function Index({ module, lessons }: Props) {
    return (
        <>
            <Head title={module.title} />

            <p>{lessons.length}</p>
        </>
    );
}
