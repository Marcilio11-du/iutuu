import { Head } from '@inertiajs/react';

interface ProjectLink {
    label: string;
    url: string;
    icon: string | null;
}

interface ProjectDetail {
    id: number;
    title: string;
    coverUrl: string | null;
    descriptionHtml: string;
    links: ProjectLink[];
}

interface Props {
    project: ProjectDetail;
}

export default function Show({ project }: Props) {
    return (
        <>
            <Head title={project.title} />

            <h1>{project.title}</h1>
            <div dangerouslySetInnerHTML={{ __html: project.descriptionHtml }} />
        </>
    );
}
