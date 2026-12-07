use super::*;
use laravel::hash::Password;
use laravel::model::create;

#[laravel::query]
pub struct AdminFilters {
    q: Option<String>,
    status: Option<String>,
    role: Option<String>,
    #[default]
    page: i64,
}

pub async fn admin_section(user: Authenticated<User>, section: &str, filters: AdminFilters) -> laravel::Result<Page> {
    role(&user, "admin")?;
    admin_list(section, filters).await
}

pub async fn admin_pending(user: Authenticated<User>, Query(filters): Query<AdminFilters>) -> laravel::Result<Page> {
    role(&user, "admin")?;
    admin_list("pending", filters).await
}

async fn admin_list(section: &str, filters: AdminFilters) -> laravel::Result<Page> {
    let offset = (filters.page.clamp(1, 10_000) - 1) * 20;
    let q: String = filters.q.as_deref().unwrap_or_default().chars().take(120).collect();
    let status = filters.status.unwrap_or_default();
    let role = filters
        .role
        .filter(|role| matches!(role.as_str(), "admin" | "author" | "audience"))
        .unwrap_or_default();
    let (title, sql) = match section {
        "users" | "authors" | "audience" => (
            "People",
            "SELECT id,name,username,email,role,status,created_at FROM users WHERE ($1='users' OR role=CASE WHEN $1='authors' THEN 'author' ELSE 'audience' END)",
        ),
        "posts" | "pending" => (
            "Articles",
            "SELECT p.id,p.title,p.slug,p.status,p.scheduled_at,p.moderation_reason,p.published_at,
                p.featured_image IS NOT NULL AS has_image,u.name AS author,u.username,category.name AS category,
                (SELECT count(*) FROM post_likes WHERE post_id=p.id) AS likes,
                (SELECT count(*) FROM post_views WHERE post_id=p.id) AS views,
                (SELECT count(*) FROM comments WHERE post_id=p.id AND status='visible') AS comment_count,
                (SELECT max(created_at) FROM post_workflow_history WHERE post_id=p.id AND action='submit') AS submitted_at
             FROM posts p JOIN users u ON u.id=p.author_id LEFT JOIN categories category ON category.id=p.category_id
             WHERE p.kind='article' AND ($1='posts' OR p.status='pending_review')",
        ),
        "comments" => (
            "Comment moderation",
            "SELECT c.id,c.content,c.status,c.created_at,u.name AS author,p.title FROM comments c JOIN users u ON u.id=c.user_id JOIN posts p ON p.id=c.post_id WHERE $1='comments'",
        ),
        "reports" => (
            "Reports",
            "SELECT r.id,r.reason,r.status,r.comment_id,r.created_at,p.title,p.slug,u.name AS reporter FROM reports r JOIN posts p ON p.id=r.post_id JOIN users u ON u.id=r.user_id WHERE $1='reports'",
        ),
        "categories" => ("Categories", "SELECT * FROM categories WHERE $1='categories'"),
        "tags" => ("Tags", "SELECT * FROM tags WHERE $1='tags'"),
        "audit-logs" => (
            "Audit log",
            "SELECT a.*,u.name AS administrator FROM audit_logs a JOIN users u ON u.id=a.admin_id WHERE $1='audit-logs'",
        ),
        _ => return Err(laravel::abort(404)),
    };
    let connection = db::default_connection()?;
    // Every source query is selected from the static allow-list above.
    let sql = format!(
        "SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]')::text FROM (
        SELECT entries.* FROM ({sql}) entries
        WHERE strpos(lower(to_jsonb(entries)::text),lower($2))>0 AND ($3='' OR to_jsonb(entries)->>'status'=$3)
            AND ($5='' OR to_jsonb(entries)->>'role'=$5)
        ORDER BY id DESC LIMIT 20 OFFSET $4
    ) r"
    );
    let rows = connection
        .query(db::sqlx::AssertSqlSafe(sql))
        .bind(section)
        .bind(q)
        .bind(status)
        .bind(offset)
        .bind(if section == "users" { role } else { String::new() })
        .scalar::<String>()
        .await?;
    Ok(page(
        title,
        "admin-list",
        serde_json::json!({"rows":decode(rows)?,"section":section}),
    ))
}

