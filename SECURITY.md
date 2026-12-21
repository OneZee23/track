# Security Policy

## Supported Versions

| Version | Supported |
| --- | --- |
| `0.3.x` | Yes |
| `< 0.3.0` | No |

## Security Model

- **Local-first by default**: `Track.app` and `trk serve` bind to `127.0.0.1` by default and store data locally in SQLite (WAL mode).
- **Non-loopback protection**: Binding to a non-loopback address (such as `0.0.0.0`) refuses to start unless `TRK_TOKEN` (`--token`) is set or `--allow-insecure-no-auth` is explicitly passed.
- **Origin enforcement**: Browser requests with a cross-origin `Origin` header not matching the request `Host` are rejected (`403 Forbidden`) across both `/api/*` and `/mcp`.
- **Authentication**: When `TRK_TOKEN` is configured, API and `/mcp` endpoints require `Authorization: Bearer <token>` or the `HttpOnly`, `SameSite=Lax` session cookie set by `POST /api/auth/login` (with `Secure` enabled behind HTTPS proxies setting `X-Forwarded-Proto: https`). Query-string token auth is disabled.
- **Self-hosting recommendation**: Always terminate TLS (Caddy, Nginx, Cloudflare Tunnel, or Tailscale) in front of `trk serve` when exposing it beyond loopback.

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Instead, report vulnerabilities privately through [GitHub Security Advisories](https://github.com/OneZee23/track/security/advisories/new). Please include:

- Track version and OS / deployment mode (macOS app, headless CLI, or Docker)
- Steps to reproduce or a minimal proof of concept
- Potential impact and suggested mitigation (if any)

We aim to acknowledge reports within 72 hours and release a fix as quickly as possible.
