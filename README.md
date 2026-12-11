# App Auctions - Auction Platform

[![Nuxt.js](https://img.shields.io/badge/Nuxt.js-4.7-00DC82?logo=nuxt.js)](https://nuxt.com)
[![Vue.js](https://img.shields.io/badge/Vue.js-3.5-4FC08D?logo=vue.js)](https://vuejs.org)
[![Rust](https://img.shields.io/badge/Rust-1.85+-000000?logo=rust)](https://www.rust-lang.org)
[![Actix Web](https://img.shields.io/badge/Actix_Web-4.22-2E073B)](https://actix.rs)
[![Diesel](https://img.shields.io/badge/Diesel-2.3_+_diesel--async-FFC145)](https://diesel.rs)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-4.3-06B6D4?logo=tailwind-css)](https://tailwindcss.com)
[![FlyonUI](https://img.shields.io/badge/FlyonUI-2.4-7C3AED)](https://flyonui.com)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

> Modern and scalable online auction platform, connecting sellers and buyers in real time.

## 🎯 Overview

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

## 🏗️ Architecture

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│   Frontend      │────▶│    Backend      │────▶│   PostgreSQL    │
│   (Nuxt 4)      │◄────│ (Rust/Actix Web)│◄────│     + Redis     │
└─────────────────┘     └─────────────────┘     └─────────────────┘
        │                        │
        ▼                        ▼
  Cloudflare Workers      WebSocket pub/sub (Redis)
```

The frontend proxies `/api/v1/**` through Nitro (the backend URL stays
server-side) and ships as a Cloudflare Worker through `wrangler`.

## 🛠️ Technologies

### Frontend
- Nuxt 4.7, Vue 3.5 and TypeScript
- Pinia with persisted state, `@nuxtjs/i18n` (split locale files)
- Tailwind CSS 4.3 with FlyonUI components
- `nuxt-security` (CSP), `@vite-pwa/nuxt`, valibot + vee-validate
- Vitest for unit tests, Playwright for end-to-end tests

### Backend
- Rust 1.85+ with Actix Web 4.22 (async everywhere)
- Diesel 2.3 + diesel-async 0.9 over PostgreSQL, deadpool pools
- Redis for rate limiting, cache and WebSocket pub/sub
- `jsonwebtoken`, Argon2id password hashing, AES-GCM field encryption
- `utoipa` with Scalar and Swagger UI for the OpenAPI document
- `rust-i18n` messages, `lettre` email, `tera` templates

## 📦 Prerequisites

- Rust 1.85+ and `cargo`
- PostgreSQL 16+ and Redis
- Node.js 20+ with `pnpm`
- Diesel CLI (`cargo install diesel_cli --no-default-features --features postgres`)

## 🚀 Installation

### 1. Backend

```bash
cd backend
cp .env.example .env     # fill the secrets (scripts/generate-secrets.sh helps)
diesel migration run     # boilerplate + auction-domain schema
cargo run
```

### 2. Frontend

```bash
cd frontend
pnpm install
pnpm dev
```

## 🖥️ Usage

### Backend commands

```bash
cargo run                              # the API on :8080
cargo test                             # unit + integration suites
cargo test --lib                       # unit tests only
diesel migration run                   # apply migrations
diesel migration redo                  # roll one migration back and forth
```

### Frontend commands

```bash
pnpm dev                               # Nuxt dev server
pnpm build                             # production build
pnpm test                              # Vitest
pnpm typecheck                         # tsc --noEmit
pnpm lint                              # ESLint
pnpm deploy                            # build + wrangler deploy
```

### API documentation

With the backend running:

- Scalar UI: `http://localhost:8080/scalar`
- Swagger UI: `http://localhost:8080/swagger-ui/`
- OpenAPI JSON: `http://localhost:8080/api-docs/openapi.json`

## 📁 Project Structure

```
backend/
  migrations/            # boilerplate + auction-domain migrations (diesel CLI generated)
  src/controllers/       # HTTP handlers, one file per domain
  src/repositories/      # async Diesel repositories behind I*Repository traits
  src/services/          # domain services (keys, scheduler) + boilerplate services
  src/models/            # Diesel models of the auction domain
  src/middleware/        # JWT auth, RBAC, CSRF, rate limit, locale, security headers
  src/ws/                # WebSocket handlers backed by Redis pub/sub
  src/routes/router.rs   # the whole route table
frontend/
  app/pages/             # auction, order, notification and admin screens
  app/components/        # UI, admin and form components
  app/composables/       # API client, toast, pagination, RBAC helpers
  server/                # Nitro reverse proxy and security plugins
  shared/                # code shared by app and server (CSP, auth paths, CSRF)
  i18n/locales/          # split locale files (en, es, pt-BR)
  tests/unit/            # Vitest suite
```

## 🤝 Contributing

- Rust: `cargo fmt`, `cargo clippy` and the whole test suite must be green.
- Frontend: `pnpm lint`, `pnpm typecheck` and `pnpm test` must be green.
- Every migration is generated with `diesel migration generate <name>` and
  carries a symmetric `up.sql`/`down.sql`.

## 📄 License

MIT.

## 👥 Authors

- gilcierweb