pub async fn admin_dashboard(user: Authenticated<User>) -> laravel::Result<Page> {
    role(&user, "admin")?;
    dashboard_metrics(None).await
}

pub async fn author_dashboard(user: Authenticated<User>) -> laravel::Result<Page> {
    role(&user, "author")?;
    dashboard_metrics(Some(user.id as i64)).await
}

async fn dashboard_metrics(author: Option<i64>) -> laravel::Result<Page> {
    let rows = db::query!("WITH scoped AS (SELECT id,title,slug,status,author_id,created_at,published_at FROM posts WHERE kind='article' AND ({author}::bigint IS NULL OR author_id={author})),
        metrics AS (
            SELECT 'Articles' label,count(*) value FROM scoped
            UNION ALL SELECT initcap(replace(s,'_',' ')),(SELECT count(*) FROM scoped WHERE status=s)
                 FROM unnest(ARRAY['published','draft','pending_review','approved','rejected','disabled','archived']) s
            UNION ALL SELECT 'Views',count(*) FROM post_views JOIN scoped ON scoped.id=post_id
            UNION ALL SELECT 'Likes',count(*) FROM post_likes JOIN scoped ON scoped.id=post_id
            UNION ALL SELECT 'Reactions',count(*) FROM post_reactions JOIN scoped ON scoped.id=post_id
            UNION ALL SELECT 'Comments',count(*) FROM comments JOIN scoped ON scoped.id=post_id
            UNION ALL SELECT 'Users',count(*) FROM users HAVING {author}::bigint IS NULL
            UNION ALL SELECT 'Authors',count(*) FROM users WHERE role='author' HAVING {author}::bigint IS NULL
            UNION ALL SELECT 'Audience',count(*) FROM users WHERE role='audience' HAVING {author}::bigint IS NULL
            UNION ALL SELECT 'Reports',count(*) FROM reports WHERE status='open' HAVING {author}::bigint IS NULL
        ), days AS (SELECT d::date AS day FROM generate_series(current_date-13,current_date,interval '1 day') d),
        chart AS (SELECT day,
            (SELECT count(*) FROM scoped WHERE published_at::date=day) published,
            (SELECT count(*) FROM post_views v JOIN scoped ON scoped.id=v.post_id WHERE v.created_at::date=day) views,
            CASE WHEN {author}::bigint IS NULL THEN (SELECT count(*) FROM users WHERE created_at::date=day) END registrations
            FROM days ORDER BY day)
        SELECT jsonb_build_object(
            'metrics',(SELECT jsonb_agg(to_jsonb(m)) FROM metrics m),
            'chart',(SELECT jsonb_agg(to_jsonb(c)) FROM chart c),
            'recent_users',CASE WHEN {author}::bigint IS NULL THEN (SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]') FROM (
                SELECT name,username,role,status FROM users ORDER BY id DESC LIMIT 5
            ) r) END,
            'popular',CASE WHEN {author}::bigint IS NULL THEN (SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]') FROM (
                SELECT p.id,p.title,p.slug,count(v.post_id) AS views FROM posts p LEFT JOIN post_views v ON v.post_id=p.id
                WHERE p.kind='article' AND p.status='published' GROUP BY p.id ORDER BY views DESC,p.id DESC LIMIT 5
            ) r) END,
            'active_authors',CASE WHEN {author}::bigint IS NULL THEN (SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]') FROM (
                SELECT u.name,u.username,count(p.id) AS total FROM users u LEFT JOIN posts p ON p.author_id=u.id
                   AND p.kind='article' AND p.updated_at>now()-interval '30 days' WHERE u.role='author' AND u.status='active'
                GROUP BY u.id ORDER BY total DESC,u.id DESC LIMIT 5
            ) r) END,
            'recent_reports',CASE WHEN {author}::bigint IS NULL THEN (SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]') FROM (
                SELECT reason,status,id FROM reports ORDER BY id DESC LIMIT 5
            ) r) END,
            'recent_actions',CASE WHEN {author}::bigint IS NULL THEN (SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]') FROM (
                SELECT a.action,a.resource,a.reason,u.name AS administrator FROM audit_logs a JOIN users u ON u.id=a.admin_id
                ORDER BY a.id DESC LIMIT 5
            ) r) END,
            'rows',(SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]') FROM (
                SELECT s.id,s.title,s.slug,s.status,u.name AS author,
                   (SELECT count(*) FROM post_views WHERE post_id=s.id) views
                FROM scoped s JOIN users u ON u.id=s.author_id
                ORDER BY CASE WHEN s.status='pending_review' THEN 0 ELSE 1 END,s.id DESC LIMIT 8
            ) r)
        )::text").scalar::<String>().await?;
    Ok(page(
        if author.is_some() {
            "Author dashboard"
        } else {
            "Administration"
        },
        "dashboard",
        decode(rows)?,
    ))
}

