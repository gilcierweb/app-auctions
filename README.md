# AutoLeilão - Plataforma de Leilões de Veículos

[![Nuxt.js](https://img.shields.io/badge/Nuxt.js-4.4.2-00DC82?logo=nuxt.js)](https://nuxt.com)
[![Vue.js](https://img.shields.io/badge/Vue.js-3.5-4FC08D?logo=vue.js)](https://vuejs.org)
[![Rust](https://img.shields.io/badge/Rust-1.85+-000000?logo=rust)](https://www.rust-lang.org)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind_CSS-4.2-06B6D4?logo=tailwind-css)](https://tailwindcss.com)
[![FlyonUI](https://img.shields.io/badge/FlyonUI-2.4.1-7C3AED)](https://flyonui.com)
[![Docker](https://img.shields.io/badge/Docker-Compose-2496ED?logo=docker)](https://docker.com)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

> Plataforma moderna e escalável para leilões de veículos novos e usados, conectando vendedores e compradores em tempo real.

![AutoLeilão Preview](./docs/preview.png)

## 📋 Índice

- [Visão Geral](#-visão-geral)
- [Funcionalidades](#-funcionalidades)
- [Arquitetura](#-arquitetura)
- [Tecnologias](#-tecnologias)
- [Pré-requisitos](#-pré-requisitos)
- [Instalação](#-instalação)
- [Configuração](#-configuração)
- [Uso](#-uso)
- [Estrutura do Projeto](#-estrutura-do-projeto)
- [API Documentation](#-api-documentation)
- [Contribuição](#-contribuição)
- [Licença](#-licença)

## 🎯 Visão Geral

O **AutoLeilão** é uma plataforma completa de leilões de veículos desenvolvida com tecnologias modernas e de alta performance. O sistema permite:

- Cadastro e gerenciamento de veículos para leilão
- Sistema de lances em tempo real
- Painel administrativo completo
- Autenticação segura com 2FA/TOTP
- Internacionalização (PT-BR, EN, ES)
- Dashboard analítico

## ✨ Funcionalidades

### 🚗 Para Vendedores
- Cadastro de veículos com fotos e documentação
- Definição de preço inicial e incremento de lance
- Acompanhamento de lances em tempo real
- Chat integrado com compradores
- Sistema de vistoria digital

### 👤 Para Compradores
- Busca avançada por marca, modelo, ano, localização
- Favoritar leilões
- Sistema de lances automáticos
- Notificações de outbid
- Histórico de lances e compras

### 🔧 Administrativo
- Dashboard com métricas em tempo real
- Gestão de usuários (vendedores/compradores)
- Moderação de leilões
- Relatórios financeiros
- Sistema de KYC/verificação de identidade

### 🔐 Segurança
- Autenticação JWT com refresh tokens
- 2FA/TOTP para proteção de conta
- Rate limiting por endpoint
- CORS configurável
- Headers de segurança (HSTS, CSP, etc.)

## 🏗️ Arquitetura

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

## 🛠️ Tecnologias

### Frontend
| Tecnologia | Versão | Descrição |
|------------|--------|-----------|
| [Nuxt.js](https://nuxt.com) | 4.4.2 | Framework Vue.js full-stack |
| [Vue.js](https://vuejs.org) | 3.5 | Framework JavaScript progressivo |
| [Tailwind CSS](https://tailwindcss.com) | 4.2.2 | Framework CSS utilitário |
| [FlyonUI](https://flyonui.com) | 2.4.1 | Biblioteca de componentes |
| [Pinia](https://pinia.vuejs.org) | 2.x | Gerenciamento de estado |
| [Vue I18n](https://vue-i18n.intlify.dev) | 10.2.4 | Internacionalização |
| [Tabler Icons](https://tabler-icons.io) | 1.2.33 | Ícones modernos |

### Backend
| Tecnologia | Versão | Descrição |
|------------|--------|-----------|
| [Rust](https://www.rust-lang.org) | 1.85+ | Linguagem de sistemas |
| [Actix Web](https://actix.rs) | 4.13 | Framework web async |
| [Diesel](https://diesel.rs) | 2.3.7 | ORM e query builder |
| [PostgreSQL](https://www.postgresql.org) | 15+ | Banco de dados relacional |
| [Redis](https://redis.io) | 7.x | Cache e sessões |
| [JWT](https://jwt.io) | 9.x | Autenticação via tokens |
| [TOTP](https://crates.io/crates/totp-rs) | 5.x | 2FA/Autenticação de dois fatores |

## 📦 Pré-requisitos

- **Rust** 1.85+ ([instalar](https://www.rust-lang.org/tools/install))
- **Node.js** 20+ ([instalar](https://nodejs.org))
- **pnpm** 9+ (`npm install -g pnpm`)
- **PostgreSQL** 15+ ([instalar](https://www.postgresql.org/download))
- **Redis** 7+ ([instalar](https://redis.io/docs/getting-started))

## 🚀 Instalação

### 1. Clone o repositório

```bash
git clone https://github.com/gilcierweb/app-auctions.git
cd app-auctions
```

### 2. Configurar Backend

```bash
# Entrar na pasta do backend
cd backend

# Copiar arquivo de exemplo
cp .env.example .env

# Editar .env com suas configurações
DATABASE_URL=postgres://user:password@localhost:5432/autoleilao
REDIS_URL=redis://localhost:6379
JWT_SECRET=seu_jwt_secret_aqui

# Instalar dependências e compilar
cargo build --release

# Rodar migrations
diesel migration run

# Iniciar servidor
cargo run
```

### 3. Configurar Frontend

```bash
# Entrar na pasta do frontend
cd ../frontend

# Instalar dependências
pnpm install

# Copiar arquivo de ambiente
cp .env.example .env

# Iniciar servidor de desenvolvimento
pnpm dev
```

Acesse `http://localhost:3000` para visualizar a aplicação.

## ⚙️ Configuração

### Variáveis de Ambiente - Backend (.env)

```env
# Database
DATABASE_URL=postgres://user:password@localhost:5432/autoleilao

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

# CORS
CORS_ALLOWED_ORIGINS=http://localhost:3000,https://autoleilao.com

# Logging
RUST_LOG=info
```

### Variáveis de Ambiente - Frontend (.env)

```env
# API
NUXT_PUBLIC_API_URL=http://localhost:8080/api/v1

# App
NUXT_PUBLIC_APP_NAME=AutoLeilão
NUXT_PUBLIC_APP_URL=http://localhost:3000
```

## 🖥️ Uso

### Comandos disponíveis

```bash
# Backend
cd backend
cargo run              # Iniciar servidor de desenvolvimento
cargo build --release  # Compilar para produção
cargo test             # Executar testes
cargo clippy           # Verificar código
diesel migration run   # Aplicar migrations
diesel migration redo  # Reverter última migration

# Frontend
cd frontend
pnpm dev               # Iniciar servidor de desenvolvimento
pnpm build             # Compilar para produção
pnpm preview           # Visualizar build de produção
pnpm generate          # Gerar site estático
```

### Acessos padrão

- **Frontend**: http://localhost:3000
- **Backend API**: http://localhost:8080/api/v1
- **Swagger UI**: http://localhost:8080/swagger-ui/
- **Health Check**: http://localhost:8080/health

## � Docker / Infraestrutura

O projeto inclui configuração completa de Docker Compose para deploy em produção ou desenvolvimento.

### Serviços incluídos

| Serviço | Imagem | Porta | Descrição |
|---------|--------|-------|-----------|
| **PostgreSQL** | postgres:16-alpine | 5432 | Banco de dados relacional |
| **Redis** | redis:7-alpine | 6379 | Cache e sessões |
| **MinIO** | minio/minio | 9000/9001 | Storage S3-compatible |
| **Backend** | Rust build | 8080 | API REST |
| **Frontend** | Nuxt SSR | 3000 | Aplicação web |
| **Nginx** | nginx:1.27-alpine | 80/443 | Reverse proxy |
| **MailHog** | mailhog/mailhog | 8025 | Email testing (dev) |

### Deploy com Docker Compose

```bash
# 1. Entrar na pasta de infraestrutura
cd infra

# 2. Criar arquivo de variáveis de ambiente
cp .env.example .env

# 3. Editar .env com suas configurações
nano .env
```

Exemplo de `.env`:
```env
# Database
POSTGRES_PASSWORD=seu_password_seguro

# Redis
REDIS_PASSWORD=seu_redis_password

# JWT (mínimo 32 caracteres)
JWT_SECRET=seu_jwt_secret_super_seguro_aqui_min_32_chars

# MinIO
MINIO_ACCESS_KEY=minioadmin
MINIO_SECRET_KEY=miniosecret

# Encryption
DB_ENCRYPTION_KEY=chave_32_chars_para_db

# SMTP (opcional)
SMTP_HOST=smtp.gmail.com
SMTP_PORT=587
SMTP_USER=seu@email.com
SMTP_PASSWORD=app_password
SMTP_FROM=noreply@autoleilao.com

# Frontend
FRONTEND_URL=https://autoleilao.com
NUXT_PUBLIC_API_BASE=https://autoleilao.com/api/v1
NUXT_PUBLIC_WS_URL=wss://autoleilao.com/api/v1/ws

# Ports
HTTP_PORT=80
HTTPS_PORT=443
```

### Comandos Docker

```bash
# Iniciar todos os serviços (produção)
docker-compose up -d

# Iniciar com serviços de desenvolvimento (MailHog)
docker-compose --profile dev up -d

# Ver logs
docker-compose logs -f

# Ver logs de um serviço específico
docker-compose logs -f api

# Parar todos os serviços
docker-compose down

# Parar e remover volumes (⚠️ apaga dados)
docker-compose down -v

# Rebuild após mudanças no código
docker-compose up -d --build

# Escala horizontal do backend (3 instâncias)
docker-compose up -d --scale api=3
```

### Acessos com Docker

| Serviço | URL | Credenciais |
|---------|-----|-------------|
| Aplicação | http://localhost | - |
| API | http://localhost/api/v1 | - |
| Swagger | http://localhost/api/v1/swagger-ui | - |
| MinIO Console | http://localhost:9001 | minioadmin / miniosecret |
| MailHog (dev) | http://localhost:8025 | - |

### Estrutura Docker

```
infra/
├── docker-compose.yml      # Configuração dos serviços
├── Dockerfile              # Build do backend Rust
├── nginx/
│   ├── nginx.conf          # Configuração reverse proxy
│   └── certs/              # Certificados SSL
└── .env.example            # Template de variáveis
```

### Produção com SSL (Let's Encrypt)

Para produção com HTTPS, coloque seus certificados em `infra/nginx/certs/`:

```bash
# Gerar certificados Let's Encrypt
certbot certonly --standalone -d autoleilao.com -d www.autoleilao.com

# Copiar para o nginx
cp /etc/letsencrypt/live/autoleilao.com/fullchain.pem infra/nginx/certs/
cp /etc/letsencrypt/live/autoleilao.com/privkey.pem infra/nginx/certs/

# Recriar containers
docker-compose up -d
```

### Health Checks

Todos os serviços incluem health checks automáticos:

```bash
# Verificar status
docker-compose ps

# Saída esperada:
# NAME                STATUS
# autoleilao-api-1    Up (healthy)
# autoleilao-db-1     Up (healthy)
# autoleilao-redis-1  Up (healthy)
```

## 📁 Estrutura do Projeto

```
app-auctions/
├── backend/                    # API Rust (Actix Web)
│   ├── src/
│   │   ├── main.rs            # Entry point
│   │   ├── api_docs.rs        # OpenAPI/Swagger documentation
│   │   ├── auth/              # Autenticação (login, registro, 2FA)
│   │   ├── bin/               # Binários auxiliares
│   │   ├── config/            # Configurações da aplicação
│   │   ├── controllers/       # Controllers REST API
│   │   │   ├── auctions_controller.rs    # CRUD leilões
│   │   │   ├── auth_controller.rs        # Login/registro/2FA
│   │   │   ├── conversations_controller.rs # Chat/mensagens
│   │   │   ├── finance_controller.rs     # Pagamentos/wallets
│   │   │   ├── health_controller.rs      # Health check
│   │   │   ├── notifications_controller.rs # Notificações
│   │   │   ├── profiles_controller.rs    # Perfis de usuário
│   │   │   ├── reports_controller.rs     # Denúncias
│   │   │   ├── users_controller.rs       # Gestão de usuários
│   │   │   └── ws_controller.rs        # WebSocket
│   │   ├── db/                # Conexão e pool de database
│   │   ├── errors/            # Handlers de erro customizados
│   │   ├── middleware/        # Auth, rate limiting, CORS
│   │   ├── models/            # Models Diesel (33 entidades)
│   │   │   ├── auction.rs, auction_bid.rs, auction_category.rs
│   │   │   ├── user.rs, profile.rs, role.rs
│   │   │   ├── wallet.rs, payment.rs, invoice.rs
│   │   │   ├── message.rs, conversation.rs, notification.rs
│   │   │   └── ...
│   │   ├── repositories/      # Camada de acesso a dados (28 repos)
│   │   ├── routes/            # Definição de rotas
│   │   ├── services/          # Regras de negócio
│   │   ├── utils/             # Helpers e utilitários
│   │   └── ws/                # WebSocket handlers
│   ├── migrations/            # Database migrations (Diesel)
│   ├── locales/               # Arquivos de tradução (i18n)
│   ├── Cargo.toml
│   └── diesel.toml
│
├── frontend/                   # Aplicação Nuxt.js 4
│   ├── app/
│   │   ├── components/        # Componentes Vue
│   │   │   ├── admin/         # AdminHeader, AdminSidebar, AdminContent, AdminFooter
│   │   │   ├── auth/          # Componentes de autenticação
│   │   │   ├── chat/          # Componentes de chat/mensagens
│   │   │   ├── ui/            # Componentes UI genéricos
│   │   │   ├── AppFooter.vue
│   │   │   └── AppHeader.vue
│   │   ├── composables/       # Composables Vue (9)
│   │   │   ├── useAuth.ts
│   │   │   ├── useApiAlert.ts
│   │   │   └── ...
│   │   ├── layouts/           # Layouts Nuxt
│   │   │   ├── auth.vue       # Layout autenticação (FlyonUI)
│   │   │   ├── default.vue    # Layout admin dashboard
│   │   │   └── landing.vue    # Layout landing page
│   │   ├── middleware/        # Middleware de navegação
│   │   ├── pages/             # Páginas (file-based routing)
│   │   │   ├── index.vue      # Landing page
│   │   │   ├── auth/
│   │   │   │   ├── login.vue       # Login com 2FA
│   │   │   │   ├── register.vue    # Registro
│   │   │   │   ├── forgot-password.vue
│   │   │   │   └── confirm.vue     # Confirmação email
│   │   │   ├── admin/
│   │   │   │   ├── dashboard/
│   │   │   │   │   └── index.vue   # Dashboard admin
│   │   │   │   ├── auctions/
│   │   │   │   ├── bids/
│   │   │   │   ├── vehicles/
│   │   │   │   ├── users/
│   │   │   │   └── settings/
│   │   │   └── settings/
│   │   ├── plugins/           # Plugins Nuxt
│   │   ├── stores/            # Pinia stores
│   │   ├── types/             # Tipos TypeScript
│   │   ├── utils/             # Utilitários
│   │   ├── app.vue
│   │   └── main.css            # Tailwind + FlyonUI
│   ├── nuxt.config.ts
│   └── package.json
│
├── docs/                      # Documentação (IDEA.md, PRD.md)
├── infra/                     # Infraestrutura Docker/K8s
│   ├── docker-compose.yml
│   ├── Dockerfile
│   └── nginx/
├── .gitignore
└── README.md
```

## 📚 API Documentation

A documentação da API está disponível via Swagger UI após iniciar o backend:

```
http://localhost:8080/swagger-ui/
```

### Endpoints principais

| Método | Endpoint | Descrição |
|--------|----------|-----------|
| POST | `/api/v1/auth/login` | Autenticação |
| POST | `/api/v1/auth/register` | Registro |
| POST | `/api/v1/auth/refresh` | Refresh token |
| GET | `/api/v1/auctions` | Listar leilões |
| GET | `/api/v1/auctions/:id` | Detalhes do leilão |
| POST | `/api/v1/auctions` | Criar leilão |
| POST | `/api/v1/auctions/:id/bid` | Dar lance |
| GET | `/api/v1/users/me` | Perfil do usuário |
| GET | `/api/v1/admin/dashboard` | Stats admin |

## 🤝 Contribuição

Contribuições são bem-vindas! Por favor, siga estes passos:

1. Fork o projeto
2. Crie sua feature branch (`git checkout -b feature/nova-feature`)
3. Commit suas mudanças (`git commit -m 'feat: adiciona nova feature'`)
4. Push para a branch (`git push origin feature/nova-feature`)
5. Abra um Pull Request

### Padrões de código

- **Rust**: Siga as convenções do `rustfmt` e `clippy`
- **Vue/Nuxt**: Siga o [Style Guide do Vue](https://vuejs.org/style-guide)
- Commits seguindo [Conventional Commits](https://conventionalcommits.org)

## 📄 Licença

Este projeto está licenciado sob a Licença MIT - veja o arquivo [LICENSE](LICENSE) para detalhes.

## 👥 Autores

- **GilcierWeb** - *Desenvolvimento inicial* - [GitHub](https://github.com/gilcierweb)

## 🙏 Agradecimentos

- [FlyonUI](https://flyonui.com) por fornecer os componentes de UI
- [Tabler Icons](https://tabler-icons.io) pelos ícones
- Comunidade Rust e Vue.js pelas ferramentas incríveis

---

<p align="center">
  Feito por <a href="https://github.com/gilcierweb">GilcierWeb</a>
  <a href="https://gilcierweb.com.br">https://gilcierweb.com.br</a>
</p>
