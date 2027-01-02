import { Head } from '@inertiajs/react';

interface Props {
    course: {
        id: number;
        title: string;
        description: string;
        published: boolean;
        progressPercent: number;
        modules: {
            id: number;
            title: string;
            lessons: {
                id: number;
                title: string;
                description: string;
                durationSeconds: number;
                status: 'not_started' | 'in_progress' | 'done';
            }[];
        }[];
    };
    nextLessonId: number | null;
}

export default function Show({ course }: Props) {
    return (
        <>
            <Head title={course.title} />

            <p>{course.title}</p>
            <p>{course.modules.length}</p>
        </>
    );
}
