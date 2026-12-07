use laravel::db::{self, seeder};
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    db::transaction(async |_| {
        db::query!("INSERT INTO roles VALUES ('admin'),('author'),('audience') ON CONFLICT DO NOTHING")
            .insert()
            .await?;
        if laravel::config().app.env.is_local() || laravel::config().app.env.as_str() == "testing" {
            demo().await?;
        }
        Ok(())
    })
    .await
}

async fn demo() -> laravel::Result<()> {
    db::query!("SELECT name FROM roles WHERE name='admin' FOR UPDATE")
        .scalar::<String>()
        .await?;
    for (username, name, role, password) in [
        ("admin", "System Administrator", "admin", "ChangeMe_Admin_2026!"),
        ("ethan", "Ethan Developer", "author", "ChangeMe_Author_2026!"),
        ("sarah", "Sarah Writer", "author", "ChangeMe_Author_2026!"),
        ("michael", "Michael Tech", "author", "ChangeMe_Author_2026!"),
        ("alice", "Alice Reader", "audience", "ChangeMe_Audience_2026!"),
        ("bob", "Bob Reader", "audience", "ChangeMe_Audience_2026!"),
        ("charlie", "Charlie Reader", "audience", "ChangeMe_Audience_2026!"),
        ("david", "David Reader", "audience", "ChangeMe_Audience_2026!"),
        ("emily", "Emily Reader", "audience", "ChangeMe_Audience_2026!"),
    ] {
        let email = format!("{username}@example.com");
        if db::query!("SELECT id FROM users WHERE email={email} OR username={username}")
            .scalar::<i64>()
            .await?
            .is_none()
        {
            create!(User {
                username,
                name,
                role,
                email: &email,
                password,
                email_verified_at: laravel::now()
            })
            .await?;
        }
    }
    for (slug, author, title, content) in [
        (
            "community-demo-review",
            "sarah",
            "What makes a review useful?",
            "A small change to my review routine: I now start by reading the tests. It takes a minute and usually tells me which behavior the author wants to protect.",
        ),
        (
            "community-demo-debugging",
            "ethan",
            "A debugging shortcut",
            "I added timing logs around an import this week. Most of the time was spent on one repeated query. What has helped you find a slow operation lately?",
        ),
        (
            "community-demo-postgres",
            "alice",
            "First PostgreSQL migration",
            "My first PostgreSQL migration is running locally. Next I’m writing down the setup steps so someone else can reproduce them.",
        ),
    ] {
        db::query!(
            "INSERT INTO posts(author_id,title,slug,excerpt,content,kind,visibility,status,published_at)
            SELECT id,{title},{slug},{title},{content},'update','members','published',now()
            FROM users WHERE username={author}
            ON CONFLICT (slug) DO NOTHING"
        )
        .insert()
        .await?;
    }
    db::query!("INSERT INTO categories(name,slug) VALUES
        ('Technology','technology'),('Programming','programming'),('Web Development','web-development'),('Rust','rust'),
        ('Database','database'),('Artificial Intelligence','artificial-intelligence'),('Software Engineering','software-engineering'),
        ('Tutorials','tutorials'),('Personal Development','personal-development'),('Open Source','open-source')
        ON CONFLICT DO NOTHING").insert().await?;
    db::query!("INSERT INTO tags(name,slug) VALUES
        ('Rust','rust'),('Laravel Rust','laravel-rust'),('PostgreSQL','postgresql'),('Backend','backend'),('Frontend','frontend'),
        ('API','api'),('Programming','programming'),('Web Development','web-development'),('Performance','performance'),('Open Source','open-source')
        ON CONFLICT DO NOTHING").insert().await?;
    for (slug, title, excerpt, body, username, category, tag, status) in [
        (
            "the-quiet-case-for-boring-software",
            "The quiet case for boring software",
            "What we gained by choosing tools the whole team could debug.",
            "## Start with the failure modes\n\nOur most expensive incidents began with ordinary dependencies behaving in surprising ways. For the next project, we listed what happens when our database is slow, a worker retries, or a deploy stops halfway.\n\nThe list changed the architecture. One PostgreSQL transaction could replace two messages and a reconciliation job. The less novel design also made the on-call runbook shorter.",
            "ethan",
            "software-engineering",
            "backend",
            "published",
        ),
        (
            "rows-that-tell-a-story",
            "Rows that tell a story",
            "Design an audit trail you can actually use during an incident.",
            "## Write down the decision\n\nAn audit trail should answer who acted, what changed, and why. Save the original state and the new state in the same transaction as the change.\n\n> An audit entry is only useful if an investigator can connect it to the original decision.\n\nUse a stable record identifier and a human-readable reason.",
            "sarah",
            "database",
            "postgresql",
            "published",
        ),
        (
            "rust-errors-that-travel-well",
            "Rust errors that travel well",
            "Give callers the information they need to recover.",
            "## Separate causes from responses\n\nAn error can carry rich debugging context while exposing a short message at the HTTP boundary. Use application errors for mistakes callers can correct. Keep infrastructure details in structured logs.\n\nThen test the public response and check that it contains enough information to take the next step.",
            "michael",
            "rust",
            "rust",
            "published",
        ),
        (
            "editorial-interfaces-for-readers",
            "Editorial interfaces for readers",
            "Good reading experiences start with predictable type, spacing, and focus.",
            "## Measure the text first\n\nDesign the long-form view before the card grid. Body copy benefits from a stable measure, comfortable line spacing, and clear heading hierarchy.\n\nA keyboard pass catches small mistakes quickly. Tab from the navigation to the article, then through the discussion and back to related links.",
            "sarah",
            "web-development",
            "frontend",
            "published",
        ),
        (
            "postgres-indexes-in-practice",
            "PostgreSQL indexes in practice",
            "A small playbook for indexing a growing application.",
            "## Find the queries you actually run\n\nStart with the feed and the most common admin listing. Read their query plans with representative data. An index on the right columns in the right order can remove a sort and avoid scanning most of a table.\n\nReview existing indexes before adding a new one. Every new index costs writes.",
            "ethan",
            "database",
            "postgresql",
            "published",
        ),
        (
            "designing-idempotent-workers",
            "Designing idempotent workers",
            "Make retries a normal part of the workflow.",
            "## Start with duplicate delivery\n\nAssume the same message can arrive twice. Let a unique constraint guard the side effect, and keep the marker and the write in the same transaction. Then practice killing a worker just before acknowledgement.",
            "michael",
            "programming",
            "backend",
            "published",
        ),
        (
            "planning-a-rust-service",
            "Planning a Rust service",
            "Notes on setting boundaries early in a new service.",
            "## Draft notes\n\nBegin with one end-to-end path. Decide what needs a typed boundary and what can remain a simple function. Review the first change with someone who has to operate the service.",
            "ethan",
            "rust",
            "rust",
            "draft",
        ),
        (
            "the-review-checklist",
            "The review checklist",
            "A compact checklist for practical editorial reviews.",
            "## Review questions\n\nDoes the article make a claim the reader can verify? Are code examples complete enough to run? Can a reader skip the introduction and still find the steps they need?",
            "sarah",
            "tutorials",
            "web-development",
            "pending_review",
        ),
        (
            "small-fast-api",
            "A smaller, faster API",
            "Measure the response shape before tuning the transport.",
            "## Timing the full request\n\nRecord time spent in application code and database calls separately. Measure serialization and response size before choosing where to optimize.",
            "michael",
            "technology",
            "api",
            "approved",
        ),
        (
            "learning-in-public",
            "Learning in public",
            "A first pass at making project notes useful to others.",
            "## Capture context\n\nWrite down what you expected to happen and what happened instead. Include the constraints that shaped the trade-off. A future reader may be solving a different problem.",
            "sarah",
            "personal-development",
            "open-source",
            "rejected",
        ),
    ] {
        db::query!("INSERT INTO posts(author_id,category_id,title,slug,excerpt,content,status,published_at,moderation_reason,moderated_at)
            SELECT u.id,c.id,{title},{slug},{excerpt},{body},{status},
                CASE WHEN {status}='published' THEN now()-interval '3 days' END,
                CASE WHEN {status}='rejected' THEN 'Please add a concrete example.' WHEN {status}='approved' THEN 'Ready to publish.' END,
                CASE WHEN {status} IN ('rejected','approved') THEN now() END
            FROM users u JOIN categories c ON c.slug={category} WHERE u.username={username} AND u.role='author'
            ON CONFLICT(slug) DO NOTHING").insert().await?;
        db::query!(
            "INSERT INTO post_tags SELECT p.id,t.id FROM posts p CROSS JOIN tags t WHERE p.slug={slug} AND t.slug={tag}
            ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    db::query!("WITH demo AS (
        SELECT p.id post_id,u.id user_id FROM posts p CROSS JOIN users u
        WHERE p.slug IN ('the-quiet-case-for-boring-software','rows-that-tell-a-story') AND p.status='published'
          AND u.email IN ('alice@example.com','bob@example.com','charlie@example.com')
    ), liked AS (INSERT INTO post_likes(post_id,user_id) SELECT * FROM demo ON CONFLICT DO NOTHING),
    reacted AS (INSERT INTO post_reactions(post_id,user_id,reaction) SELECT post_id,user_id,'love' FROM demo ON CONFLICT DO NOTHING),
    saved AS (INSERT INTO bookmarks(post_id,user_id) SELECT * FROM demo ON CONFLICT DO NOTHING)
    INSERT INTO post_views(post_id,user_id) SELECT * FROM demo ON CONFLICT DO NOTHING").insert().await?;
    db::query!("INSERT INTO comments(post_id,user_id,content)
        SELECT p.id,u.id,'The failure-mode checklist is going into our next planning session.'
        FROM posts p CROSS JOIN users u WHERE p.slug='the-quiet-case-for-boring-software' AND p.status='published' AND u.email='alice@example.com'
        AND NOT EXISTS (SELECT 1 FROM comments c WHERE c.post_id=p.id AND c.user_id=u.id AND c.parent_id IS NULL)").insert().await?;
    db::query!(
        "INSERT INTO comments(post_id,user_id,parent_id,content)
        SELECT c.post_id,p.author_id,c.id,'Start with the one dependency you would least like to lose on a Friday.'
        FROM comments c JOIN posts p ON p.id=c.post_id WHERE p.slug='the-quiet-case-for-boring-software'
        AND p.status='published' AND c.content='The failure-mode checklist is going into our next planning session.'
        AND NOT EXISTS (SELECT 1 FROM comments r WHERE r.parent_id=c.id AND r.user_id=p.author_id)"
    )
    .insert()
    .await?;
    Ok(())
}
