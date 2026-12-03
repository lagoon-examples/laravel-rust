import { Form, Link, usePoll } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface JobRun {
    id: number;
    dispatched_at: string;
    created_at: string;
}

interface Props {
    laravelVersion: string;
    lagoonProject: string | null;
    lagoonEnvironment: string | null;
    postgresVersion: string | null;
    jobRuns: JobRun[];
    schedulerHeartbeat: string | null;
    now: string;
}

export default function Status(props: Props) {
    usePoll(3000);

    return (
        <main className="mx-auto flex min-h-screen max-w-2xl flex-col gap-6 px-6 py-12 text-zinc-800">
            <header className="flex flex-col gap-1">
                <h1 className="text-2xl font-semibold">Laravel Rust on Lagoon</h1>
                <p className="text-sm text-zinc-500">
                    Each card below checks one part of the setup. The page refreshes every 3 seconds.
                </p>
            </header>

            <Card title="Environment" ok={null}>
                <Row label="Lagoon project" value={props.lagoonProject ?? 'not on Lagoon'} />
                <Row label="Lagoon environment" value={props.lagoonEnvironment ?? 'not on Lagoon'} />
                <Row label="Laravel for Rust" value={props.laravelVersion} />
                <Row label="PostgreSQL" value={props.postgresVersion ?? 'unavailable'} />
            </Card>

            <Card title="Scheduler and shared storage" ok={isRecent(props.schedulerHeartbeat, props.now)}>
                <p className="text-sm text-zinc-500">
                    Every minute, a cron job in the worker writes a timestamp to <code>storage/app</code>. The web
                    server reads it from the same volume.
                </p>
                <Row label="Last heartbeat" value={ago(props.schedulerHeartbeat, props.now)} />
            </Card>

            <Card title="Queue" ok={props.jobRuns.length > 0}>
                <p className="text-sm text-zinc-500">
                    The button queues a job. The worker runs it and stores a row in PostgreSQL.
                </p>
                <Form action="/job-runs" method="post" options={{ preserveScroll: true }}>
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            className="rounded-md bg-zinc-900 px-3 py-1.5 text-sm font-medium text-white disabled:opacity-50"
                        >
                            Dispatch a job
                        </button>
                    )}
                </Form>
                {props.jobRuns.length === 0 ? (
                    <p className="text-sm text-zinc-500">No jobs have run yet.</p>
                ) : (
                    <ul className="flex flex-col gap-1 text-sm">
                        {props.jobRuns.map((run) => (
                            <li key={run.id} className="flex justify-between gap-4">
                                <span>Job #{run.id}</span>
                                <span className="text-zinc-500">
                                    ran {ago(run.created_at, props.now)}, {seconds(run.dispatched_at, run.created_at)}{' '}
                                    after dispatch
                                </span>
                            </li>
                        ))}
                    </ul>
                )}
            </Card>

            <footer className="text-sm text-zinc-500">
                <Link href="/" className="underline underline-offset-4">
                    Back to the welcome page
                </Link>
            </footer>
        </main>
    );
}

function Card({ title, ok, children }: { title: string; ok: boolean | null; children: ReactNode }) {
    return (
        <section className="flex flex-col gap-3 rounded-lg border border-zinc-200 p-5">
            <h2 className="flex items-center gap-2 font-medium">
                {ok !== null && <span className={`size-2.5 rounded-full ${ok ? 'bg-emerald-500' : 'bg-amber-400'}`} />}
                {title}
            </h2>
            {children}
        </section>
    );
}

function Row({ label, value }: { label: string; value: string }) {
    return (
        <div className="flex justify-between gap-4 text-sm">
            <span className="text-zinc-500">{label}</span>
            <span className="font-mono">{value}</span>
        </div>
    );
}

function isRecent(timestamp: string | null, now: string): boolean {
    return timestamp !== null && elapsed(timestamp, now) < 120;
}

function ago(timestamp: string | null, now: string): string {
    return timestamp === null ? 'never' : `${elapsed(timestamp, now)} s ago`;
}

function seconds(from: string, to: string): string {
    return `${elapsed(from, to)} s`;
}

function elapsed(from: string, to: string): number {
    return Math.max(0, Math.round((Date.parse(to) - Date.parse(from)) / 1000));
}
