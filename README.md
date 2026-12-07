# Folio

Folio is a public blog with a signed-in community and editorial workspace built with Laravel for Rust 0.2.0, PostgreSQL, Inertia 3, React, TypeScript, and Tailwind CSS.

## Start locally

Install Rust 1.99 or newer, Node 22.18 or 24.11 or newer in the supported release lines, and PostgreSQL 15 or newer. Create a local PostgreSQL database and give the application login ownership of it.

```sh
cp .env.example .env
npm ci
cargo run -- key:generate
cargo run -- migrate
cargo run -- db:seed
npm run dev
```

Set `DATABASE_URL` and `APP_URL` in `.env` before running the migration. Open `APP_URL` and sign in using the development credentials below. The development script starts the web server, queue worker, and Vite. In a second terminal, run `cargo run -- schedule:work` to publish scheduled articles automatically. The default local log mailer writes verification and password reset messages to the application logs. Keep a worker running to deliver them.

To rebuild a disposable development database, confirm that `DATABASE_URL` points to the intended local database and run `cargo run -- migrate:fresh` followed by `cargo run -- db:seed`. The fresh migration command drops application tables. For a non-destructive refresh of the demo records, rerun `cargo run -- db:seed`.

For a local PostgreSQL container, run `docker compose up -d postgres` and set `DATABASE_URL=postgres://postgres:folio-local@127.0.0.1:5432/laravel` in `.env`. The Compose port can be changed with `POSTGRES_PORT`. Keep your existing database URL if you already have PostgreSQL.

For an existing app database, back it up and run `cargo run -- migrate` before restarting the app. The community migration is forward-only and preserves existing articles and accounts. Run `cargo run -- db:seed` on your local demo database to add sample community posts. Open `/community` after signing in, or use the Community link in the sidebar.

## Development demo accounts

The default seeder creates sample accounts and content with `APP_ENV=local` or `APP_ENV=testing`. It preserves existing account passwords and roles on repeat runs. The emails and passwords below are for local development.

| Role | Accounts | Password |
| --- | --- | --- |
| Admin | `admin@example.com` | `ChangeMe_Admin_2026!` |
| Author | `ethan@example.com`, `sarah@example.com`, `michael@example.com` | `ChangeMe_Author_2026!` |
| Audience | `alice@example.com`, `bob@example.com`, `charlie@example.com`, `david@example.com`, `emily@example.com` | `ChangeMe_Audience_2026!` |

The demo includes three community posts and ten articles across five editorial statuses, ten categories, ten tags, and examples of likes, reactions, nested discussion, bookmarks, and views.

## Application structure

- `src/routes/web.rs` registers the publishing, account, and session-authenticated utility endpoints. `active_account` verifies current account status on protected requests.
- `src/http/handlers/accounts.rs` uses the framework session guard, password broker, verification mailer, and typed input validation.
- `src/http/handlers/publishing/` contains article workflow and feed queries, engagement and notifications, and administration. Ownership checks and state transitions run on the server. Explicitly locked transactions protect reviews, schedule changes, and role changes.
- `src/console/` registers the publishing scheduler and first-administrator command.
- `database/migrations/` contains the forward-only PostgreSQL migrations. `database/seeders/` populates the local demonstration.
- `resources/js/pages/` contains the React/Inertia pages. Markdown renders to React elements with an HTTP(S) and relative URL allow-list. The editor keeps draft fields in tab-scoped browser storage until a successful save.

See the [architecture and audit notes](docs/architecture-audit.md) for the privacy rules, findings, schema changes, and file inventory.

### Schema

