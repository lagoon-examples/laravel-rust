# Laravel Rust on Lagoon

A [Laravel Rust](https://laravel.com/rust) demo for [Lagoon](https://lagoon.sh). Laravel Rust is pre-1.0, and this demo is not regularly updated.

The commits build the demo step by step:

1. The skeleton from `laravel new --rust`.
2. Local development with mise.
3. The Lagoon setup: everything an existing Laravel Rust application needs to run on Lagoon.
4. A status page at `/status`, linked from the welcome page, that checks each part of the setup: the database, the queue worker, the scheduler and the shared storage.

## Services

- `app`: the compiled binary, serving HTTP and the files in `public/`. No nginx.
- `worker`: the same binary running `queue:work`, plus the scheduler cron job.
- `postgres`: PostgreSQL. A DBaaS database where the cluster provides one.

## Local development

Install [mise](https://mise.jdx.dev/installing-mise.html), then:

```sh
mise prep   # dependencies, .env, local Postgres, migrations
mise dev    # server, queue worker and Vite at http://127.0.0.1:8000
```

Postgres runs on a unix socket in `.postgres/`. Run the scheduler with `mise x -- laravel schedule:work`.

To run the Lagoon images locally, after `mise prep` (it creates the `.env` with `APP_KEY` that docker compose reads): `docker compose up --build`, then open http://localhost:3000 and migrate with `docker compose exec app /app/laravel-rust migrate --force`.

## Deploying to Lagoon

The project needs an `APP_KEY`, the key Laravel encrypts cookies and sessions with. Generate it and store it as a Lagoon variable:

```sh
lagoon add variable -p <project> -N APP_KEY -S runtime -V "$(mise x -- laravel key:generate --show)"
```

Then deploy. Migrations run as a post-rollout task.

### Deployment times

Measured on our test cluster:

- First deployment: about 19 minutes
  - Compiling the application and its 370 dependencies in release mode: 17.5 minutes (about 7 minutes on an Apple M5 Pro MacBook)
  - Frontend build: 20 seconds
  - Lagoon's build setup, image push and rollout: about a minute
- Deployment after a code change (Rust): about 2 minutes
  - Compiling the application: 50 seconds. Docker cache mounts keep the compiled dependencies between builds.
  - Lagoon's build setup, image push and rollout: about a minute

## Lagoon integration

The third commit adds `lagoon/app.dockerfile`, `docker-compose.yml` and `.lagoon.yml`, and changes the application in a few places. What each change does, and why:

- Configuration is read directly from the environment, so every process gets the same values, including post-rollout tasks and `lagoon ssh -C` commands, which skip the container's entrypoint:
  - `lagoon/app.dockerfile`: static values (`SERVER_HOST`, `SERVER_PORT`, drivers)
  - `src/config/database.rs`: the database URL, from Lagoon's `POSTGRES_*` variables or the `postgres-single` defaults
  - `src/config/app.rs`: `APP_URL`, from `LAGOON_ROUTE`
- Routing: `src/app.rs` trusts the Lagoon router as a proxy, so URLs use `https`, and accepts the hosts of all the environment's routes (`LAGOON_ROUTES`, read in `src/config/lagoon.rs`).
- Storage: `app` and `worker` share a volume at `storage/app`, where uploaded and generated files live.
- Scheduler: a cron job in `worker`, only in the `main` environment. Add other environments under `environments` in `.lagoon.yml`. If you scale `worker`, mark tasks with `on_one_runner` (callbacks also need a `name`).
- Versions: `mise.toml` sets the versions of both the local tools and the Lagoon images. `mise prep` fails when the image versions in `lagoon/app.dockerfile` or `docker-compose.yml` differ.