pub async fn author_posts(user: Authenticated<User>, Query(filters): Query<AdminFilters>) -> laravel::Result<Page> {
    role(&user, "author")?;
    author_list(user.id, "posts", filters).await
}

pub async fn author_submissions(
    user: Authenticated<User>,
    Query(filters): Query<AdminFilters>,
) -> laravel::Result<Page> {
    role(&user, "author")?;
    let author = user.id;
    let q: String = filters.q.as_deref().unwrap_or_default().chars().take(120).collect();
    let status = filters.status.unwrap_or_default();
    let offset = (filters.page.clamp(1, 10_000) - 1) * 20;
    let rows = db::query!(
        "SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]')::text FROM (
        SELECT h.id,h.post_id,p.title,p.slug,h.action,h.status,h.previous_status,h.reason,h.created_at,h.scheduled_at
        FROM post_workflow_history h JOIN posts p ON p.id=h.post_id
        WHERE p.author_id={author} AND strpos(lower(p.title),lower({q}))>0 AND ({status}='' OR h.status={status})
        ORDER BY h.id DESC LIMIT 20 OFFSET {offset}
    ) r"
    )
    .scalar::<String>()
    .await?;
    Ok(page(
        "Submission history",
        "author-list",
        serde_json::json!({"rows":decode(rows)?,"section":"submissions"}),
    ))
}

pub async fn author_comments(user: Authenticated<User>, Query(filters): Query<AdminFilters>) -> laravel::Result<Page> {
    role(&user, "author")?;
    author_list(user.id, "comments", filters).await
}

