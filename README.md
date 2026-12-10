# Uptime Monitor

[![CI](https://github.com/webplusmultimedia/uptime-monitor/actions/workflows/ci.yml/badge.svg)](https://github.com/webplusmultimedia/uptime-monitor/actions/workflows/ci.yml)

A self-hosted uptime monitor for your websites. It checks each site every 1, 5 or 15 minutes. When a site goes down, you get an email, and you get another one when it comes back.

It is built with [Laravel for Rust](https://laravel.com/rust/docs) and ships as a single binary backed by SQLite. The interface is in French.

## Features

- **HTTP checks** every 1, 5 or 15 minutes, with a 10-second timeout.
- **Up or down:** a site is up when it answers with any 2xx or 3xx code, after following redirects. You can also require one exact status code instead.
- **No false alarms:** a site is marked down only after 2 failed checks in a row.
- **Email alerts** when a site goes down and when it recovers. Each outage is kept as an incident, with its cause.
- **Monitor page:** hourly availability bars for the last 24 hours, uptime over 7 and 30 days, plus a 24-hour response-time chart.
- **Live updates:** pages refresh after each check, without reloading.
- **Pause and resume** a monitor at any time.
- **Accounts** with email verification and password reset. Set `REGISTRATION_OPEN=false` to close sign-ups once your own account exists.
- **No internal addresses:** a monitor cannot target `localhost`, private networks or cloud metadata endpoints. Hosts that resolve to one, and redirects to one, are refused too.
- **History:** checks are kept for 30 days.

## Stack

- Laravel for Rust 0.2: web server, queue, scheduler and Reverb WebSockets.
- Inertia, React, TypeScript and Tailwind CSS, with charts by Recharts.
- SQLite for the data, sessions, cache and queue. No other database server is needed.

## Requirements

- Rust 1.99 or newer
- Node.js 22.18+ or 24.11+

## Local setup

```bash
cp .env.example .env
cargo run -- key:generate
npm install
cargo run -- migrate
```

For live updates, set these in `.env`, using a random value for each Reverb key (for example from `openssl rand -hex 16`):

```dotenv
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=...
REVERB_APP_KEY=...
REVERB_APP_SECRET=...
```

Then start everything:

```bash
npm run dev
```

This runs the web server on http://localhost:8000, together with the queue worker, the scheduler, Reverb and Vite.

With the default `MAIL_MAILER=log`, emails are written to the server output instead of being sent. That is where you will find the link to verify your account.

## Commands

| Command | What it does |
| --- | --- |
| `cargo test` | Run the tests |
| `cargo clippy --all-targets` | Lint the Rust code |
| `cargo fmt` | Format the Rust code |
| `npm run types:check` | Typecheck the frontend |
| `npm run check` | Lint and format the frontend |
| `npm run build` | Build the frontend assets |

## Deployment

On every push to `main`, the [Release workflow](.github/workflows/release.yml) builds the binary in a Debian 12 container, builds the frontend assets, and publishes both as a GitHub release. The latest build is always at:

```
https://github.com/webplusmultimedia/uptime-monitor/releases/latest/download/uptime-monitor.tar.gz
```

The workflow needs two repository variables, set under *Settings → Secrets and variables → Actions → Variables*. Both end up in the browser code, so they are not secrets:

- `DOMAIN`: the public hostname, without `https://`, for example `uptime.example.com`
- `REVERB_APP_KEY`: the same value as `REVERB_APP_KEY` in the server's `.env`

On the server, the same binary runs as four processes:

| Command | Role |
| --- | --- |
| `uptime-monitor` | the website |
| `uptime-monitor queue:work --concurrency=8` | runs the checks and sends the emails |
| `uptime-monitor reverb:start` | live updates over WebSockets |
| `uptime-monitor schedule:run` | run it every minute: it queues the checks that are due |

Put a reverse proxy such as nginx in front. It forwards `/app/` and `/apps/` to Reverb and everything else to the website. After each update, run `uptime-monitor migrate --force`.

Templates for all of this are in the `deploy/` folder:

- `deploy/server/`: systemd units
- `deploy/nginx.conf`: the nginx snippet
- `deploy/env.production.example`: the production `.env`

## License

MIT. See [LICENSE.md](LICENSE.md).