| Tables | Purpose |
| --- | --- |
| `users`, `roles`, `sessions` | A user has one role and one account status. Case-insensitive indexes guard username and email. The framework manages the session table. |
| `posts`, `categories`, `tags`, `post_tags` | Posts retain author ownership, editorial status, review metadata, UTC scheduling, SEO fields, and optional raster images. Tags use a join table. |
| `post_likes`, `post_reactions`, `bookmarks`, `post_shares`, `post_views` | Unique user and article pairs prevent duplicates. Views count unique readers and separately retain the latest reading time. |
| `comments`, `reports` | Replies and comment reports use composite foreign keys so their target belongs to the same article. Comment deletion preserves the reply thread with a tombstone. |
| `follows`, `blocks`, `member_reports`, `profile_images` | Community relationships, reports, avatars, and cover photos. |
| `favorite_authors`, `notifications` | Favorites inform the personalized feed. Notifications track review decisions, publication, and discussion replies. |
| `audit_logs`, `post_workflow_history` | Record administrative actions and editorial transitions, including actors, reasons, timestamps, and state changes. |
| Framework cache and queue tables | Support shared throttling, password-reset tokens, and queued mail. |

### Permissions

| Capability | Audience | Author | Admin |
| --- | --- | --- | --- |
| Read published content, profile, favorites, engagement, and notifications | Yes | Yes | Yes |
| Edit, preview, or delete drafts | | Own articles | |
| Submit, publish approved work, schedule, unpublish, archive, and view analytics | | Own articles | |
| Review submissions, preview any article, disable, restore, and delete articles | | | Yes |
| Manage users, roles, comments, reports, categories, and tags | | | Yes |
| View administrative analytics and audit history | | | Yes |

Registration grants the Audience role. Administrative actions require a reason. Administrators cannot change their own role or account status through the user management endpoint. The publishing workflow uses named actions and records moderation separately from author edits.

### Routes

Run `cargo run -- route:list` for methods and the complete list.

- Authentication and recovery under `/login`, `/register`, `/logout`, `/forgot-password`, `/reset-password`, and `/verify-email`.
- Shared pages under `/dashboard`, `/profile`, `/settings`, and `/notifications`.
- Admin pages under `/admin`, `/admin/users`, `/admin/authors`, `/admin/audience`, `/admin/posts`, `/admin/posts/pending`, `/admin/comments`, `/admin/reports`, `/admin/categories`, `/admin/tags`, and `/admin/audit-logs`.
- Author pages under `/author`, `/author/posts`, `/author/posts/create`, `/author/posts/{id}/edit`, `/author/posts/{id}/preview`, `/author/submissions`, `/author/analytics`, and `/author/comments`.
- Public reading pages at `/`, `/blog`, `/blog/categories`, `/blog/tags`, `/authors/{username}`, and `/posts/{slug}`. Sign in to participate in discussions and add reactions or bookmarks.
- Community feed and members under `/community` and `/community/members/{username}`. Administrators can review member reports at `/admin/member-reports`.
- Signed-in reading pages under `/audience`, `/audience/feed`, `/audience/categories`, `/audience/tags`, `/audience/bookmarks`, and `/audience/history`.

## Verification

```sh
cargo fmt --check
cargo clippy --all-targets
cargo test
npm run types:check
npm run check
npm run build
```

Tests read `.env.testing` or `.env`. Use a disposable PostgreSQL instance with a login allowed to create the isolated test databases. Build the frontend before running HTTP tests in an environment without a Vite dev server.

## Production

Set `APP_ENV=production`, disable debug mode, set the HTTPS URL and a generated encryption key, enable secure cookies, and use PostgreSQL with backups. Use `/healthz` for process liveness. Configure a real mail transport and a shared cache and session backend. Serve authenticated resources with the application and keep database-backed featured images within the 2 MiB upload limit.

Build assets with `npm run build` and compile with `cargo build --release`. Apply migrations using `target/release/rust-app migrate --force` and supervise the web server and `queue:work`. Run `schedule:run` every minute or supervise `schedule:work`. Configured publication times use UTC.

To initialize the first administrator, have the operator register an account and verify the email address. From the deployment host, run `target/release/rust-app publishing:first-admin operator@example.com`. The command requires an active, verified target and an installation with zero active administrators, and records the promotion in the audit log. Production gets the built-in roles from the migration.
