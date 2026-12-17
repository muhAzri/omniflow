# Omniflow

A fullstack [Dioxus](https://dioxuslabs.com) 0.7 app: one codebase for web,
Android, iOS, Windows, macOS and Linux, with a Rust (Axum) backend in the same
project.

## Features

- **Accounts** (`identity` module): register, sign in and sign out. Passwords are
  hashed with Argon2 and sessions are kept in an `HttpOnly` cookie.
- **Workflows** (`workflow` module): create flows of up to 50 steps and complete
  them in order. A flow is *draft*, *active* or *completed*, and optimistic
  locking prevents concurrent edits from overwriting each other.

The user interface and error messages are currently in Indonesian.

## Quick start

You need Rust stable from [rustup](https://rustup.rs).

```sh
make setup    # add the wasm target and install dioxus-cli 0.7.10
make env      # create .env from .env.example
make web      # web app + server at http://127.0.0.1:8080
```

No database is required: without `DATABASE_URL`, data is kept in memory and is
lost when the server stops.

Run `make` to list all available commands.

## Configuration

`.env` is read from the working directory or one of its parents.

| Variable | When | Description |
| --- | --- | --- |
| `DATABASE_URL` | Server runtime | PostgreSQL connection string. Unset means in-memory storage. |
| `COOKIE_SECURE` | Server runtime | `false` allows the session cookie over plain HTTP. If unset, it is secure in release builds only. |
| `OMNIFLOW_SERVER_URL` | Client build time | Server address baked into desktop and mobile apps. Defaults to `http://127.0.0.1:8080`. |

### PostgreSQL

With Docker installed:

```sh
make db-up    # start PostgreSQL 17
```

Then uncomment `DATABASE_URL` in `.env`. Migrations run automatically when the
server starts.

`make db-shell` opens `psql`, `make db-logs` follows the logs, and `make db-down`
stops the database while keeping its data.

## Platforms

Each development command also starts the server, with hot reload.

| Target | Develop | Build |
| --- | --- | --- |
| Web | `make web` | `make build-web` |
| Desktop (macOS, Windows, Linux) | `make desktop` | `make build-desktop` |
| iOS simulator (macOS only) | `make ios` | `make build-ios` |
| Android | `make android` | `make build-android` |

Add `RELEASE=1` to a build command for a release build. Desktop apps must be
built on the operating system they target. To use another web port, run
`make web PORT=3000`.

Without `make`, run `dx serve --platform <web|desktop|ios|android>` from
`apps/omniflow`.

### Extra toolchains

Run `make setup-mobile` to add the Rust targets for Android and the iOS
simulator. You also need:

- **Android:** the Android SDK and NDK. The Makefile looks in the default
  location; override it with `ANDROID_HOME` and `ANDROID_NDK_HOME`.
- **iOS:** Xcode.
- **Linux desktop:** WebKitGTK and related packages (see
  [ci.yml](.github/workflows/ci.yml)).

### Pointing native apps at a server

```sh
make build-android RELEASE=1 SERVER_URL=https://api.example.com
```

On an Android device or emulator using a local server, run `make adb-reverse` so
that the app can reach it.

## Architecture

Omniflow is a modular monolith. Each module follows Clean/Hexagonal Architecture
with a domain-driven design model.

```
apps/omniflow          entry point and composition root (picks the adapters)
crates/
  ui/                  Dioxus components shared by all platforms
  api/                 inbound adapter: server functions, sessions, error mapping
  contracts/           DTOs shared by client and server
  shared/kernel/       UserId, RuleViolation, Clock
  modules/<name>/
    domain/            pure business rules, no I/O
    application/       use cases and ports (traits)
    infrastructure/    outbound adapters: in-memory, PostgreSQL, Argon2
```

Dependencies point inwards: `ui → api → application → domain` and
`infrastructure → application`. Each layer is its own crate, so a dependency has
to be declared in `Cargo.toml` before code can cross a boundary.

Module rules:

- Modules do not depend on each other. Only `shared/kernel` is shared between
  them.
- Table names are prefixed with the module name, with no cross-module foreign
  keys.
- Domain types are mapped to DTOs in `api` and never sent to the client.

### Adding a module

1. Create `crates/modules/<name>/{domain,application,infrastructure}`.
2. Register the crates in the root `Cargo.toml`.
3. Add DTOs to `contracts`, server functions to `api` and pages to `ui`.
4. Wire up the service in
   [bootstrap.rs](apps/omniflow/src/bootstrap.rs).

### Swapping a database or provider

Implement the port (the traits in the module's `application` crate) and plug the
adapter into `bootstrap.rs`. The domain and use cases stay unchanged.

## Testing and code quality

The domain and use case tests need no database or server:

```sh
make test
```

| Command | What it does |
| --- | --- |
| `make fmt` | Format the code |
| `make lint` | Run Clippy on the server code |
| `make check` | Type-check the server, web and desktop builds |
| `make ci` | Check formatting, lint, test and type-check |

GitHub Actions runs the tests, then builds all six platforms.

## Known limitations

- Desktop and mobile apps keep the session in memory only, so users have to sign
  in again after closing the app. Secure per-platform storage is still needed.
- Sign-in and registration are not rate limited.
- Expired sessions are only deleted when they are used again.
- The flow list is not paginated.
