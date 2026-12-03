// Fails when an image version in the Lagoon setup differs from mise.toml.
import { readFileSync } from 'node:fs';

const find = (file, pattern) => {
    const version = readFileSync(file, 'utf8').match(pattern)?.[1];
    if (version === undefined) {
        throw new Error(`No version matching ${pattern} in ${file}`);
    }
    return version;
};

const checks = [
    {
        tool: 'Rust',
        expected: find('mise.toml', /^rust = "(.+)"$/m),
        actual: find('lagoon/app.dockerfile', /^FROM rust:([\d.]+)-alpine/m),
        file: 'lagoon/app.dockerfile',
    },
    {
        tool: 'Node',
        expected: find('mise.toml', /^node = "(.+)"$/m),
        actual: find('lagoon/app.dockerfile', /^FROM uselagoon\/node-(\d+):/m),
        file: 'lagoon/app.dockerfile',
    },
    {
        tool: 'Postgres',
        expected: find('mise.toml', /^"github:theseus-rs\/postgresql-binaries" = "(\d+)\./m),
        actual: find('docker-compose.yml', /image: uselagoon\/postgres-(\d+):/),
        file: 'docker-compose.yml',
    },
];

const mismatches = checks.filter(({ expected, actual }) => expected !== actual);
for (const { tool, expected, actual, file } of mismatches) {
    console.error(`${tool}: mise.toml has ${expected}, ${file} has ${actual}`);
}
process.exitCode = mismatches.length === 0 ? 0 : 1;
