import { Head } from '@inertiajs/react';

interface Props {
    challenge: {
        id: number;
        title: string;
        bodyHtml: string;
        attachments: { label: string; url: string }[];
        done: boolean;
    };
}

export default function Show({ challenge }: Props) {
    return (
        <>
            <Head title={challenge.title} />

            <h1>{challenge.title}</h1>
            <div dangerouslySetInnerHTML={{ __html: challenge.bodyHtml }} />
        </>
    );
}
