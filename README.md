# App Auctions - Auction Platform

[![Nuxt.js](https://img.shields.io/badge/Nuxt.js-4.7-00DC82?logo=nuxt.js)](https://nuxt.com)
[![Vue.js](https://img.shields.io/badge/Vue.js-3.5-4FC08D?logo=vue.js)](https://vuejs.org)
[![Rust](https://img.shields.io/badge/Rust-1.85+-000000?logo=rust)](https://www.rust-lang.org)
[![Actix Web](https://img.shields.io/badge/Actix_Web-4.22-2E073B)](https://actix.rs)
[![Diesel](https://img.shields.io/badge/Diesel-2.3_+_diesel--async-FFC145)](https://diesel.rs)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-4.3-06B6D4?logo=tailwind-css)](https://tailwindcss.com)
[![FlyonUI](https://img.shields.io/badge/FlyonUI-2.4-7C3AED)](https://flyonui.com)
[![Docker](https://img.shields.io/badge/Docker-Compose-2496ED?logo=docker)](https://docker.com)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

> Modern and scalable online auction platform, connecting sellers and buyers in real time.

![App Auctions Preview](./frontend/app/assets/images/screenshot-1.webp)

## Table of Contents

- [Overview](#overview)
- [Features](#features)
- [Architecture](#architecture)
- [Technologies](#technologies)
- [Prerequisites](#prerequisites)
- [Environment Configuration](#environment-configuration)
- [Running Locally](#running-locally)
  - [Option A (recommended): Proctor + Procfile](#option-a-recommended-proctor--procfile)
  - [Option B: Manual setup](#option-b-manual-setup)
  - [Option C: Full stack with Docker Compose](#option-c-full-stack-with-docker-compose)
- [Docker Compose Reference](#docker-compose-reference)
- [Usage](#usage)
- [Ports and URLs](#ports-and-urls)
- [Deployment](#deployment)
- [Project Structure](#project-structure)
- [API Documentation](#api-documentation)
- [Troubleshooting](#troubleshooting)
- [Contributing](#contributing)
- [License](#license)
- [Authors](#authors)
- [Acknowledgments](#acknowledgments)

## Overview

**App Auctions** is an auction marketplace built on top of the
`app-boilerplate-rust-nuxt` base: a Rust/Actix Web API and a Nuxt 4 frontend.
The system provides:

- Auction catalogue with categories, images, search, nearby search, favorites,
  likes and views
- Transactional bidding (row-locked), buy-now that opens the order, and an
  auction scheduler that closes due auctions every 30 seconds
- Orders, payments, invoices, wallets, wallet transactions, withdrawals and
  commissions
- End-to-end encrypted chat: conversations, messages, receipts and Signal-style
  prekey bundles (the server never sees a private key)
- Notifications and notification preferences, reports and moderation,
  follow/block social graph
- The complete boilerplate platform: authentication (JWT + refresh rotation,
  2FA/TOTP, magic link), RBAC with roles and permissions, audit log hash chain,
  rate limiting, CSRF, security headers, WebSocket pub/sub over Redis
- Internationalization: backend messages from the server locale; frontend split
  locale files in English, Spanish and Brazilian Portuguese

## Features

### For sellers

- Listing creation with photos, starting price, bid increments and an optional
  buy-now price
- Real-time bid tracking over WebSocket
- Integrated end-to-end encrypted chat with buyers

### For buyers

- Search by category and keywords, nearby search, favorites and likes
- Real-time bidding, plus buy-now checkout that opens the order
- Bid history, purchase history (orders) and notifications

### Administration

- Dashboard with real-time metrics
- User, role and permission management (RBAC)
- Auction and report moderation
- Orders, wallets, withdrawals, commissions and financial reports

### Security

- JWT authentication with refresh-token rotation
- 2FA/TOTP and magic-link login for account protection
- Rate limiting per endpoint, CSRF protection, audit log hash chain
- Configurable CORS and security headers (HSTS, CSP, etc.)

## Architecture

```mermaid
flowchart LR
    subgraph Client["Browser"]
        FE["Frontend<br/>(Nuxt 4)"]
    end
    subgraph BE["Backend<br/>(Rust / Actix Web)"]
        API["REST API<br/>/api/v1"]
        WS["WebSocket pub/sub"]
    end
    PG[("PostgreSQL")]
    RD[("Redis")]
    FE -->|"proxied /api/v1/**"| API
    FE -.->|"ws(s)://.../api/v1/ws"| WS
    API --> PG
    API --> RD
    WS --> RD
```

The frontend proxies `/api/v1/**` through Nitro (the backend URL stays
server-side) and ships as a Cloudflare Worker through `wrangler`.

In the Docker stack, nginx is the single ingress (ports 80/443) in front of
the frontend and the backend, and the services are split across segmented
Compose networks: `edge` (nginx), `app` (backend, frontend, MeiliSearch,
optional RustFS),
`data` (PostgreSQL and Redis, internal only) and `observability` (Prometheus,
Grafana, metrics proxy). See [Docker Compose Reference](#docker-compose-reference)
and [`infra/README.md`](infra/README.md).

## Technologies

### Frontend

| Technology | Version | Description |
|------------|---------|-------------|
| [Nuxt.js](https://nuxt.com) | 4.7 | Vue.js full-stack framework |
| [Vue.js](https://vuejs.org) | 3.5 | Progressive JavaScript framework |
| [TypeScript](https://www.typescriptlang.org) | 5.9 | Typed superset of JavaScript |
| [Tailwind CSS](https://tailwindcss.com) | 4.3 | Utility-first CSS framework |
| [FlyonUI](https://flyonui.com) | 2.4 | Component library |
| [Pinia](https://pinia.vuejs.org) | 4.1 | State management with persisted state |
| [@nuxtjs/i18n](https://i18n.nuxtjs.org) | 10.8 | Internationalization (split locale files) |
| [Tabler Icons](https://tabler-icons.io) | via Iconify | Modern icons |
| [nuxt-security](https://nuxt-security.vercel.app) | 2.5 | CSP and security headers |
| [PWA](https://vite-pwa-org.netlify.app) | `@vite-pwa/nuxt` 1.1 | Progressive web app support |
| valibot + vee-validate | 1.5 / 4.15 | Schema and form validation |
| Vitest / Playwright | 1.6 / 1.65 | Unit and end-to-end tests |

### Backend

| Technology | Version | Description |
|------------|---------|-------------|
| [Rust](https://www.rust-lang.org) | 1.85+ (edition 2024) | Systems programming language |
| [Actix Web](https://actix.rs) | 4.22 | Async web framework |
| [Diesel](https://diesel.rs) | 2.3 + diesel-async 0.9 | ORM and query builder over PostgreSQL |
| [PostgreSQL](https://www.postgresql.org) | 16+ | Relational database |
| [Redis](https://redis.io) | 7.x | Rate limiting, cache and WebSocket pub/sub |
| [jsonwebtoken](https://jwt.io) | 11.x (HS256) | Token-based authentication |
| [totp-rs](https://crates.io/crates/totp-rs) | 5.x | 2FA/TOTP authentication |
| Argon2id / AES-GCM | 0.5 / 0.10 | Password hashing and field encryption |
| [utoipa](https://github.com/j grounding/utoipa) | 6.x | OpenAPI document with Scalar and Swagger UI |
| [lettre](https://docs.rs/lettre) | 0.11 | Email via Resend API or generic SMTP |
| [rust-i18n](https://github.com/rust-i18n/rust-i18n) | 4.x | Backend messages per server locale |
| [tera](https://keats.github.io/tera) | 2.x | Email templates |

## Prerequisites

For local (non-Docker) development:

- **Rust** 1.85+ and `cargo` ([install](https://www.rust-lang.org/tools/install))
- **Node.js** 20+ ([install](https://nodejs.org)) with **pnpm** 9+
  (`corepack enable`, or `npm install -g pnpm`); the Docker images use Node 22
- **PostgreSQL** 16+ ([install](https://www.postgresql.org/download)) and
  **Redis** 7+ ([install](https://redis.io/docs/getting-started)), or Docker Compose
- Diesel CLI (`cargo install diesel_cli --no-default-features --features postgres`)
- `cargo-watch` (`cargo install cargo-watch`), used by the Procfile backend entry
- OpenSSL (used by `scripts/generate-secrets.sh`)
- Proctor 0.10+ for the one-command local runner (see
  [Option A](#option-a-recommended-proctor--procfile)), or Foreman/Overmind.
  Note: `cargo install proctor` installs an unrelated crate with the same
  name; use the upstream Proctor release binary instead

For Docker development, only Docker with the Compose v2 plugin is required;
everything else runs in containers.

## Environment Configuration

Configuration is split into two files, both gitignored:

| File | Consumed by | Purpose |
|------|-------------|---------|
| `.env` (repository root) | Backend and Docker Compose | Application config and every secret. This is the canonical file: the backend resolves it relative to the project root, so `cargo run` works from `backend/` without copying anything. |
| `frontend/.env` | Nuxt dev server / Nitro | Server-only proxy settings (`NUXT_BACKEND_API_BASE`, `NUXT_BACKEND_API_KEY`). Never expose `NUXT_PUBLIC_*` secrets. |

### Generate secrets (recommended)

```bash
./scripts/generate-secrets.sh
```

The script copies the root [`.env.example`](.env.example) template, fills every
placeholder with a freshly generated secret, backs up any existing `.env` to
`.env.bak.<timestamp>`, and writes `frontend/.env` with the matching
service-to-service API key (`NUXT_BACKEND_API_KEY` / `BACKEND_API_KEYS`).
Review both files before running the stack.

### Manual configuration

```bash
cp .env.example .env
# fill every REPLACE_WITH_* / changeme_* placeholder, for example with:
openssl rand -base64 48   # JWT_SECRET
openssl rand -base64 32   # MASTER_KEY, BLIND_INDEX_KEY, TOTP_ENCRYPTION_KEY, CSRF_SECRET_KEY, REFRESH_TOKEN_HASH_SALT
openssl rand -hex 32      # BACKEND_API_KEYS, METRICS_SCRAPE_KEY
```

The root [`.env.example`](.env.example) is the source of truth: every variable
is documented there with a `[REQUIRED]`, `[OPTIONAL]` or `[SECRET]` legend.
The variables you must replace before anything runs are `JWT_SECRET`,
`MASTER_KEY`, `BLIND_INDEX_KEY`, `TOTP_ENCRYPTION_KEY`, `CSRF_SECRET_KEY`,
`REFRESH_TOKEN_HASH_SALT`, `BACKEND_API_KEYS`, `POSTGRES_PASSWORD`,
`REDIS_PASSWORD`, `MEILI_MASTER_KEY`, `METRICS_SCRAPE_KEY` and
`GRAFANA_PASSWORD`. In staging and production the backend refuses to boot
while any placeholder value is present. `RUSTFS_ACCESS_KEY` and
`RUSTFS_SECRET_KEY` belong to the optional RustFS service
(`docker compose --profile storage up rustfs`): development falls back to
well-known defaults, production requires real values.

Illustrative minimum for a local backend `.env` (host-run, services on
localhost; the full annotated list lives in `.env.example`):

```env
DATABASE_URL=postgres://app_auctions:changeme@127.0.0.1:5432/app_auctions_dev
REDIS_URL=redis://:changeme@127.0.0.1:6379
JWT_SECRET=<openssl rand -base64 48>
FRONTEND_URL=http://localhost:4000
RUST_LOG=info
```

Two settings deserve attention locally:

- `FRONTEND_URL` must match the real frontend origin, because the backend
  uses it for CORS and for the absolute URLs in emails (magic link, password
  reset, confirmation). It is `http://localhost:4000` with the Procfile and
  `http://localhost:3000` with the default Docker/manual ports.
- `DATABASE_URL` and `REDIS_URL` in `.env.example` use the Compose service
  hostnames (`postgres`, `redis`). When the backend runs on the host, change
  the hosts to `localhost` (the development override maps both services to
  loopback ports 5432 and 6379); keep the passwords in sync.

For production, prefer Docker secrets over env vars: see
[`infra/secrets/README.md`](infra/secrets/README.md) and
[`infra/README.md`](infra/README.md).

## Running Locally

Clone the repository and enter it:

```bash
git clone https://github.com/gilcierweb/app-auctions.git
cd app-auctions
```

Three ways to run the stack, from most to least automated. All of them need
the environment files from [Environment Configuration](#environment-configuration)
first.

### Option A (recommended): Proctor + Procfile

The repository-root [`Procfile`](Procfile) is the primary local development
entry point. Proctor runs the backend under `cargo watch` and the Nuxt dev
server on port 4000, starting the frontend after the backend process
(`after=backend`). PostgreSQL and Redis are expected to be running already
(the commented Procfile lines show the matching `docker compose up <service>`
commands).

Setup:

```bash
# 0. Environment (once): generate the root .env and frontend/.env
./scripts/generate-secrets.sh

# 1. Tools (once, if not already installed)
cargo install cargo-watch
cargo install diesel_cli --no-default-features --features postgres
# Proctor 0.10+: install the upstream release binary.
# Do NOT use `cargo install proctor`: that crate is an unrelated project.

# 2. Infrastructure only (PostgreSQL + Redis) in the background
docker compose up -d postgres redis

# 3. Install frontend dependencies (once)
cd frontend && pnpm install && cd ..

# 4. Validate the Procfile syntax without running anything (optional)
proctor --check

# 5. Run everything
proctor                       # reads ./Procfile
# useful flags: -d (debug: print the commands being executed),
#               -t (timestamp every log line)
# alternatives:
# foreman start -f Procfile
# overmind start -f Procfile
```

This starts:

| Process | Command | Port |
|---------|---------|------|
| `backend` | `cargo watch -x "run --bin backend"` (rebuilds and restarts on every save) | 8080 |
| `frontend` | `pnpm dev -p 4000` (starts after the backend process, via Proctor `after=backend`) | 4000 |

Notes:

- Proctor options live on the process line, before the colon
  (`frontend after=backend: ...`); `# proctor:` comment lines are ignored.
- Foreman/Overmind users can drop `after=backend`; the frontend then starts
  immediately and the Nitro proxy waits for the API to come up.
- The first backend start compiles and runs the migrations itself only when
  you invoke Diesel first: run `diesel migration run` in `backend/` once
  (see [Database migrations and seed](#database-migrations-and-seed-development)),
  or use Docker (Option C), where the `migrate` service handles it.
- Stop everything with `Ctrl-C`. The commented lines at the bottom of the
  Procfile are optional helpers kept for reference: MeiliSearch, RustFS
  (`docker compose --profile storage up rustfs`), the monitoring services
  and the full stack, all via `docker compose`.

### Option B: Manual setup

Two terminals, one per application. This is the classic setup and the easiest
way to debug a single process.

#### 1. Backend

```bash
cd backend
diesel migration run     # boilerplate + auction-domain schema (reads the root ../.env)
cargo run
```

PostgreSQL and Redis must be reachable at the URLs configured in the root
`.env` (see the `localhost` note in
[Environment Configuration](#environment-configuration)).

#### 2. Frontend

```bash
cd frontend
pnpm install
pnpm dev
```

The Nitro server proxies `/api/v1/**` to `NUXT_BACKEND_API_BASE` from
`frontend/.env`, so the browser only talks to the frontend origin. Access
`http://localhost:3000` (or `http://localhost:4000` under the Procfile) to
view the application.

### Option C: Full stack with Docker Compose

Everything (database, cache, migrations, backend, frontend, nginx, search and
monitoring) runs in containers with hot reload for the source code:

```bash
docker compose up
# or detached:
docker compose up -d
```

On the first run, Compose builds the backend and frontend images, applies the
Diesel migrations through the one-shot `migrate` service, and only then
starts the backend. The development override
([`docker-compose.override.yml`](docker-compose.override.yml)) is loaded
automatically and publishes the backend, frontend, PostgreSQL and Redis on
loopback host ports for local tooling. See
[Docker Compose Reference](#docker-compose-reference) for the full picture.

## Docker Compose Reference

Three Compose files live at the repository root:

| File | Role | When it is used |
|------|------|-----------------|
| [`docker-compose.yml`](docker-compose.yml) | Base stack: PostgreSQL, Redis, one-shot `migrate`, backend, frontend, nginx, MeiliSearch, Prometheus, metrics proxy and Grafana, on segmented networks (`edge`, `app`, `internal data`, `observability`). | Always; it is the base every other file extends. Images are pinned by digest so an upstream re-push cannot land silently: bump digests deliberately. |
| [`docker-compose.override.yml`](docker-compose.override.yml) | Development override (the "alternative compose"): maps PostgreSQL (5432), Redis (6379), backend (8080) and frontend (3000) to loopback host ports for `psql`, `redis-cli` and GUI tools. | Auto-loaded by a bare `docker compose up`. **Never load it in production**: it bypasses the nginx TLS ingress. To run the base file alone, pass it explicitly: `docker compose -f docker-compose.yml up`. |
| [`docker-compose.prod.yml`](docker-compose.prod.yml) | Production overlay: production build targets, no `env_file` (secrets come from `/run/secrets` with `DOCKER_SECRETS_ENABLED=1`), only nginx publishes ports (80/443), plus a `maintenance`-profile cleanup job. | `docker compose -f docker-compose.yml -f docker-compose.prod.yml --env-file .env.production up -d` |

Included services:

| Service | Image | Host port (dev) | Description |
|---------|-------|-----------------|-------------|
| PostgreSQL | `postgres:16-alpine` | 5432 (loopback, via override) | Relational database |
| Redis | `redis:7-alpine` | 6379 (loopback, via override) | Cache, sessions, rate limiting |
| Migrate | backend image (one-shot) | none | Applies Diesel migrations, then exits |
| Backend | Rust build (`backend/Dockerfile`) | 8080 (loopback, via override) | REST API |
| Frontend | Nuxt build (`frontend/Dockerfile`) | 3000 (loopback, via override) | Web application |
| Nginx | `nginx:alpine` | 80/443 | Reverse proxy and TLS terminator |
| MeiliSearch | `getmeili/meilisearch:v1.7` | 7700 (loopback) | Full-text search |
| RustFS (optional, `storage` profile) | `rustfs/rustfs` | 9000 API / 9001 Console (loopback) | S3-compatible object storage |
| Prometheus | `prom/prometheus` | 9090 (loopback) | Metrics |
| Grafana | `grafana/grafana` | 3001 (loopback) | Dashboards |
| MailCatcher (`dev-tools` profile) | `sj26/mailcatcher` | 1080 UI / 1025 SMTP (loopback) | Email testing in development |
| Portainer (`dev-tools` profile) | `portainer/portainer-ce` | 9000 (loopback) | Container management (dev only) |

Common commands:

```bash
docker compose up -d                                   # full dev stack (override auto-loaded)
docker compose up -d --build                           # rebuild images after Dockerfile changes
docker compose up -d postgres redis                    # infrastructure only (for Option A/B above)
docker compose up -d meilisearch                       # + search service
docker compose --profile dev-tools up -d               # + MailCatcher and Portainer (dev only)
docker compose --profile storage up -d rustfs          # + RustFS object storage (optional)
docker compose ps                                      # service status and health
docker compose logs -f backend frontend                # follow logs
docker compose exec postgres psql -U app_auctions -d app_auctions_dev
docker compose down                                    # stop (named volumes are kept)
docker compose down -v                                 # stop and DELETE all data volumes
```

Profile-gated services never start by default: `mailcatcher` and `portainer`
under `--profile dev-tools` (Portainer mounts the Docker socket and must stay
dev-only), `rustfs` under `--profile storage` (optional S3-compatible
storage; the backend does not depend on it),
and the one-shot `cleanup` job under `--profile maintenance` in
production (`docker compose -f docker-compose.yml -f docker-compose.prod.yml --profile maintenance run --rm cleanup`).

Images are built from multi-stage Dockerfiles: `backend/Dockerfile`
(`builder`, `development` with `cargo watch`, `production` running as a
non-root user) and `frontend/Dockerfile` (`development`, `builder`,
`production`). You can build a single target directly, for example
`docker build --target production ./backend`.

Production secrets are mounted from `infra/secrets/*.txt` into
`/run/secrets/` and preferred over env vars when `DOCKER_SECRETS_ENABLED=1`;
rotation is a file replace plus `docker compose ... restart backend`, with no
rebuild. TLS certificates, DH parameters, placeholder validation and the
monitoring stack are documented in [`infra/README.md`](infra/README.md).

## Usage

### Default access

- **Frontend**: `http://localhost:4000` (Procfile) or `http://localhost:3000` (Docker/manual)
- **Backend API**: `http://localhost:8080/api/v1`
- **Swagger UI**: `http://localhost:8080/swagger-ui/`
- **Scalar UI**: `http://localhost:8080/scalar`
- **Health check**: `http://localhost:8080/health`

### Backend commands

```bash
cargo run                              # start the API on :8080 (development)
cargo build --release                  # build for production
cargo test                             # unit + integration suites
cargo test --lib                       # unit tests only
cargo clippy                           # lint checks
diesel migration run                   # apply migrations
diesel migration redo                  # roll one migration back and forth
diesel migration revert                # revert the last migration
diesel database reset                  # drop, recreate and migrate (destructive)
cargo run --features seed --bin seed   # dev seeder (development tool; requires SEED_ADMIN_PASSWORD)
cargo run --bin cleanup_refresh_tokens # one-shot refresh-token cleanup job
```

### Frontend commands

```bash
pnpm dev                               # Nuxt dev server
pnpm build                             # production build
pnpm preview                           # production build + wrangler dev
pnpm generate                          # generate static site
pnpm test                              # Vitest
pnpm test:e2e                          # Playwright end-to-end tests
pnpm typecheck                         # tsc --noEmit
pnpm lint                              # ESLint
pnpm format                            # Prettier
pnpm deploy                            # build + wrangler deploy
```

### API documentation

With the backend running:

- Scalar UI: `http://localhost:8080/scalar`
- Swagger UI: `http://localhost:8080/swagger-ui/`
- OpenAPI JSON: `http://localhost:8080/api-docs/openapi.json`
- Health check: `http://localhost:8080/health` (also under `/api/v1/health`)

The metrics endpoint (`/api/v1/metrics`) requires an API key
(`X-API-Key` header or `Authorization: ApiKey <key>` from `BACKEND_API_KEYS`);
in the Docker stack Prometheus scrapes it through the `metrics-proxy`
sidecar. See [`infra/README.md`](infra/README.md).

### Database migrations and seed (development)

Schema setup for a fresh local database, in order:

```bash
cd backend

# 1. Apply all migrations (boilerplate + auction domain). Reads DATABASE_URL
#    from the root ../.env; for host-run commands the host must be localhost
#    (see Environment Configuration) with PostgreSQL already running.
diesel migration run

# 2. Seed development data (optional). The seeder refuses to run outside
#    ENVIRONMENT=development|test and requires a strong admin password:
SEED_ADMIN_PASSWORD='Str0ng-P@ssw0rd!' cargo run --features seed --bin seed

# 3. Day-to-day migration work:
diesel migration generate <name>   # create up.sql/down.sql (never by hand)
diesel migration redo              # roll the last migration back and forth
diesel migration revert            # roll back the last migration only
diesel migration run               # re-apply
```

Resetting a development database (destructive, local only):

```bash
# Option 1: Diesel (drops and recreates the database in DATABASE_URL)
cd backend && diesel database reset

# Option 2: Docker volume wipe (the migrate service rebuilds the schema)
docker compose down -v && docker compose up -d
```

To verify every migration rolls back cleanly:
`./scripts/test_migration_rollback.sh` (optionally takes a `DATABASE_URL`).

In Docker, migrations are handled by the one-shot `migrate` service on
`docker compose up`; re-run it manually with
`docker compose run --rm migrate` (idempotent: already-applied migrations are
no-ops). The schema is generated into `backend/src/db/schema.rs` from
`backend/diesel.toml`.

### Load testing

k6 scripts for auth flow, WebSocket stress and combined scenarios live in
[`load-test/`](load-test/README.md).

## Ports and URLs

| Service | URL / port | Notes |
|---------|------------|-------|
| Frontend (Procfile) | `http://localhost:4000` | `pnpm dev -p 4000`; set `FRONTEND_URL` accordingly |
| Frontend (Docker dev) | `http://localhost:3000` | Loopback host port from the development override |
| Backend API | `http://localhost:8080` | Actix Web; docs under `/scalar` and `/swagger-ui/` |
| PostgreSQL | `127.0.0.1:5432` | Internal in Compose; loopback only with the dev override |
| Redis | `127.0.0.1:6379` | Internal in Compose; loopback only with the dev override |
| MeiliSearch | `http://127.0.0.1:7700` | Master key required (`MEILI_MASTER_KEY`) |
| RustFS (`storage` profile) | `http://127.0.0.1:9000` (S3 API), `http://127.0.0.1:9001` (Console) | Optional; keys from `RUSTFS_ACCESS_KEY` / `RUSTFS_SECRET_KEY` |
| Nginx (Docker) | `http://localhost:80`, `https://localhost:443` | Only ingress in production |
| Prometheus | `http://127.0.0.1:9090` | Loopback only |
| Grafana | `http://127.0.0.1:3001` | Loopback only; admin password from `GRAFANA_PASSWORD` |
| MailCatcher (`dev-tools`) | `http://127.0.0.1:1080`, SMTP `127.0.0.1:1025` | Local mail inspection |
| Portainer (`dev-tools`) | `http://127.0.0.1:9000` | Dev only; mounts the Docker socket |

## Deployment

- **Docker Compose (production)**: populate `infra/secrets/*.txt`, place TLS
  certificates in `infra/ssl/` (and generate `dhparam.pem`), then run
  `docker compose -f docker-compose.yml -f docker-compose.prod.yml --env-file .env.production up -d`.
  Full procedure in [`infra/README.md`](infra/README.md). The same backend
  image also works as a Kubernetes init container (`migrate`) plus a regular
  deployment (`backend`).

  Production with SSL (Let's Encrypt):

  ```bash
  certbot certonly --standalone -d app-auctions.com -d www.app-auctions.com
  cp /etc/letsencrypt/live/app-auctions.com/fullchain.pem infra/ssl/cert.pem
  cp /etc/letsencrypt/live/app-auctions.com/privkey.pem infra/ssl/key.pem
  openssl dhparam -out infra/ssl/dhparam.pem 2048
  docker compose -f docker-compose.yml -f docker-compose.prod.yml up -d
  ```

- **Cloudflare Workers (frontend)**: `pnpm deploy` builds the Nuxt app and
  runs `wrangler deploy` ([`frontend/wrangler.jsonc`](frontend/wrangler.jsonc),
  name `app-auctions`, custom-domain route only). Set
  `NUXT_BACKEND_API_BASE` in the dashboard variables and
  `NUXT_BACKEND_API_KEY` with `npx wrangler secret put NUXT_BACKEND_API_KEY`;
  never put secrets in `NUXT_PUBLIC_*` variables.
- **Render (backend)**: [`render.yaml`](render.yaml) is a Render Blueprint
  (`rootDir: backend`, build with `cargo build --release`, start with
  `./target/release/backend`, health check on `/health`). Never use
  `cargo run` as a start command: it recompiles on every boot. Secrets are
  declared with `sync: false` and must be set in the Render dashboard.

## Project Structure

```
app-auctions/
├── backend/                         # Rust API (Actix Web)
│   ├── migrations/                  # boilerplate + auction-domain migrations (diesel CLI generated)
│   ├── locales/                     # backend translation files (i18n)
│   ├── templates/                   # email templates (tera)
│   ├── src/
│   │   ├── main.rs                  # entry point
│   │   ├── app.rs                   # application bootstrap
│   │   ├── api_docs.rs              # OpenAPI/Swagger documentation
│   │   ├── bin/                     # auxiliary binaries (seed, cleanup_refresh_tokens, ...)
│   │   ├── config/                  # application settings
│   │   ├── controllers/             # HTTP handlers, one file per domain
│   │   │   ├── auctions_controller.rs      # auctions CRUD, bids, buy-now
│   │   │   ├── auth_controller.rs          # login/register/2FA, magic link
│   │   │   ├── conversations_controller.rs # encrypted chat
│   │   │   ├── messages_controller.rs
│   │   │   ├── finance_controller.rs       # payments, wallets, withdrawals
│   │   │   ├── health_controller.rs        # health check
│   │   │   ├── notifications_controller.rs
│   │   │   ├── profile_controller.rs       # user profile
│   │   │   ├── reports_controller.rs       # reports and moderation
│   │   │   ├── users_controller.rs         # user management
│   │   │   └── ws_controller.rs            # WebSocket
│   │   ├── db/                      # database connection and pools
│   │   ├── errors/                  # custom error handlers
│   │   ├── middleware/              # JWT auth, RBAC, CSRF, rate limit, locale, security headers
│   │   ├── models/                  # Diesel models of the auction domain
│   │   │   ├── auction.rs, auction_bid.rs, auction_category.rs
│   │   │   ├── user.rs, profile.rs, role.rs
│   │   │   ├── wallet.rs, payment.rs, invoice.rs
│   │   │   ├── message.rs, conversation.rs, notification.rs
│   │   │   └── ...
│   │   ├── repositories/            # async Diesel repositories behind I*Repository traits
│   │   ├── routes/router.rs         # the whole route table
│   │   ├── services/                # domain services (keys, scheduler) + boilerplate services
│   │   ├── utils/                   # helpers and utilities
│   │   └── ws/                      # WebSocket handlers backed by Redis pub/sub
│   ├── Cargo.toml
│   └── diesel.toml
│
├── frontend/                        # Nuxt 4 application
│   ├── app/
│   │   ├── pages/                   # file-based routing
│   │   │   ├── index.vue            # landing page
│   │   │   ├── auctions/            # index, [id], new
│   │   │   ├── auth/                # login, register, confirm, forgot/reset password, magic link
│   │   │   ├── admin/               # dashboard, auctions, users, roles, permissions, reports, wallet, ...
│   │   │   ├── orders/
│   │   │   ├── notifications/
│   │   │   └── portal/
│   │   ├── components/              # UI, admin and form components
│   │   │   ├── admin/
│   │   │   ├── ui/
│   │   │   ├── AppFooter.vue
│   │   │   └── AppHeader.vue
│   │   ├── composables/             # API client, toast, pagination, RBAC helpers
│   │   ├── layouts/                 # admin, auth, default, landing, marketplace, portal
│   │   ├── middleware/              # navigation middleware
│   │   ├── stores/                  # Pinia stores
│   │   ├── types/
│   │   ├── utils/
│   │   ├── app.vue
│   │   └── assets/css/main.css      # Tailwind + FlyonUI
│   ├── server/                      # Nitro reverse proxy and security plugins
│   ├── shared/                      # code shared by app and server (CSP, auth paths, CSRF)
│   ├── i18n/locales/                # split locale files (en, es, pt-BR)
│   ├── tests/unit/                  # Vitest suite
│   ├── nuxt.config.ts
│   └── package.json
│
├── infra/                           # nginx, Prometheus, Grafana, OpenTelemetry, SSL and secret mounts
├── scripts/                         # secret generation and security/migration audit scripts
├── load-test/                       # k6 load-test scenarios
├── docs/                            # product and technical documentation (PRD, SPECS, DB_TABLES, ...)
├── Procfile                         # Proctor/Foreman/Overmind process definitions (local dev)
├── docker-compose.yml               # base Docker stack
├── docker-compose.override.yml      # dev override (auto-loaded; never in production)
├── docker-compose.prod.yml          # production overlay
├── render.yaml                      # Render Blueprint for the backend
└── README.md
```

## API Documentation

API documentation is available via Swagger UI and Scalar after starting the
backend (see [Usage](#api-documentation)). Main endpoints:

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/v1/auth/register` | Registration |
| POST | `/api/v1/auth/login` | Authentication |
| POST | `/api/v1/auth/refresh` | Refresh token |
| POST | `/api/v1/auth/logout` | Logout |
| GET | `/api/v1/auth/me` | Current user profile |
| GET | `/api/v1/auction-categories` | List auction categories |
| GET | `/api/v1/auctions` | List auctions |
| GET | `/api/v1/auctions/search` | Search auctions |
| GET | `/api/v1/auctions/nearby` | Nearby auctions |
| GET | `/api/v1/auctions/{id}` | Auction details |
| POST | `/api/v1/auctions` | Create auction |
| POST | `/api/v1/auctions/{id}/bids` | Place bid |
| POST | `/api/v1/auctions/{id}/buy-now` | Buy now (opens the order) |
| POST | `/api/v1/auctions/{id}/favorite` | Favorite an auction |
| GET | `/api/v1/health` | Health check |
| GET | `/api/v1/metrics` | Metrics (API key required) |
| GET | `/api/v1/ws` | WebSocket (real-time bids and notifications) |

## Troubleshooting

| Symptom | Likely cause and fix |
|---------|----------------------|
| Backend refuses to boot in staging/production | A placeholder secret (`REPLACE_WITH_*`, `changeme_*`) is still in `.env`. Regenerate with `./scripts/generate-secrets.sh` or populate `infra/secrets/*.txt`. |
| Frontend returns 500 from the API proxy | `NUXT_BACKEND_API_BASE` is missing in `frontend/.env`. Run `./scripts/generate-secrets.sh`, or set it manually to `http://localhost:8080/api/v1`. |
| Proxied requests return 401 | `NUXT_BACKEND_API_KEY` (frontend) does not match any key in `BACKEND_API_KEYS` (backend). Regenerate both with `./scripts/generate-secrets.sh`. |
| Login, cookies or CORS break locally | `FRONTEND_URL` does not match the frontend origin. Use `http://localhost:4000` with the Procfile, `http://localhost:3000` with Docker/manual defaults. |
| Host-run backend cannot reach PostgreSQL/Redis | `DATABASE_URL` / `REDIS_URL` still point at the Compose hostnames (`postgres`, `redis`), which only resolve inside the Docker network. Use `localhost` and bring the services up with `docker compose up -d postgres redis`. |
| Port already in use (8080, 4000, 5432, 6379) | Another process or a previous stack owns the port. Stop it, or run `docker compose down` and retry. |
| Frontend never starts under Proctor | The backend process exited immediately (migrations pending, `.env` missing, or compile error), so the `after=backend` gate never opens. Check the backend log output first, run `proctor --check`, then `diesel migration run` in `backend/`. |
| Seed refuses to run | `ENVIRONMENT` is not `development`/`test` (empty counts as production-like) or `SEED_ADMIN_PASSWORD` is missing/weak. Set `ENVIRONMENT=development` in the root `.env` and pass a strong password. |
| `diesel migration run` cannot connect from the host | `DATABASE_URL` still uses the Compose hostname `postgres`. Use `127.0.0.1:5432` on the host (dev override) and bring PostgreSQL up with `docker compose up -d postgres`. |
| Nginx fails to start in Docker | Missing TLS material in `infra/ssl/` (certificate or `dhparam.pem`). See the SSL and DH parameters sections in [`infra/README.md`](infra/README.md). |
| Database/Redis reachable from the LAN in production | The development override was auto-loaded. Deploy with the explicit production files (`-f docker-compose.yml -f docker-compose.prod.yml`) and no override. |

## Contributing

Contributions are welcome:

1. Fork the project
2. Create your feature branch (`git checkout -b feature/new-feature`)
3. Commit your changes (`git commit -m 'feat: add new feature'`)
4. Push to the branch (`git push origin feature/new-feature`)
5. Open a Pull Request

Code standards:

- Rust: follow `rustfmt` and `clippy` conventions; `cargo fmt`, `cargo clippy`
  and the whole test suite must be green.
- Frontend: follow the [Vue Style Guide](https://vuejs.org/style-guide);
  `pnpm lint`, `pnpm typecheck` and `pnpm test` must be green.
- Commits following [Conventional Commits](https://conventionalcommits.org)
  in English.
- Every migration is generated with `diesel migration generate <name>` and
  carries a symmetric `up.sql`/`down.sql`.
- Install the pre-commit hooks (`pip install pre-commit && pre-commit install`):
  rustfmt, clippy with `-D warnings`, cargo audit, TruffleHog and Gitleaks
  secret scanning, Prettier, ESLint, TypeScript typecheck and SQLFluff are
  enforced on commit ([`.pre-commit-config.yaml`](.pre-commit-config.yaml)).
- Audit helpers: `scripts/security-audit.sh`, `scripts/security-headers-audit.sh`
  and `scripts/test_migration_rollback.sh`.
- Follow the conventions in [`AGENTS.md`](AGENTS.md): English code, comments
  and commits, i18n keys for user-facing text, no `unwrap()` outside tests.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Authors

- **GilcierWeb** - Initial development - [GitHub](https://github.com/gilcierweb)

## Acknowledgments

- [FlyonUI](https://flyonui.com) for the UI components
- [Tabler Icons](https://tabler-icons.io) for the icons
- [Rust](https://rust-lang.org) and [Vue.js](https://vuejs.org) communities for the amazing tools
- [Actix Web](https://actix.rs), [Nuxt](https://nuxt.com) and [Diesel](https://diesel.rs) communities for the amazing tools

<p align="center">
  Made by <a href="https://github.com/gilcierweb">GilcierWeb</a>
  <a href="https://gilcierweb.com.br">https://gilcierweb.com.br</a>
</p>
