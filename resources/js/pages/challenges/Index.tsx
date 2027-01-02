import { Head } from '@inertiajs/react';

interface ChallengeRow {
    id: number;
    title: string;
    courseTitle: string;
    done: boolean;
}

interface Props {
    challenges: ChallengeRow[];
    filters: {
        state: string;
    };
}

export default function Index({ challenges }: Props) {
    return (
        <>
            <Head title="Desafios" />

            <p>{challenges.length}</p>
        </>
    );
}
