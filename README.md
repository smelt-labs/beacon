# Beacon

**Beacon** is a fast, self-hosted, single-binary uptime monitoring tool inspired by [Uptime Kuma](https://github.com/louislam/uptime-kuma), rewritten from scratch with **Rust**, **Axum**, **SQLite (SQLx)**, and **React + Tailwind CSS**.

## Tech Stack

- **Backend**: Rust (`axum` 0.8, `tokio`, `sqlx` SQLite with WAL mode, `reqwest`, `argon2`, `jsonwebtoken`)
- **Frontend**: React 19, TypeScript, Vite, Tailwind CSS v4 (embedded directly into the Rust binary via `rust-embed`)
- **Realtime**: Native WebSocket (`/ws`) broadcasting live heartbeat and monitor state events
- **Deployment**: Single binary or Docker (`docker/Dockerfile` & `docker/docker-compose.yml`)

## Features (Phase 1)

- **Monitor Types**:
  - `http` — HTTP(S) with custom method, headers, body, Basic Auth, accepted status codes, redirect limits, and TLS skip
  - `keyword` — HTTP(S) substring & inverted keyword matching
  - `json-query` — HTTP(S) JSON path assertion
  - `port` — TCP port connectivity & latency check
  - `ping` — ICMP Ping check
  - `dns` — DNS record lookup (`A`, `AAAA`, `CNAME`, `MX`, `TXT`, `NS`) via DoH / system resolver
  - `push` — Passive inbound heartbeat (`GET` / `POST /api/push/:token`)
  - Upside-down mode, configurable intervals, retries (`max_retries`), and resend intervals
- **Notification Providers**:
  - Webhook (JSON), Discord, Telegram, Slack, Gotify, ntfy
- **Dashboard & Public Status Pages**:
  - First-run Admin Setup & JWT authentication
  - Live WebSocket heartbeat bars, 24h & 30d uptime percentages, and average latency
  - Public Status Pages (`/status/:slug`) with monitor groups and pinned incidents
  - Prometheus metrics endpoint (`/metrics`)
  - Maintenance windows & Tags support

## Monorepo Structure

```text
beacon/
├── apps/
│   └── web/               # React 19 + Vite + Tailwind v4 frontend
├── crates/
│   ├── beacon-core/       # Config, errors, DB models, SQLx pool & migrations
│   └── beacon-server/     # Axum HTTP/WS server, scheduler, monitors, notifications
├── docker/                # Multi-stage Dockerfile & docker-compose.yml
├── Cargo.toml             # Cargo workspace root
└── package.json           # npm workspace root
```

## Quick Start (Docker)

```bash
docker compose -f docker/docker-compose.yml up -d --build
```

Beacon will be available at `http://localhost:3001` with persistent SQLite storage in the `beacon_data` Docker volume (`/app/data`).

## Local Development

### Prerequisites

- **Rust** (stable toolchain)
- **Node.js** 22+ & `npm`

### 1. Build the Frontend

The `beacon-server` crate embeds `apps/web/dist` at compile time, so build the frontend first:

```bash
npm install
npm run build:web
```

For frontend hot-reload during development, run `npm run dev:web` (proxies `/api`, `/ws`, and `/metrics` to `http://localhost:3001`).

### 2. Run the Backend

```bash
cargo run --release -p beacon-server
```

Beacon listens on `http://0.0.0.0:3001` by default.

## Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `BEACON_HOST` | `0.0.0.0` | Bind address |
| `BEACON_PORT` | `3001` | HTTP & WebSocket port |
| `BEACON_DATA_DIR` | `./data` | Directory for `beacon.db` and `.jwt_secret` |
| `DATABASE_URL` | `sqlite://<data_dir>/beacon.db?mode=rwc` | Custom SQLite connection string |
| `BEACON_JWT_SECRET` | Auto-generated in `<data_dir>/.jwt_secret` | JWT signing secret |
| `RUST_LOG` | `beacon=info,tower_http=info` | Tracing log filter |

## Key Endpoints

- `GET /` — Embedded React Dashboard & Public Status Pages (`/status/:slug`)
- `GET /ws` — Real-time WebSocket stream
- `GET /metrics` — Prometheus metrics (`monitor_status`, `monitor_response_time`, `monitor_uptime_ratio`)
- `GET | POST /api/push/:token` — Passive push monitor heartbeat (`?status=up|down&msg=OK&ping=12`)
- `GET /api/info` — Instance & version metadata
- `POST /api/auth/setup` & `POST /api/auth/login` — Initial setup & authentication
- `GET | POST /api/monitors` — Manage monitors
- `GET | POST /api/notifications` — Manage notification providers
- `GET | POST /api/status-pages` — Manage public status pages & incidents

## Branching Workflow

This repository uses a 3-stage branch workflow:

- `development` — Active development & integration
- `staging` — Pre-release testing & QA
- `production` — Stable production releases

## Full-Parity Roadmap

- **Phase 2**: Additional monitor types (Docker container, gRPC, MQTT, PostgreSQL, MySQL, Redis, MongoDB, Steam/GameDig), TLS certificate & domain expiry alerts
- **Phase 3**: Additional notification providers (SMTP/Email, Pushover, PagerDuty, Opsgenie, Matrix, Microsoft Teams) & custom alert templates
- **Phase 4**: 2FA (TOTP), API Keys UI, SVG status badges (`/api/badge/:id/*`), proxy support, and minutely/hourly/daily aggregated statistics