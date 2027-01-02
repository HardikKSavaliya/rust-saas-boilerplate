# Rust ABP — A Boilerplate Framework for Rust

An **ASP.NET Boilerplate (ABP)-style** application framework for Rust, built on **Axum, SeaORM, and PostgreSQL**.
The goal is the same starting point ABP gives .NET teams: modular, multi-tenant, with identity, permissions,
settings, auditing, and a clean application-service layer, so you can focus on your product instead of plumbing.

> **Status: early development.** Only the foundation is built today. See [Current status](#-current-status) and the
> full [roadmap](./TODO.md).

---

## 🎯 What we're building

Modeled on [ASP.NET Boilerplate](https://github.com/aspnetboilerplate/aspnetboilerplate):

| ABP capability | Rust equivalent (planned) |
|---|---|
| Application services and DTOs | Service traits, auto-mounted under `/api/app/...` |
| Repositories and Unit of Work | Generic repository over SeaORM; per-request transactions |
| Multi-tenancy | Shared database, `tenant_id` filter, tenant resolution |
| Identity, roles, claims | Users, roles, JWT access and refresh tokens |
| Permissions | `RequirePermission<P>` extractor, grants per role, user, tenant |
| Settings | Global, tenant, and user scopes |
| Feature management and editions | Per-tenant feature flags and quotas |
| Audit logging | Request and entity-change auditing |
| Localization | Resource files, `Accept-Language` resolution |
| Background jobs, events, caching | Job queue, local and distributed events, cache trait |
| Email, blob storage, text templating | Provider traits with default implementations |
| Swagger / OpenAPI | Generated from the code with `utoipa` |
| Module system | Cargo workspace, one crate per module |

The full plan, with every item tracked, is in [`TODO.md`](./TODO.md).

---

## ✅ Current status

**Built and tested:**
- REST API on Axum with a standard JSON error shape
- PostgreSQL with SeaORM and versioned migrations
- Users: create, list (paged), get, update, delete
- Argon2id password hashing (passwords never stored or returned in plaintext)
- Email uniqueness enforced by the database (returns 409)
- Health endpoints: `/health`, `/health/db`
- Structured logging with `tracing`; the database password is redacted in logs
- GitHub Actions CI: check, test, build, fmt, clippy with `-D warnings`
- Postman collection for every current endpoint

**Planned (not built yet):** login, JWT, roles, multi-tenancy, permissions, settings, audit logging, Docker,
Stripe billing. Nothing below is available until it is checked off in `TODO.md`.

---

## 🏗️ Architecture (current)

```txt
src/
├── app.rs          Router assembly
├── main.rs         Binary entry point
├── lib.rs          Public library API
├── config.rs       Environment configuration
├── db.rs           Database connection and migrations
├── error.rs        AppError and the JSON error envelope
├── state.rs        Shared application state
├── migration/      SeaORM migrations
└── modules/
    ├── health/     Health checks
    └── users/      Users (entity, handler, routes, password hashing)
```

The target layout is a Cargo workspace with one crate per module (`abp-core`, `abp-identity`, `abp-tenancy`,
`abp-permissions`, and so on). See Milestone 10 in [`TODO.md`](./TODO.md).

---

## 🚀 Quick start

### Prerequisites

- Rust (stable, 1.75 or newer)
- PostgreSQL 14 or newer (local install, or a container)

### 1. Clone and configure

```bash
git clone https://github.com/HardikKSavaliya/rust-saas-boilerplate.git
cd rust-saas-boilerplate
cp .env.example .env
# Edit .env and set DATABASE_URL to your database
```

### 2. Start Postgres

Any Postgres works. For example, with Docker:

```bash
docker run -d --name rsb-postgres -e POSTGRES_PASSWORD=postgres -e POSTGRES_DB=saas -p 5432:5432 postgres:16
```

### 3. Run the server

Migrations run automatically on startup.

```bash
cargo run
```

The server listens on `http://localhost:3000` by default.

### 4. Try it

```bash
curl http://localhost:3000/health
curl -X POST http://localhost:3000/api/users \
  -H 'Content-Type: application/json' \
  -d '{"email":"ada@example.com","name":"Ada","password":"correct-horse"}'
curl http://localhost:3000/api/users
```

Or import [`postman/rust-saas-boilerplate.postman_collection.json`](./postman/rust-saas-boilerplate.postman_collection.json)
and the environment file next to it.

---

## 🔌 API (current)

| Method | Path | Purpose |
|---|---|---|
| GET | `/` | Banner |
| GET | `/health` | Liveness |
| GET | `/health/db` | Database connectivity |
| POST | `/api/users` | Create a user (201, 409 on duplicate email, 422 on invalid input) |
| GET | `/api/users?limit=&offset=` | List users (limit 1–100, default 50) |
| GET | `/api/users/{id}` | Get a user |
| PUT | `/api/users/{id}` | Update a user |
| DELETE | `/api/users/{id}` | Delete a user (hard delete for now) |

---

## ⚙️ Configuration

Set these in `.env` or the environment. See [`.env.example`](./.env.example).

| Variable | Required | Default | Notes |
|---|---|---|---|
| `DATABASE_URL` | yes | none | Postgres connection string |
| `HOST` | no | `0.0.0.0` | Hostnames such as `localhost` are accepted |
| `PORT` | no | `3000` | |
| `ENVIRONMENT` | no | `development` | `production` limits logs to errors |
| `RUST_LOG` | no | `info` | Overrides the default log filter |

Logging: in production only ERROR logs are shown; in development INFO and above. Errors always show.

---

## 📦 Using as a library

```toml
[dependencies]
rust-saas-boilerplate = { git = "https://github.com/HardikKSavaliya/rust-saas-boilerplate.git" }
```

See [`USAGE.md`](./USAGE.md), [`PACKAGE_USAGE.md`](./PACKAGE_USAGE.md), and [`HEALTH_USAGE.md`](./HEALTH_USAGE.md).

---

## 🧪 Development

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

CI runs the same checks on every push and pull request.

---

## 🤝 Contributing

Contributions are welcome, and we especially want help with the modules on the roadmap.

- Read [`CONTRIBUTING.md`](./CONTRIBUTING.md) for the workflow, coding standards, and how to pick a task.
- Look for issues labelled **`good first issue`** or **`help wanted`**.
- Open an issue before starting a large change, so we can agree on the design.

---

## 📜 License

MIT. See [`LICENSE`](./LICENSE).