async fn author_list(author: u64, section: &str, filters: AdminFilters) -> laravel::Result<Page> {
    let offset = (filters.page.clamp(1, 10_000) - 1) * 20;
    let q: String = filters.q.as_deref().unwrap_or_default().chars().take(120).collect();
    let status = filters.status.unwrap_or_default();
    let rows = db::query!("SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]')::text FROM (
        SELECT p.id,p.title,p.slug,p.status,p.scheduled_at,p.moderation_reason, NULL::text AS content,NULL::text AS commenter,
            p.featured_image IS NOT NULL AS has_image,category.name AS category,p.published_at,
            (SELECT count(*) FROM post_views WHERE post_id=p.id) AS views,
            (SELECT count(*) FROM post_likes WHERE post_id=p.id) AS likes,
            (SELECT count(*) FROM comments WHERE post_id=p.id AND status='visible') AS comment_count
        FROM posts p LEFT JOIN categories category ON category.id=p.category_id WHERE {section}<>'comments' AND p.kind='article' AND p.author_id={author} AND ({section}='posts' OR p.status<>'draft')
            AND strpos(lower(p.title),lower({q}))>0 AND ({status}='' OR p.status={status})
        UNION ALL
        SELECT c.id,p.title,p.slug,c.status,NULL,NULL,c.content,u.name,false,NULL,NULL,NULL,NULL,NULL FROM comments c
            JOIN posts p ON p.id=c.post_id JOIN users u ON u.id=c.user_id
        WHERE {section}='comments' AND p.kind='article' AND p.author_id={author} AND p.status='published' AND c.status='visible'
            AND strpos(lower(c.content),lower({q}))>0
        ORDER BY id DESC LIMIT 20 OFFSET {offset}
    ) r").scalar::<String>().await?;
    let title = match section {
        "comments" => "Article comments",
        "submissions" => "Submissions",
        _ => "My articles",
    };
    Ok(page(
        title,
        "author-list",
        serde_json::json!({"rows":decode(rows)?,"section":section}),
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct NewUser {
    #[validate(required, max_length(100))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, regex(r"\A[a-z0-9_]{3,30}\z"), unique(User::username))]
    username: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(254), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(required, max_length(1000))]
    reason: String,
}

fn require_reason(reason: &str) -> laravel::Result<()> {
    if reason.trim().is_empty() {
        return Err(laravel::abort(422));
    }
    Ok(())
}

pub async fn create_user(user: Authenticated<User>, Valid(input): Valid<NewUser>) -> laravel::Result<Redirect> {
    role(&user, "admin")?;
    require_reason(&input.reason)?;
    let actor = user.id;
    let reason = input.reason;
    db::transaction(async |_| {
        let created = create!(User { username: &input.username,name: &input.name,email: &input.email,password: &input.password }).await?;
        let id = created.id;
        let next = serde_json::json!({"name":created.name,"username":created.username,"email":created.email,"role":created.role,"status":created.status}).to_string();
        db::query!("INSERT INTO audit_logs(admin_id,resource,target_id,action,reason,previous_state,new_state)
            VALUES({actor},'user',{id},'create',{reason},'null',{next}::text::jsonb)").insert().await?;
        Ok(())
    }).await?;
    Ok(Redirect::back().with("status", "Account created."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Moderation {
    #[validate(required, max_length(24))]
    action: String,
    #[validate(required, max_length(1000))]
    reason: String,
    #[validate(max_length(100))]
    value: Option<String>,
}

pub async fn manage_user(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<Moderation>,
) -> laravel::Result<Redirect> {
    role(&user, "admin")?;
    require_reason(&input.reason)?;
    let actor = user.id;
    if i64::try_from(actor).ok() == Some(id) {
        return Err(laravel::abort(403));
    }
    let Moderation { action, reason, value } = input;
    let value = value.unwrap_or_default();
    let (new_role, new_status, new_name) = match action.as_str() {
        "role" if ["admin", "author", "audience"].contains(&value.as_str()) => (Some(value), None, None),
        "edit" if !value.trim().is_empty() => (None, None, Some(value)),
        "ban" => (None, Some("banned"), None),
        "suspend" => (None, Some("suspended"), None),
        "restore" => (None, Some("active"), None),
        _ => return Err(laravel::abort(422)),
    };
    db::transaction(async |tx| {
        // Serialize privilege changes and recheck the administrator under the lock.
        db::query!(tx,"SELECT name FROM roles WHERE name='admin' FOR UPDATE").scalar::<String>().await?;
        db::query!(tx,"SELECT id FROM users WHERE id={actor} AND role='admin' AND status='active' FOR UPDATE")
            .scalar::<i64>().await?.ok_or_else(|| laravel::abort(403))?;
        let previous = db::query!(tx,"SELECT (to_jsonb(u)-'password'-'remember_token')::text FROM users u WHERE id={id} FOR UPDATE")
            .scalar::<String>().await?.ok_or_else(|| laravel::abort(404))?;
        let next = db::query!(tx,"UPDATE users u SET role=coalesce({new_role}::text,role),status=coalesce({new_status}::text,status),name=coalesce({new_name}::text,name),
            remember_token=CASE WHEN {new_status}::text IN ('banned','suspended') THEN NULL ELSE remember_token END,updated_at=now()
            WHERE id={id} RETURNING (to_jsonb(u)-'password'-'remember_token')::text")
            .scalar::<String>().await?.ok_or_else(|| laravel::abort(404))?;
        if matches!(new_status,Some("banned"|"suspended")) {
            db::query!(tx,"DELETE FROM sessions WHERE user_id={id}").delete().await?;
        }
        db::query!(tx,"INSERT INTO audit_logs(admin_id,resource,target_id,action,reason,previous_state,new_state)
            VALUES({actor},'user',{id},{action},{reason},{previous}::text::jsonb,{next}::text::jsonb)").insert().await?;
        Ok(())
    }).await?;
    Ok(Redirect::back().with("status", "Account updated."))
}

pub async fn moderate_comment(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<Moderation>,
) -> laravel::Result<Redirect> {
    role(&user, "admin")?;
    require_reason(&input.reason)?;
    let (before, after) = match input.action.as_str() {
        "remove" => ("visible", "removed"),
        "restore" => ("removed", "visible"),
        _ => return Err(laravel::abort(422)),
    };
    let actor = user.id;
    let reason = input.reason;
    let action = input.action;
    let changed=db::query!("WITH changed AS (
        UPDATE comments SET status={after},updated_at=now() WHERE id={id} AND status={before} RETURNING id
    ) INSERT INTO audit_logs(admin_id,resource,target_id,action,reason,previous_state,new_state)
       SELECT {actor},'comment',id,{action},{reason},jsonb_build_object('status',{before}::text),jsonb_build_object('status',{after}::text) FROM changed").update().await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::back().with("status", "Comment moderated."))
}

pub async fn moderate_report(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<Moderation>,
) -> laravel::Result<Redirect> {
    role(&user, "admin")?;
    require_reason(&input.reason)?;
    let action = input.action;
    let after = match action.as_str() {
        "resolve" => "resolved",
        "dismiss" => "dismissed",
        _ => return Err(laravel::abort(422)),
    };
    let actor = user.id;
    let reason = input.reason;
    let changed=db::query!("WITH changed AS (
        UPDATE reports SET status={after} WHERE id={id} AND status='open' RETURNING id
    ) INSERT INTO audit_logs(admin_id,resource,target_id,action,reason,previous_state,new_state)
       SELECT {actor},'report',id,{action},{reason},jsonb_build_object('status','open'::text),jsonb_build_object('status',{after}::text) FROM changed").update().await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::back().with("status", "Report reviewed."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Taxonomy {
    id: Option<i64>,
    #[validate(required, max_length(12))]
    action: String,
    #[serde(default)]
    #[validate(max_length(80))]
    name: String,
    #[serde(default)]
    #[validate(max_length(80))]
    slug: String,
    #[validate(required, max_length(1000))]
    reason: String,
}

pub async fn taxonomy(
    user: Authenticated<User>,
    Params(section): Params<String>,
    Valid(input): Valid<Taxonomy>,
) -> laravel::Result<Redirect> {
    role(&user, "admin")?;
    let table = match section.as_str() {
        "categories" => "categories",
        "tags" => "tags",
        _ => return Err(laravel::abort(404)),
    };
    let Taxonomy {
        id,
        action,
        name,
        slug,
        reason,
    } = input;
    require_reason(&reason)?;
    if action != "delete"
        && (name.trim().is_empty()
            || slug.is_empty()
            || !slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
    {
        return Err(laravel::abort(422));
    }
    let actor = user.id;
    let result = db::transaction(async |tx| {
        let before = if let Some(id) = id {
            let sql = format!("SELECT to_jsonb(t)::text FROM {table} t WHERE id=$1 FOR UPDATE");
            tx.query(db::sqlx::AssertSqlSafe(sql))
                .bind(id)
                .scalar::<String>()
                .await?
                .ok_or_else(|| laravel::abort(404))?
        } else {
            "null".to_owned()
        };
        let (id, after) = match (action.as_str(), id) {
            ("create", None) => {
                let sql = format!("INSERT INTO {table}(name,slug) VALUES($1,$2) RETURNING id");
                let id = tx
                    .query(db::sqlx::AssertSqlSafe(sql))
                    .bind(&name)
                    .bind(&slug)
                    .scalar::<i64>()
                    .await?
                    .ok_or_else(|| laravel::abort(500))?;
                (id, serde_json::json!({"name":name,"slug":slug}).to_string())
            }
            ("edit", Some(id)) => {
                let sql = format!("UPDATE {table} SET name=$1,slug=$2 WHERE id=$3");
                tx.query(db::sqlx::AssertSqlSafe(sql))
                    .bind(&name)
                    .bind(&slug)
                    .bind(id)
                    .update()
                    .await?;
                (id, serde_json::json!({"name":name,"slug":slug}).to_string())
            }
            ("delete", Some(id)) => {
                let sql = format!("DELETE FROM {table} WHERE id=$1");
                tx.query(db::sqlx::AssertSqlSafe(sql)).bind(id).delete().await?;
                (id, "null".to_owned())
            }
            _ => return Err(laravel::abort(422)),
        };
        db::query!(
            tx,
            "INSERT INTO audit_logs(admin_id,resource,target_id,action,reason,previous_state,new_state)
            VALUES({actor},{table},{id},{action},{reason},{before}::text::jsonb,{after}::text::jsonb)"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await;
    match result {
        Err(error) if db::is_unique_violation(&error) => return Err(laravel::abort(409)),
        result => result?,
    }
    Ok(Redirect::back().with("status", "Taxonomy updated."))
}
