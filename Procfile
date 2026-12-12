# Procfile - Process definitions for Foreman/Proctor/Overmind
# Usage: proctor
# Usage: proctor --check            # validate without running anything
# Usage: foreman start -f Procfile
# Usage: overmind start -f Procfile

backend: cd backend && cargo watch -x "run --bin backend"

# Proctor option: `after=backend` delays this process until the backend
# process has started. Foreman/Overmind users can drop the option; the
# frontend then starts immediately and the Nitro proxy waits for the API.
frontend after=backend: cd frontend && pnpm dev -p 4000

# Database (PostgreSQL) - run via docker compose
# postgres: docker compose up postgres

# Cache (Redis) - run via docker compose
# redis: docker compose up redis

# Search (MeiliSearch) - optional, run via docker compose
# meilisearch: docker compose up meilisearch

# Object storage (RustFS) - optional, run via docker compose
# rustfs: docker compose --profile storage up rustfs

# Monitoring (Prometheus + Grafana) - optional, run via docker compose
# monitoring: docker compose --profile monitoring up

# Full stack (all services via docker compose)
# docker: docker compose up
