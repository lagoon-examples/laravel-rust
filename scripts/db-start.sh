#!/usr/bin/env bash
set -euo pipefail

if [ ! -f "$PGDATA/PG_VERSION" ]; then
  initdb --username=postgres --auth=trust > /dev/null
fi

if ! pg_isready -q; then
  pg_ctl --log="$PGHOST/postgres.log" --options="-k $PGHOST -h ''" --wait start > /dev/null
fi

if [ -z "$(psql -U postgres -d postgres -Atc "SELECT 1 FROM pg_database WHERE datname = 'laravel'")" ]; then
  createdb -U postgres laravel
fi
