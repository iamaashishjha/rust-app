# Folio architecture and audit

## Findings and disposition

| Severity | Finding | Disposition |
| --- | --- | --- |
| High | npm reported vulnerable MCP server versions in the starter WebGPU dependency tree. The application does not expose an MCP server, but the affected packages were installed with production dependencies. | Applied a scoped override for the patched MCP server release and reran the full and production npm audits. |
| High | The existing visibility rule checked publication status alone. Extending it to community updates without an audience check would expose private posts through the direct article, image, and engagement endpoints. | Added one PostgreSQL audience rule and enforced it on listing, detail, related items, history, bookmarks, images, and engagement. Tested guest access, cross-account access, and block transitions. |
| Medium | The starter broadcast channel granted access without a resource-level check. | Removed the unused channel registration. The real-time broadcast stack is unchanged. |
| Medium | The large publishing handlers combine routing, PostgreSQL projections, state transitions, uploads, and notification writes. | Introduced a community feature module with separate feed, post, relationship, and media boundaries. Reused editorial engagement and a shared raster decoder. The existing editorial handlers still merit further decomposition. |
| Medium | The editorial feed uses offset pagination and per-row counts. Applying that shape to an active community feed would increase count and scan costs. | The community feed seeks by post ID, limits to 21 candidates before computing counts, and delivers 20 visible records plus a next cursor. The article view groups nested comments once before rendering the thread. Existing editorial URLs retain their pagination contract. |
| Medium | The Rust CI job ran Inertia feature tests without first building the page assets. | Added asset compilation before the Rust tests. |
| Low | The workspace shipped a pass-through middleware and unused direct Rust dependencies. | Removed the middleware and the direct `tokio` and `thiserror` declarations. Framework dependencies can still use those crates. |
| Low | Local PostgreSQL and operational health checks required manual configuration. | Added a loopback-bound Compose database and an unauthenticated process liveness endpoint at `/healthz`. |

No critical issue was identified in this review. This is a source and functionality audit of the application, migrations, dependency manifests, configuration templates, and local deployment setup. The review did not inspect production infrastructure or credentials.

## Application boundaries

```text
src/
  community/
    feed.rs              Community and member timeline queries, feed projection and cursor
    posts.rs             Audience validation and owner-only update lifecycle
    relationships.rs     Follow, block, and report transactions and moderation
    media.rs             Raster upload handling and profile images
  http/handlers/
    accounts.rs          Login, registration, and account settings
    publishing/          Public articles, editorial workflows, administration, shared engagement
  http/middleware/       Session account status, Inertia props, and private caching
  routes/                Route groups, access requirements, and throttling
database/
  migrations/            PostgreSQL schema and forward-only upgrades
  seeders/               Development-only demonstration records
resources/js/
  pages/Community.tsx    Member feed, composer, profiles, and moderation
  pages/Publishing.tsx   Editorial experience and shared article discussion
  components/            Common shell, icons, Markdown, and emoji reactions
tests/
  community.rs           Community authorization, media, and moderation
  publishing.rs          Accounts, engagement, and editorial workflow regression coverage
```

Laravel's authenticated session guard and active-account middleware run before community handlers. Inertia forms use the same CSRF protections and redirect-based validation as the editorial workspace. Endpoint-specific input structs constrain accepted values. Audience changes and post edits require ownership. Post removal archives the record and hides its media.

The community feed service reads through a statically dispatched repository trait. Its PostgreSQL implementation assembles a page in one query. For mutations, validated inputs are passed to feature functions and the database handles the necessary atomicity. Following and blocking serialize on member rows in ID order. Following and its notification commit together. Report resolution and its audit entry share a write statement. Public article discovery and author approval continue to operate on editorial records.

### Visibility

| Audience | Who can read |
| --- | --- |
| Public | Anyone with the link |
| Members | Active signed-in members |
| Followers | The author and signed-in members who follow the author |
| Only me | The author |

A block hides the two members' posts, profiles, and profile images from each other in authenticated requests and removes follows in both directions. Public posts remain accessible to signed-out readers. Private media uses the same visibility policy as its post. Private post readership can change when a follow or audience setting changes, so signed-in responses are marked private and non-cacheable. Existing notification text and aggregate reaction counts are retained. Community reports carry a reporter, subject, reason, and review status. Administrators can resolve or dismiss reports with a reason logged for audit.

### Community endpoints

Community endpoints use authenticated web sessions. Send form writes with the Inertia client or the framework CSRF token. Success redirects to an application page. Validation returns field errors, and inaccessible records return `404`.

