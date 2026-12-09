<div align="center" width="100%">
    <img src="./apps/web/public/icon.svg" width="128" alt="Beacon Logo" />
</div>

# Beacon

Beacon is an easy-to-use, high-performance self-hosted monitoring tool inspired by [Uptime Kuma](https://github.com/louislam/uptime-kuma), rewritten from scratch in **Rust (Axum)**, **SQLite (SQLx)**, and **React**.

<a target="_blank" href="https://github.com/smelt-labs/beacon"><img src="https://img.shields.io/github/stars/smelt-labs/beacon?style=flat" alt="GitHub Stars" /></a> <a target="_blank" href="https://github.com/smelt-labs/beacon"><img src="https://img.shields.io/github/last-commit/smelt-labs/beacon" alt="Last Commit" /></a> <a target="_blank" href="https://github.com/smelt-labs/beacon"><img src="https://img.shields.io/badge/rust-axum-orange?logo=rust" alt="Rust + Axum" /></a> <a target="_blank" href="https://github.com/smelt-labs/beacon"><img src="https://img.shields.io/badge/frontend-react%2019-61dafb?logo=react" alt="React 19" /></a> <a target="_blank" href="https://github.com/smelt-labs/beacon"><img src="https://img.shields.io/badge/license-MIT-green" alt="License MIT" /></a>

## ⭐ Features

- Monitoring uptime for **HTTP(s)** / **TCP Port** / **HTTP(s) Keyword** / **HTTP(s) JSON Query** / **WebSocket** / **Ping** / **DNS Record** / **Redis** / **SMTP** / **Docker Containers** / **Push**
- Fancy, Reactive, Fast UI/UX with real-time **WebSocket** heartbeat updates
- Notifications via **Webhook**, **Discord**, **Telegram**, **Slack**, **Mattermost**, **Microsoft Teams**, **Email (SMTP)**, **Gotify**, **ntfy**, **Pushover**, **PagerDuty**, **Opsgenie**, and **Matrix** (with custom message templates)
- Configurable check intervals (down to 5 seconds) & retry logic
- Multiple **Public Status Pages** (`/status/:slug`) with monitor groups & pinned incidents
- **SVG Status Badges** (`/api/badge/:id/status`, `/uptime`, `/ping`)
- **Prometheus Metrics** (`/metrics`)
- **TLS Certificate Info** & expiry tracking
- **Proxy Support** (HTTP / HTTPS / SOCKS5)
- **2FA (TOTP)** & **API Keys** (`bk_...`) support
- Single-binary deployment with embedded frontend (`rust-embed`) & zero-config SQLite (WAL mode)

## 🏗️ Monorepo Structure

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

## 🔧 How to Install

### 🐳 Docker Compose

```bash
git clone https://github.com/smelt-labs/beacon.git
cd beacon
docker compose -f docker/docker-compose.yml up -d --build
```

Beacon is now running on all network interfaces (e.g. `http://localhost:3001` or `http://your-ip:3001`).

> [!WARNING]
> File Systems like **NFS** (Network File System) are **NOT** supported for SQLite storage. Please map `/app/data` to a local directory or Docker volume.

### 🐳 Docker Command

```bash
docker build -f docker/Dockerfile -t beacon .
docker run -d --restart=unless-stopped -p 3001:3001 -v beacon_data:/app/data --cap-add=NET_RAW --name beacon beacon
```

If you want to limit exposure to localhost only:

```bash
docker run -d --restart=unless-stopped -p 127.0.0.1:3001:3001 -v beacon_data:/app/data --cap-add=NET_RAW --name beacon beacon
```

### 💪🏻 Non-Docker (From Source)

Requirements:

- **Rust** (stable toolchain)
- **Node.js** >= 22 & **npm**
- **Git**

```bash
git clone https://github.com/smelt-labs/beacon.git
cd beacon

# 1. Install & build the embedded React frontend
npm install
npm run build:web

# 2. Build & run the Rust server
cargo run --release -p beacon-server
```

Beacon is now running on `http://0.0.0.0:3001`.

For frontend hot-reload during development, run `npm run dev:web` (proxies `/api`, `/ws`, and `/metrics` to `http://localhost:3001`).

## ⚙️ Configuration

| Variable | Default | Description |
| --- | --- | --- |
| `BEACON_HOST` | `0.0.0.0` | Bind address |
| `BEACON_PORT` | `3001` | HTTP & WebSocket port |
| `BEACON_DATA_DIR` | `./data` | Directory for `beacon.db` and `.jwt_secret` |
| `DATABASE_URL` | `sqlite://<data_dir>/beacon.db?mode=rwc` | Custom SQLite connection string |
| `BEACON_JWT_SECRET` | Auto-generated in `<data_dir>/.jwt_secret` | JWT signing secret |
| `RUST_LOG` | `beacon=info,tower_http=info` | Tracing log filter |

## 🌿 Branching Workflow

This repository uses a 3-stage branch workflow:

- `development` — Active development & integration
- `staging` — Pre-release testing & QA
- `production` — Stable production releases

## 💡 Motivation

- Inspired by [Uptime Kuma](https://github.com/louislam/uptime-kuma), reimagined with a **Rust + Axum** backend for low memory footprint, high concurrency, and memory safety.
- Combine **SQLite (SQLx)** and **`rust-embed`** into a single self-contained binary with zero runtime dependencies.
- Modern **React 19 + TypeScript + Tailwind CSS v4** frontend with native **WebSocket** real-time updates.

If you love this project, please consider giving it a ⭐.

## 🗣️ Discussion / Ask for Help

- [GitHub Issues](https://github.com/smelt-labs/beacon/issues)

## 🤝 Contributions

### Create Pull Requests

Pull requests are always welcome! Please target the **`development`** branch for new features and bug fixes.

### Bug Reports / Feature Requests

If you want to report a bug or request a new feature, feel free to open a [new issue](https://github.com/smelt-labs/beacon/issues).