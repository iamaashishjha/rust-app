# Folio social redesign

Chrome ran the application against an isolated PostgreSQL demo database. The baseline and light feed captures use the same seeded reader account. The composer, profile, discussion, and dark-mode captures use content and a cover uploaded through the app during verification.

| Screen | Before | After |
| --- | --- | --- |
| Signed-in home at 1440 × 900 | [Community workspace](social-screenshots/before-community-1440.png) | [Social news feed](social-screenshots/after-feed-1440x900.png) |
| Articles at 1440 × 900 | [Editorial listings](social-screenshots/before-articles-1440.png) | [Social cards](social-screenshots/after-articles-1440.png) |

## Responsive feed

| Viewport | Screenshot | Observed layout |
| --- | --- | --- |
| 1920 × 1080 | [Desktop](social-screenshots/after-feed-1920x1080.png) | Three columns, 672 px feed |
| 1440 × 900 | [Desktop](social-screenshots/after-feed-1440x900.png) | Three columns, 672 px feed |
| 1280 × 800 | [Laptop](social-screenshots/after-feed-1280x800.png) | Three columns, 672 px feed |
| 768 × 1024 | [Tablet](social-screenshots/after-feed-768x1024.png) | Compact left rail, hidden right rail, 658 px feed |
| 390 × 844 | [Mobile](social-screenshots/after-feed-390x844.png) | Single column with bottom navigation |

The composer was first in the signed-in feed at every size. Browser assertions checked the mixed article feed, the expected sidebars and navigation, horizontal document overflow, and visible card actions fitting inside the feed.

## Interaction captures

- [Composer with selected photo](social-screenshots/composer-with-photo-1440.png)
- [Member profile with uploaded cover](social-screenshots/profile-1440.png)
- [Dark news feed](social-screenshots/dark-feed-1440.png)
- [Inline comment and nested reply](social-screenshots/inline-comments-1440.png)

## Implementation and verification

- Added reusable navigation, avatars, account and notification menus, search, theme controls, and loading states in `resources/js/components/SocialLayout.tsx`.
- Added reusable social cards, reaction controls, sharing, and inline discussions in `resources/js/components/SocialPostCard.tsx`.
- Reworked the community composer, profile tabs, member suggestions, and sidebars in `resources/js/pages/Community.tsx`. Updated `Publishing.tsx` to use the same cards for article browsing and saved posts while retaining the dedicated long-form reader and editorial workspaces.
- Updated `Interface.tsx`, `Journal.tsx`, `resources/css/app.css`, `resources/css/social.css`, and `resources/views/app.html` for the blue palette, icon navigation, compact spacing, and system typography.
- Extended the PostgreSQL projections in `src/community/feed.rs` and `src/http/handlers/publishing/posts.rs` for mixed cards and sidebar data. Added the visibility-checked discussion read in `engagement.rs`. Updated `publishing/mod.rs` and `src/routes/web.rs` so signed-in readers land in the community. Guest access to the public blog remains available.
- Added regression coverage in `tests/community.rs` and updated the signed-in destination assertion in `tests/welcome.rs`. No schema migration was needed.
- Verified while signed in through Chrome using actual forms and file uploads. The browser exercise published a photo, posted a comment and reply, uploaded a profile cover, opened profile tabs, and confirmed that dark mode persists across reloads.

The supplied attachment contained the written brief. The comparison uses Folio’s actual before screenshots and the brief’s layout criteria.
