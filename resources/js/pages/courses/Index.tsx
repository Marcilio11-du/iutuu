import { Head } from '@inertiajs/react';

interface CourseCard {
    id: number;
    title: string;
    summary?: string;
    coverUrl?: string | null;
    lessonsCount?: number;
    durationSeconds?: number;
    progressPercent?: number;
    published?: boolean;
}

interface Props {
    courses: CourseCard[] | { data: CourseCard[] };
    filters?: {
        q: string;
        state: 'all' | 'in_progress' | 'done';
    };
    continueWatching?: {
        lesson: { id: number; title: string };
        course: { id: number; title: string };
        moduleTitle: string;
        positionSeconds: number;
        durationSeconds: number;
    } | null;
}

export default function Index({ courses }: Props) {
    const list = Array.isArray(courses) ? courses : courses.data;

    return (
        <>
            <Head title="Cursos" />

            <p>{list.length}</p>
        </>
    );
}
