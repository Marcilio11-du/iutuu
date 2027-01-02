import { Head } from '@inertiajs/react';

interface RecommendedCourse {
    id: number;
    title: string;
    summary: string;
    area: string;
    averageRating: number | null;
    ratingsCount: number;
}

interface Props {
    recommendations: RecommendedCourse[];
    filters: {
        area: string;
        minRating: number | null;
        q: string;
    };
}

export default function Index({ recommendations }: Props) {
    return (
        <>
            <Head title="Recomendações" />

            <p>{recommendations.length}</p>
        </>
    );
}
