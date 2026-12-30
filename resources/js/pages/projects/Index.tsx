import { Head } from '@inertiajs/react';

interface ProjectLink {
    label: string;
    icon: string | null;
}

interface ProjectSummary {
    id: number;
    title: string;
    coverUrl: string | null;
    links: ProjectLink[];
}

interface Props {
    projects: ProjectSummary[];
}

export default function Index({ projects }: Props) {
    return (
        <>
            <Head title="Projectos" />

            <p>{projects.length}</p>
        </>
    );
}
