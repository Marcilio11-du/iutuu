import { Head } from '@inertiajs/react';

interface TimelineItem {
    date: string;
    kind: 'lesson' | 'course' | 'milestone';
    title: string;
    courseTitle?: string | null;
}

interface Props {
    summary: {
        hours: number;
        lessons: number;
        courses: number;
    };
    activity: {
        date: string;
        minutes: number;
    }[];
    timeline: {
        data: TimelineItem[];
    };
}

export default function Index({ summary, timeline }: Props) {
    return (
        <>
            <Head title="Jornada" />

            <p>{summary.lessons}</p>
            <p>{timeline.data.length}</p>
        </>
    );
}
