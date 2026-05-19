# App Auctions - Auction Platform

[![Nuxt.js](https://img.shields.io/badge/Nuxt.js-4.4.2-00DC82?logo=nuxt.js)](https://nuxt.com)
[![Vue.js](https://img.shields.io/badge/Vue.js-3.5-4FC08D?logo=vue.js)](https://vuejs.org)
[![Rust](https://img.shields.io/badge/Rust-1.85+-000000?logo=rust)](https://www.rust-lang.org)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-4.2-06B6D4?logo=tailwind-css)](https://tailwindcss.com)
[![FlyonUI](https://img.shields.io/badge/FlyonUI-2.4.1-7C3AED)](https://flyonui.com)
[![Docker](https://img.shields.io/badge/Docker-Compose-2496ED?logo=docker)](https://docker.com)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

> Modern and scalable online auction platform, with an initial focus on vehicles, connecting sellers and buyers in real time.

![App Auctions Preview](./frontend/app/assets/images/screenshot.webp)

## 📋 Table of Contents

- [Overview](#-overview)
- [Features](#-features)
- [Architecture](#-architecture)
- [Technologies](#-technologies)
- [Prerequisites](#-prerequisites)
- [Installation](#-installation)
- [Configuration](#-configuration)
- [Usage](#-usage)
- [Project Structure](#-project-structure)
- [API Documentation](#-api-documentation)
- [Contributing](#-contributing)
- [License](#-license)

## 🎯 Overview

**App Auctions** is a complete auction platform developed with modern and high-performance technologies. The system allows:

- Item registration and management for auctions (initial focus on vehicles)
- Real-time bidding system
- Complete administrative panel
- Secure authentication with 2FA/TOTP
- Internationalization (PT-BR, EN, ES)
- Analytical dashboard

## ✨ Features

### 🚗 For Sellers
- Listing creation with photos and supporting documentation
- Setting initial price and bid increment
- Real-time bid tracking
- Integrated chat with buyers
- Digital inspection system

### 👤 For Buyers
- Advanced search by category, location, price, and keywords
- Favorite auctions
- Automatic bidding system
- Outbid notifications
- Bid and purchase history

### 🔧 Administrative
- Dashboard with real-time metrics
- User management (sellers/buyers)
- Auction moderation
- Financial reports
- KYC/identity verification system

### 🔐 Security
- JWT authentication with refresh tokens
- 2FA/TOTP for account protection
- Rate limiting per endpoint
- Configurable CORS
- Security headers (HSTS, CSP, etc.)

## 🏗️ Architecture

```
┌─────────────────┐     ┌─────────────────┐     ┌─────────────────┐
│   Frontend      │────▶│    Backend      │────▶│   PostgreSQL    │
│   (Nuxt.js)     │◄────│   (Rust/Actix)  │◄────│   + Redis       │
└─────────────────┘     └─────────────────┘     └─────────────────┘
       │                                               ▲
       │                                               │
       ▼                                               │
┌─────────────────┐                                   │
│   FlyonUI       │                                   │
│   + Tailwind    │                                   │
└─────────────────┘                                   │
                                                      │
┌─────────────────┐     ┌─────────────────┐          │
│   WebSocket     │◄───▶│   Real-time     │──────────┘
│   (Lances)      │     │   Notifications │
└─────────────────┘     └─────────────────┘
```

## 🛠️ Technologies

### Frontend
| Technology | Version | Description |
|------------|---------|-------------|
| [Nuxt.js](https://nuxt.com) | 4.4.2 | Vue.js full-stack framework |
| [Vue.js](https://vuejs.org) | 3.5 | Progressive JavaScript framework |
| [Tailwind CSS](https://tailwindcss.com) | 4.2.2 | Utility CSS framework |
| [FlyonUI](https://flyonui.com) | 2.4.1 | Component library |
| [Pinia](https://pinia.vuejs.org) | 2.x | State management |
| [Vue I18n](https://vue-i18n.intlify.dev) | 10.2.4 | Internationalization |
| [Tabler Icons](https://tabler-icons.io) | 1.2.33 | Modern icons |

### Backend
| Technology | Version | Description |
|------------|---------|-------------|
| [Rust](https://www.rust-lang.org) | 1.85+ | Systems programming language |
| [Actix Web](https://actix.rs) | 4.13 | Async web framework |
| [Diesel](https://diesel.rs) | 2.3.7 | ORM and query builder |
| [PostgreSQL](https://www.postgresql.org) | 15+ | Relational database |
| [Redis](https://redis.io) | 7.x | Cache and sessions |
| [JWT](https://jwt.io) | 9.x | Token-based authentication |
| [TOTP](https://crates.io/crates/totp-rs) | 5.x | 2FA/Two-factor authentication |

## 📦 Prerequisites

- **Rust** 1.85+ ([install](https://www.rust-lang.org/tools/install))
- **Node.js** 20+ ([install](https://nodejs.org))
- **pnpm** 9+ (`npm install -g pnpm`)
- **PostgreSQL** 15+ ([install](https://www.postgresql.org/download))
- **Redis** 7+ ([install](https://redis.io/docs/getting-started))

## 🚀 Installation

### 1. Clone the repository

```bash
git clone https://github.com/gilcierweb/app-auctions.git
cd app-auctions
```

### 2. Configure Backend

```bash
# Enter backend folder
cd backend

# Copy example file
cp .env.example .env

# Edit .env with your settings
DATABASE_URL=postgres://user:password@localhost:5432/app_auctions
REDIS_URL=redis://localhost:6379
JWT_SECRET=your_jwt_secret_here

# Install dependencies and compile
cargo build --release

# Run migrations
diesel migration run

# Start server
cargo run
```

### 3. Configure Frontend

```bash
# Enter frontend folder
cd ../frontend

# Install dependencies
pnpm install

# Copy environment file
cp .env.example .env

# Start development server
pnpm dev
```

Access `http://localhost:3000` to view the application.

## ⚙️ Configuration

### Environment Variables - Backend (.env)

```env
# Database
DATABASE_URL=postgres://user:password@localhost:5432/app_auctions

# Redis
REDIS_URL=redis://localhost:6379

# JWT
JWT_SECRET=your-super-secret-jwt-key-min-32-chars
JWT_EXPIRATION=3600
JWT_REFRESH_EXPIRATION=604800

# Server
SERVER_HOST=0.0.0.0
SERVER_PORT=8080

# Rate Limiting
RATE_LIMIT_REQUESTS=100
RATE_LIMIT_DURATION=60

# API Key
API_KEY= "change-me"

# CORS
CORS_ALLOWED_ORIGINS=http://localhost:3000,https://app-auctions.com

# Logging
RUST_LOG=info
```

### Environment Variables - Frontend (.env)

```env
# API
NUXT_PUBLIC_API_URL=http://localhost:8080/api/v1

# App
NUXT_PUBLIC_APP_NAME=App Auctions
NUXT_PUBLIC_APP_URL=http://localhost:3000
# API Key same of API_KEY
NUXT_PUBLIC_API_KEY="change-me"
```

## 🖥️ Usage

### Available commands

```bash
# Backend
cd backend
cargo run              # Start development server
cargo build --release  # Build for production
cargo test             # Run tests
cargo clippy           # Check code
diesel migration run   # Apply migrations
diesel migration redo  # Revert last migration
diesel migration revert 
diesel database reset

cargo run --bin seed

# Frontend
cd frontend
pnpm dev               # Start development server
pnpm build             # Build for production
pnpm preview           # Preview production build
pnpm generate          # Generate static site
```

### Default access

- **Frontend**: http://localhost:3000
- **Backend API**: http://localhost:8080/api/v1
- **Swagger UI**: http://localhost:8080/swagger-ui/
- **Health Check**: http://localhost:8080/health

## 🐳 Docker / Infrastructure

The project includes complete Docker Compose configuration for production or development deployment.

### Included services

| Service | Image | Port | Description |
|---------|-------|------|-------------|
| **PostgreSQL** | postgres:16-alpine | 5432 | Relational database |
| **Redis** | redis:7-alpine | 6379 | Cache and sessions |
| **MinIO** | minio/minio | 9000/9001 | S3-compatible storage |
| **Backend** | Rust build | 8080 | REST API |
| **Frontend** | Nuxt SSR | 3000 | Web application |
| **Nginx** | nginx:1.27-alpine | 80/443 | Reverse proxy |
| **MailHog** | mailhog/mailhog | 8025 | Email testing (dev) |

### Deploy with Docker Compose

```bash
# 1. Enter infrastructure folder
cd infra

# 2. Create environment variables file
cp .env.example .env

# 3. Edit .env with your settings
nano .env
```

Example `.env`:
```env
# Database
POSTGRES_PASSWORD=your_secure_password

# Redis
REDIS_PASSWORD=your_redis_password

# JWT (minimum 32 characters)
JWT_SECRET=your_super_secure_jwt_secret_here_min_32_chars

# MinIO
MINIO_ACCESS_KEY=minioadmin
MINIO_SECRET_KEY=miniosecret

# Encryption
DB_ENCRYPTION_KEY=32_char_key_for_db

# SMTP (optional)
SMTP_HOST=smtp.gmail.com
SMTP_PORT=587
SMTP_USER=your@email.com
SMTP_PASSWORD=app_password
SMTP_FROM=noreply@app-auctions.com

# Frontend
FRONTEND_URL=https://app-auctions.com
NUXT_PUBLIC_API_BASE=https://app-auctions.com/api/v1
NUXT_PUBLIC_WS_URL=wss://app-auctions.com/api/v1/ws

# Ports
HTTP_PORT=80
HTTPS_PORT=443
```

### Docker commands

```bash
# Start all services (production)
docker-compose up -d

# Start with development services (MailHog)
docker-compose --profile dev up -d

# View logs
docker-compose logs -f

# View logs for specific service
docker-compose logs -f api

# Stop all services
docker-compose down

# Stop and remove volumes (⚠️ deletes data)
docker-compose down -v

# Rebuild after code changes
docker-compose up -d --build

# Horizontal scaling of backend (3 instances)
docker-compose up -d --scale api=3
```

### Access with Docker

| Service | URL | Credentials |
|---------|-----|-------------|
| Application | http://localhost | - |
| API | http://localhost/api/v1 | - |
| Swagger | http://localhost/api/v1/swagger-ui | - |
| MinIO Console | http://localhost:9001 | minioadmin / miniosecret |
| MailHog (dev) | http://localhost:8025 | - |

### Docker structure

```
infra/
├── docker-compose.yml      # Services configuration
├── Dockerfile              # Rust backend build
├── nginx/
│   ├── nginx.conf          # Reverse proxy configuration
│   └── certs/              # SSL certificates
└── .env.example            # Variables template
```

### Production with SSL (Let's Encrypt)

For production with HTTPS, place your certificates in `infra/nginx/certs/`:

```bash
# Generate Let's Encrypt certificates
certbot certonly --standalone -d app-auctions.com -d www.app-auctions.com

# Copy to nginx
cp /etc/letsencrypt/live/app-auctions.com/fullchain.pem infra/nginx/certs/
cp /etc/letsencrypt/live/app-auctions.com/privkey.pem infra/nginx/certs/

# Recreate containers
docker-compose up -d
```

### Health Checks

All services include automatic health checks:

```bash
# Check status
docker-compose ps

# Expected output:
# NAME                STATUS
# app-auctions-api-1    Up (healthy)
# app-auctions-db-1     Up (healthy)
# app-auctions-redis-1  Up (healthy)
```

## 📁 Project Structure

```
app-auctions/
├── backend/                    # Rust API (Actix Web)
│   ├── src/
│   │   ├── main.rs            # Entry point
│   │   ├── api_docs.rs        # OpenAPI/Swagger documentation
│   │   ├── auth/              # Authentication (login, register, 2FA)
│   │   ├── bin/               # Auxiliary binaries
│   │   ├── config/            # Application settings
│   │   ├── controllers/       # REST API controllers
│   │   │   ├── auctions_controller.rs    # Auctions CRUD
│   │   │   ├── auth_controller.rs        # Login/register/2FA
│   │   │   ├── conversations_controller.rs # Chat/messages
│   │   │   ├── finance_controller.rs     # Payments/wallets
│   │   │   ├── health_controller.rs      # Health check
│   │   │   ├── notifications_controller.rs # Notifications
│   │   │   ├── profiles_controller.rs    # User profiles
│   │   │   ├── reports_controller.rs     # Reports
│   │   │   ├── users_controller.rs       # User management
│   │   │   └── ws_controller.rs        # WebSocket
│   │   ├── db/                # Database connection and pool
│   │   ├── errors/            # Custom error handlers
│   │   ├── middleware/        # Auth, rate limiting, CORS
│   │   ├── models/            # Diesel models (33 entities)
│   │   │   ├── auction.rs, auction_bid.rs, auction_category.rs
│   │   │   ├── user.rs, profile.rs, role.rs
│   │   │   ├── wallet.rs, payment.rs, invoice.rs
│   │   │   ├── message.rs, conversation.rs, notification.rs
│   │   │   └── ...
│   │   ├── repositories/      # Data access layer (28 repos)
│   │   ├── routes/            # Route definitions
│   │   ├── services/          # Business rules
│   │   ├── utils/             # Helpers and utilities
│   │   └── ws/                # WebSocket handlers
│   ├── migrations/            # Database migrations (Diesel)
│   ├── locales/               # Translation files (i18n)
│   ├── Cargo.toml
│   └── diesel.toml
│
├── frontend/                   # Nuxt.js 4 application
│   ├── app/
│   │   ├── components/        # Vue components
│   │   │   ├── admin/         # AdminHeader, AdminSidebar, AdminContent, AdminFooter
│   │   │   ├── auth/          # Authentication components
│   │   │   ├── chat/          # Chat/message components
│   │   │   ├── ui/            # Generic UI components
│   │   │   ├── AppFooter.vue
│   │   │   └── AppHeader.vue
│   │   ├── composables/       # Vue composables (9)
│   │   │   ├── useAuth.ts
│   │   │   ├── useApiAlert.ts
│   │   │   └── ...
│   │   ├── layouts/           # Nuxt layouts
│   │   │   ├── auth.vue       # Authentication layout (FlyonUI)
│   │   │   ├── default.vue    # Admin dashboard layout
│   │   │   └── landing.vue    # Landing page layout
│   │   ├── middleware/        # Navigation middleware
│   │   ├── pages/             # Pages (file-based routing)
│   │   │   ├── index.vue      # Landing page
│   │   │   ├── auth/
│   │   │   │   ├── login.vue       # Login with 2FA
│   │   │   │   ├── register.vue    # Register
│   │   │   │   ├── forgot-password.vue
│   │   │   │   └── confirm.vue     # Email confirmation
│   │   │   ├── admin/
│   │   │   │   ├── dashboard/
│   │   │   │   │   └── index.vue   # Admin dashboard
│   │   │   │   ├── auctions/
│   │   │   │   ├── bids/
│   │   │   │   ├── vehicles/
│   │   │   │   ├── users/
│   │   │   │   └── settings/
│   │   │   └── settings/
│   │   ├── plugins/           # Nuxt plugins
│   │   ├── stores/            # Pinia stores
│   │   ├── types/             # TypeScript types
│   │   ├── utils/             # Utilities
│   │   ├── app.vue
│   │   └── main.css            # Tailwind + FlyonUI
│   ├── nuxt.config.ts
│   └── package.json
│
├── docs/                      # Documentation (IDEA.md, PRD.md)
├── infra/                     # Docker/K8s infrastructure
│   ├── docker-compose.yml
│   ├── Dockerfile
│   └── nginx/
├── .gitignore
└── README.md
```

## 📚 API Documentation

API documentation is available via Swagger UI after starting the backend:

```
http://localhost:8080/swagger-ui/
```

### Main endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/v1/auth/login` | Authentication |
| POST | `/api/v1/auth/register` | Registration |
| POST | `/api/v1/auth/refresh` | Refresh token |
| GET | `/api/v1/auctions` | List auctions |
| GET | `/api/v1/auctions/:id` | Auction details |
| POST | `/api/v1/auctions` | Create auction |
| POST | `/api/v1/auctions/:id/bid` | Place bid |
| GET | `/api/v1/users/me` | User profile |
| GET | `/api/v1/admin/dashboard` | Admin stats |

## 🤝 Contributing

Contributions are welcome! Please follow these steps:

1. Fork the project
2. Create your feature branch (`git checkout -b feature/new-feature`)
3. Commit your changes (`git commit -m 'feat: add new feature'`)
4. Push to the branch (`git push origin feature/new-feature`)
5. Open a Pull Request

### Code standards

- **Rust**: Follow `rustfmt` and `clippy` conventions
- **Vue/Nuxt**: Follow the [Vue Style Guide](https://vuejs.org/style-guide)
- Commits following [Conventional Commits](https://conventionalcommits.org)

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 👥 Authors

- **GilcierWeb** - *Initial development* - [GitHub](https://github.com/gilcierweb)

## 🙏 Acknowledgments

- [FlyonUI](https://flyonui.com) for providing UI components
- [Tabler Icons](https://tabler-icons.io) for the icons
- [Rust Lang](https://rust-lang.org) and [Vue.js](https://vuejs.org) communities for the amazing tools
- [Actix Web](https://actix.rs) community for the amazing tools
- [Nuxt](https://nuxt.com) community for the amazing tools
---

<p align="center">
  Made by <a href="https://github.com/gilcierweb">GilcierWeb</a>
  <a href="https://gilcierweb.com.br">https://gilcierweb.com.br</a>
</p>
