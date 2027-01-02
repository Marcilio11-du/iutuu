import { Head } from '@inertiajs/react';

interface NoteListItem {
    id: number;
    second: number;
    text: string;
    lessonId: number;
    lessonTitle: string;
    courseTitle: string;
    createdAt: string;
}

interface Props {
    notes: {
        data: NoteListItem[];
    };
    filters: {
        q: string;
    };
}

export default function Index({ notes }: Props) {
    return (
        <>
            <Head title="Notas" />

            <p>{notes.data.length}</p>
        </>
    );
}