| Method and path | Input or behavior |
| --- | --- |
| `GET /community` | Accepts `q`, `following=true`, and `before`. |
| `GET /community/members/{username}` | Member profile and visible timeline. Accepts `q` and `before`. |
| `POST /community/posts` | Creates an update from `content`, `visibility`, and optional multipart `image`. An update needs text, a photo, or both. |
| `GET /community/posts/{id}/edit` | Owner-only editor. |
| `POST /community/posts/{id}` | Owner-only update using the composer fields. The request may replace the image. |
| `DELETE /community/posts/{id}` | Owner-only archive operation. |
| `POST /community/members/{username}/relationship` | Accepts `action` of `follow`, `unfollow`, `block`, `unblock`, or `report`. Reports require `reason`. |
| `GET /community/profile-images/{id}/{slot}` | Serves the member's `avatar` or `cover` to an eligible signed-in viewer. |
| `POST /community/profile-images/{slot}` | Replaces the current member's avatar or cover with a multipart `image`. |
| `GET /admin/member-reports` | Requires an administrator. Uses `before` as the report list offset. |
| `POST /admin/member-reports/{reporter}/{subject}` | Requires an administrator, a `status` of `resolved` or `dismissed`, and a `reason`. |

Public community updates can be opened at `/posts/{slug}`. The existing article engagement and nested discussion endpoints use the same visibility rule for these updates.

### Database and performance

The migration adds `kind` and `visibility` to the existing post table with defaults that preserve published articles. It adds `follows`, `blocks`, `member_reports`, and `profile_images`, with foreign keys, self-relationship checks, unique per-pair relationships, and indexes for the timeline and moderation queries. It does not delete, rename, or reset existing tables. Run the normal migration command before serving traffic with the new binary.

Media responses send raster images with an explicit content type and `nosniff`. Uploads validate a 2 MiB limit and a raster type. Feed and profile payloads carry flags and identifiers, so binaries are loaded only from the image endpoints. PostgreSQL search uses bounded input and case-insensitive substring matching. No throughput or latency benchmark was recorded.

## Files changed for this revamp

- Added `compose.yaml`, this document, `database/migrations/2026_12_07_000003_add_community.rs`, and `database/migrations/community.sql`.
- Added five files under `src/community/`, `resources/js/pages/Community.tsx`, and `tests/community.rs`.
- Updated `.env.example`, `.github/workflows/ci.yml`, both dependency manifests and lockfiles, `README.md`, and `database/seeders/mod.rs`.
- Updated `src/app.rs`, `src/lib.rs`, `src/routes/{web,channels}.rs`, `src/http/middleware/mod.rs`, and the editorial `admin.rs`, `engagement.rs`, and `posts.rs` handlers.
- Updated `resources/css/app.css`, `resources/js/components/Journal.tsx`, `resources/js/pages/Publishing.tsx`, and `tests/{api,publishing}.rs`.
- Removed the sample channel registration, pass-through middleware, and unused direct dependency declarations. Retained existing source files and application data.

## Operational considerations and next steps

- Profile and post images are bounded but stored in PostgreSQL. If upload volume grows, evaluate a private object store and derived image sizes with the same authorization checks.
- At larger scale, benchmark search and the feed with production-like row distributions. Add trigram or full-text indexes if scans exceed the latency budget.
- Member reports support manual resolution. Post and comment reports continue to use the editorial report workbench. Add scoped evidence access and retention rules before broadening moderator access to private content.
- Community uses one-way following. Mutual friend requests, direct messaging, and live notification delivery remain future features.
- The legacy editorial and administrative projections still use JSON values, and article comments retain their existing 200-entry cap. Typed projections and paginated comment threads are natural next refactors.
- The repository uses native Rust and Vite deployment, with Compose for the local database only. Configure HTTPS and secure HTTP-only cookies, backups, queue supervision, log collection, and a scheduler in production. Use `/healthz` for process liveness and check database readiness separately.
- Cargo advisory coverage requires a Rust advisory scanner such as `cargo-audit`. It was unavailable in the verification environment.

## Verification evidence

- Applied the forward migration to an existing isolated PostgreSQL 18 database and reseeded the demonstration records. No database reset was run.
- Passed 16 PostgreSQL HTTP feature tests, Rust formatting, all-target checks, and Clippy with warnings treated as errors. The optimized Rust build also passed.
- Passed frontend typechecking, formatting and linting, and the client and SSR builds. HTTP smoke checks exercised eight server-rendered screens across guest, member, and moderator sessions. The browser preview host was unavailable, so browser interactions and viewport rendering were not directly tested.
- Both the full and production-only npm audits reported zero findings after the override. The SSR build emits a sourcemap warning from the existing Inertia Vite plugin. The build completed.
- Docker Compose configuration validation passed. Verification used the isolated PostgreSQL instance rather than starting a Compose container or using a production database.
