#!/bin/sh
# Run from this directory against a fresh, disposable PostgreSQL database.
# Arguments are absolute paths to the previous and candidate host binaries.
set -eu
: "${DATABASE_URL:?set a disposable PostgreSQL URL}"
export APP_ENV=local
sql() { psql -XqAt -v ON_ERROR_STOP=1 --dbname="$DATABASE_URL" "$@"; }
test "$(sql -c "select count(*) from pg_tables where schemaname = current_schema()")" = 0
"$1" -n migrate
sql <<'SQL'
INSERT INTO users(name, email, password) VALUES ('Owner', 'owner@example.invalid', 'disabled');
INSERT INTO organizations(owner_id, name, slug) SELECT id, 'Example', 'example' FROM users;
INSERT INTO projects(user_id, organization_id, name) SELECT owner_id, id, 'Example project' FROM organizations;
INSERT INTO host_records(name) VALUES ('Retained');
SQL
snapshot() {
    sql <<'SQL'
SELECT row_to_json(m) FROM migrations m ORDER BY id;
SELECT row_to_json(u) FROM users u ORDER BY id;
SELECT row_to_json(o) FROM organizations o ORDER BY id;
SELECT row_to_json(p) FROM projects p ORDER BY id;
SELECT row_to_json(h) FROM host_records h ORDER BY id;
SQL
}
before=$(snapshot)
test "$(sql -c 'select count(*) = count(distinct migration) and count(*) > 0 from migrations')" = t
"$2" -n migrate
after=$(snapshot)
test "$before" = "$after"
echo "Unchanged migration ledger, users, organizations, projects and host records."
