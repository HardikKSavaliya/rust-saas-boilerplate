# Roadmap — Rust ABP-style Boilerplate

This is the plan for building an **ASP.NET Boilerplate (ABP)-style framework for Rust**: a modular, multi-tenant,
production-ready application foundation with identity, permissions, settings, auditing, and more, delivered as a
Cargo workspace of focused crates plus a ready-to-run host application.

**Decisions (ABP defaults):**
- **Tenancy:** shared database, `tenant_id` column on tenant-scoped tables, automatic query filter (ABP's default).
- **Auth:** the framework issues its own JWTs (access + refresh); external IdP integration comes later (ABP uses OpenIddict).
- **Layout:** Cargo workspace, one crate per ABP module.

Legend: `[x]` done · `[ ]` planned · `[~]` in progress

---

## ✅ Milestone 0 — Baseline (done)

- [x] Project scaffolding
- [x] Axum server bootstrap
- [x] Structured logging (tracing)
- [x] Environment config loading (`DATABASE_URL` required, no hardcoded credentials)
- [x] Error handling layer (`AppError` → standard JSON error shape)
- [x] Health check and DB health check
- [x] PostgreSQL integration (SeaORM)
- [x] SeaORM migrations
- [x] User table schema
- [x] Email uniqueness enforcement (DB constraint → 409)
- [x] Password hashing (Argon2id)
- [x] User list pagination (`limit` / `offset`)
- [x] GitHub Actions CI (check, test, build, fmt, clippy)
- [x] Postman collection and local environment
- [x] Contributor guide, issue and PR templates

---

## 🧱 Milestone 1 — Core Framework (`abp-core`)

*The foundation every other module depends on.*

### Workspace
- [ ] Convert repo to a Cargo workspace (`crates/abp-core`, `crates/abp-*`, `apps/host`)
- [ ] Shared lint config (`[workspace.lints]`), rustfmt and clippy in CI for all crates
- [ ] Workspace-level dependency versions

### Entities & Repositories
- [ ] Base entity traits: `Entity`, `HasId`, `CreationAudited`, `ModificationAudited`, `DeletionAudited`
- [ ] Generic repository trait (`Repository<E>`): get, list, insert, update, delete
- [ ] Repository implementation over SeaORM
- [ ] Soft delete (`is_deleted`, `deleted_at`, `deleted_by`) with automatic filter
- [ ] Data filter system: enable/disable filters (soft delete, tenant, active) per scope

### Unit of Work
- [ ] Per-request unit of work as Axum middleware (begin tx, commit on 2xx, roll back otherwise)
- [ ] `UnitOfWork` extractor so handlers never manage transactions manually
- [ ] Explicit `disable_uow` opt-out per route

### Application Services & DTOs
- [ ] `ApplicationService` trait and service registration
- [ ] Input/output DTO conventions (no entity leaks to the API)
- [ ] Paged result type (`PagedResultDto<T>`: items, total count)
- [ ] Auto-mounting of service methods under `/api/app/{service}` (macro or builder)

### Dependency Injection
- [ ] Typed service container (`ServiceProvider`) with lifetimes: singleton, scoped, transient
- [ ] Provider injection into `AppState` and extractors

### Validation & Errors
- [ ] Validation via the `validator` crate, with field-level error details
- [ ] `BusinessException` variant with an error code and localizable message
- [ ] Standard error envelope: `{ code, message, details, correlationId }`
- [ ] Map `ValidationError` to 422 and `BusinessException` to 403/409 consistently

### Misc
- [ ] Request correlation ID middleware (`X-Correlation-Id`)
- [ ] Clock abstraction (`Clock` trait) for testable timestamps
- [ ] GUID generator abstraction (`IGuidGenerator` equivalent)

---

## 🔐 Milestone 2 — Identity & Authentication (`abp-identity`, `abp-auth`)

### Users
- [x] Users table and basic CRUD
- [ ] User registration (`POST /api/account/register`)
- [ ] User login (`POST /api/account/login`)
- [ ] Email verification flow
- [ ] Password reset flow
- [ ] Change password
- [ ] Lockout after repeated failed logins
- [ ] `GET /api/identity/users/me` (current user profile)
- [ ] Profile update and avatar/metadata fields
- [ ] Soft delete for users

### Roles & Claims
- [ ] Roles table and user–role join table
- [ ] Role CRUD endpoints
- [ ] Claims per user and per role
- [ ] Default roles for new users (ABP `IsDefault`)
- [ ] Static roles that cannot be deleted (ABP `IsStatic`)

### Tokens & Sessions
- [ ] JWT access tokens (short-lived, with tenant and role claims)
- [ ] JWT refresh tokens (rotating, stored hashed)
- [ ] Token revocation (logout, password change invalidates tokens)
- [ ] `JWT_SECRET` from config with a minimum-length check at startup
- [ ] Auth middleware / `Authorized` extractor that sets the current user and tenant

---

## 🏢 Milestone 3 — Multi-Tenancy (`abp-tenancy`)

- [ ] Tenant table and tenant CRUD (`/api/tenant-management/tenants`)
- [ ] Tenant resolution strategies: header (`X-Tenant-Id`), subdomain, JWT claim
- [ ] `tenant_id` column on tenant-scoped tables, with a migration helper
- [ ] Automatic tenant query filter applied to every read and write
- [ ] Host vs tenant context (`CurrentTenant::change(...)` equivalent)
- [ ] Tenant-scoped uniqueness (e.g. email unique per tenant)
- [ ] Tenant isolation tests (one tenant cannot read another's rows)
- [ ] Tenant-level connection-string override (optional, for DB-per-tenant later)

### Organizations (SaaS layer on top of tenants)
- [ ] Organization model and org-user membership table
- [ ] Org roles: owner, admin, member
- [ ] Org-scoped JWT claims
- [ ] Org guard middleware
- [ ] Team invites (email token, expiry, accept flow)

---

## 🛡️ Milestone 4 — Authorization (`abp-permissions`)

- [ ] Permission definitions (groups, names, display names), registered at startup
- [ ] Permission table: grants per role, per user, per tenant
- [ ] `RequirePermission<P>` extractor or `#[authorize(...)]`-style attribute
- [ ] Permission check that honours the current tenant and user
- [ ] Permission management endpoints (grant and revoke)
- [ ] Permission cache with invalidation on change
- [ ] Permission tests for allow, deny, and tenant isolation

---

## ⚙️ Milestone 5 — Settings (`abp-settings`)

- [ ] Setting definitions (name, default, scope, is-visible)
- [ ] Setting scopes: global, tenant, user
- [ ] Setting values table with scope resolution (user → tenant → global → default)
- [ ] Setting management endpoints
- [ ] Setting cache with invalidation

---

## 🎚️ Milestone 6 — Feature Management & Editions (`abp-features`)

- [ ] Feature definitions (boolean, numeric, string) with defaults
- [ ] Editions (e.g. Free, Pro, Enterprise) grouping feature values
- [ ] Per-tenant feature overrides
- [ ] `RequireFeature` guard for routes
- [ ] Usage quotas and rate plans (numeric features with limits)

### Billing (on top of features)
- [ ] Stripe customer creation
- [ ] Subscription plans mapped to editions
- [ ] Checkout sessions
- [ ] Webhook verification (signature check, replay protection)
- [ ] Subscription lifecycle handling (created, updated, canceled, past due)
- [ ] Feature gating by plan

---

## 📜 Milestone 7 — Audit Logging (`abp-audit`)

- [ ] Audit log table (user, tenant, service, method, URL, status, duration, client IP)
- [ ] Audit middleware that records every API call
- [ ] Entity change tracking (old and new values, per property)
- [ ] Automatic `CreatorId`, `LastModifierId`, `DeleterId` stamping
- [ ] Audit log query endpoint with paging and filters
- [ ] Sensitive field masking (passwords, tokens never logged)

---

## 🌐 Milestone 8 — Localization (`abp-localization`)

- [ ] Resource files per language (JSON or TOML)
- [ ] Language resolution: query param, cookie, `Accept-Language`, tenant default
- [ ] Localized `BusinessException` messages
- [ ] Language management endpoints (enable and disable languages)

---

## 🔌 Milestone 9 — Infrastructure Services

### Background Jobs (`abp-jobs`)
- [ ] Job table with retry, backoff, and dead-letter state
- [ ] Worker loop (or `apalis` integration)
- [ ] Job definitions via a trait, with typed arguments
- [ ] Recurring jobs
- [ ] Job admin endpoints

### Event Bus (`abp-events`)
- [ ] In-process local event bus (typed handlers)
- [ ] Entity change events (created, updated, deleted)
- [ ] Distributed event bus trait with a Redis or NATS adapter

### Caching (`abp-cache`)
- [ ] Cache trait with an in-memory implementation (`moka`)
- [ ] Redis implementation
- [ ] Cache invalidation hooks used by permissions and settings

### Email (`abp-emailing`)
- [ ] Email sender trait
- [ ] SMTP implementation
- [ ] Console implementation for development
- [ ] Templated emails (welcome, verification, password reset, invite)

### Blob Storage (`abp-blob-storing`)
- [ ] Blob storage trait
- [ ] Local filesystem provider
- [ ] S3-compatible provider

### Text Templating (`abp-text-templating`)
- [ ] Template engine integration (`tera` or `minijinja`)
- [ ] Template registry with per-tenant overrides

### Timing & Clock
- [ ] Timezone-aware timing helpers
- [ ] Per-tenant timezone setting

---

## 🧩 Milestone 10 — Module System

- [ ] `Module` trait: `configure_services`, `configure_routes`, `on_startup`
- [ ] Module dependency declarations (a module may require another)
- [ ] Application builder: `App::new().with_module(IdentityModule).with_module(...)`
- [ ] Each module ships its own migrations and permissions
- [ ] Module documentation template

---

## 📚 Milestone 11 — API Surface & Developer Experience

### API
- [ ] OpenAPI generation (`utoipa`) for every endpoint and DTO
- [ ] Swagger UI at `/swagger` (development only by default)
- [ ] Consistent route naming: `/api/{area}/{resource}`
- [ ] API versioning strategy documented

### Testing
- [ ] Integration test harness with a real Postgres (Testcontainers)
- [ ] Test fixtures: tenant, user, role, and permission builders
- [ ] Contract tests against the OpenAPI spec
- [ ] Load test scenario (k6 or Goose)
- [ ] Coverage reporting in CI

### Tooling
- [ ] Seed data command
- [ ] Admin CLI (create tenant, create admin user, reset password)
- [ ] `cargo generate` project template (`abp-template`)
- [ ] Postman collection kept in sync with OpenAPI
- [ ] Dev container (`.devcontainer`) with Postgres

---

## 🚢 Milestone 12 — Deployment & Operations

- [ ] Multi-stage Dockerfile (production image, non-root user)
- [ ] `docker-compose.yml` for app and Postgres
- [ ] Fly.io deployment config
- [ ] Railway deployment config
- [x] GitHub Actions CI (check, test, build, lint)
- [ ] Docker build job in CI
- [ ] Automated migrations on deploy (with a migration lock)
- [ ] Liveness and readiness probes (`/health/live`, `/health/ready`)
- [ ] Prometheus metrics endpoint (`/metrics`)
- [ ] Structured JSON logs in production
- [ ] Graceful shutdown drains in-flight requests

---

## 🧭 Milestone 13 — Security Hardening

- [ ] Rate limiting per IP and per user (tower layer)
- [ ] Security headers middleware
- [ ] CORS configuration from config, not hardcoded
- [ ] Input size limits
- [ ] Dependency audit in CI (`cargo audit`, `cargo deny`)
- [ ] Secrets never logged (enforced by redaction tests)

---

## 🎯 Stretch Goals

- [ ] External identity provider integration (OIDC, e.g. Keycloak or Auth0)
- [ ] DB-per-tenant isolation option
- [ ] Distributed tracing (OpenTelemetry)
- [ ] Event sourcing
- [ ] CQRS read models
- [ ] Plugin system
- [ ] GraphQL gateway

---

## 🧠 Interview Readiness Checklist

- [ ] Explain Axum extractor model
- [ ] Explain SeaORM entity model and queries
- [ ] Explain JWT auth vs sessions
- [ ] Explain multi-tenant schema design
- [ ] Explain Stripe webhook security
- [ ] Explain Rust async runtime model

---

## 🏁 Definition of Done (v1.0)

- Milestones 1 to 4 complete (core, identity, tenancy, permissions), with integration tests
- Settings, feature management, and audit logging working (Milestones 5 to 7)
- OpenAPI and Swagger UI published for every endpoint
- Docker image builds in CI and runs with `docker compose up`
- CI green on `main`, including fmt, clippy with `-D warnings`, tests, and audit
- README matches the implemented state, with no unbuilt features advertised
- At least one contributor PR merged from the public contributor guide
