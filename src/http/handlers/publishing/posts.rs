use super::*;
use laravel::auth::Auth;
use laravel::http::IntoResponse;

#[laravel::input]
#[validate(authenticated)]
pub struct PostInput {
    #[validate(required, max_length(160))]
    title: String,
    #[validate(max_length(300))]
    excerpt: Option<String>,
    #[validate(required, max_length(80000))]
    content: String,
    category_id: Option<i64>,
    #[serde(default)]
    tags: Vec<i64>,
    #[validate(max_length(70))]
    seo_title: Option<String>,
    #[validate(max_length(160))]
    seo_description: Option<String>,
}

pub async fn home(auth: Auth<User>, Query(filters): Query<Filters>) -> laravel::Result<Response> {
    match auth.id().await? {
        Some(_) => Ok(Redirect::to("/community").into_response()),
        None => Ok(browse(None, "feed", filters).await?.into_response()),
    }
}

pub async fn public_feed(auth: Auth<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    browse(auth.id().await?, "feed", filters).await
}

pub async fn public_categories(auth: Auth<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    browse(auth.id().await?, "categories", filters).await
}

pub async fn public_tags(auth: Auth<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    browse(auth.id().await?, "tags", filters).await
}

pub async fn feed(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    browse(Some(user.id), "feed", filters).await
}

pub async fn categories(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    browse(Some(user.id), "categories", filters).await
}

pub async fn tags(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    browse(Some(user.id), "tags", filters).await
}

pub async fn bookmarks(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    browse(Some(user.id), "bookmarks", filters).await
}

pub async fn history(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    browse(Some(user.id), "history", filters).await
}

pub async fn author_profile(
    auth: Auth<User>,
    Params(username): Params<String>,
    Query(mut filters): Query<Filters>,
) -> laravel::Result<Page> {
    filters.item = Some(username);
    browse(auth.id().await?, "profile", filters).await
}

async fn browse(user: Option<u64>, mode: &str, filters: Filters) -> laravel::Result<Page> {
    let q = filters.search();
    let offset = filters.offset();
    let item = filters.item.unwrap_or_default();
    let sort = filters.sort.unwrap_or_default();
    let data = db::query!("SELECT jsonb_build_object(
        'rows', coalesce((SELECT jsonb_agg(to_jsonb(r)) FROM (
            SELECT p.id,p.title,p.slug,p.excerpt,p.reading_time,p.published_at,u.name AS author,u.username,p.kind,p.author_id,p.visibility,
                CASE WHEN p.kind='update' THEN p.content END AS content,
                c.name AS category,p.featured_image IS NOT NULL AS has_image,
                {user}::bigint IS NOT NULL AND EXISTS(SELECT 1 FROM profile_images WHERE user_id=p.author_id AND slot='avatar') AS has_avatar,
                EXISTS(SELECT 1 FROM post_likes WHERE post_id=p.id AND user_id={user}) AS liked,
                EXISTS(SELECT 1 FROM bookmarks WHERE post_id=p.id AND user_id={user}) AS bookmarked,
                (SELECT reaction FROM post_reactions WHERE post_id=p.id AND user_id={user}) AS reaction,
                (SELECT count(*) FROM post_shares WHERE post_id=p.id) AS shares,
                (SELECT coalesce(jsonb_object_agg(reaction,total),'{{}}') FROM (
                    SELECT reaction,count(*) total FROM post_reactions WHERE post_id=p.id GROUP BY reaction
                ) totals) AS reactions,
                (SELECT count(*) FROM post_likes l WHERE l.post_id=p.id) AS likes,
                (SELECT count(*) FROM comments WHERE post_id=p.id AND status='visible') AS comment_count
            FROM posts p JOIN users u ON u.id=p.author_id LEFT JOIN categories c ON c.id=p.category_id
            LEFT JOIN bookmarks b ON b.post_id=p.id AND b.user_id={user}
            LEFT JOIN post_views v ON v.post_id=p.id AND v.user_id={user}
            WHERE p.status='published' AND (p.kind='article' OR {mode} IN ('bookmarks','history'))
              AND post_is_visible({user},p.author_id,p.visibility) AND (strpos(lower(p.title || ' ' || p.excerpt),lower({q}))>0 OR {q}='')
              AND CASE {mode} WHEN 'bookmarks' THEN b.user_id IS NOT NULL WHEN 'history' THEN v.user_id IS NOT NULL
                  WHEN 'profile' THEN u.username={item}
                  WHEN 'categories' THEN {item}='' OR c.slug={item}
                  WHEN 'tags' THEN {item}='' OR EXISTS (SELECT 1 FROM post_tags pt JOIN tags t ON t.id=pt.tag_id WHERE pt.post_id=p.id AND t.slug={item})
                  ELSE {item}='' OR c.slug={item} OR EXISTS (SELECT 1 FROM post_tags pt JOIN tags t ON t.id=pt.tag_id WHERE pt.post_id=p.id AND t.slug={item}) END
            ORDER BY CASE WHEN {mode}='history' THEN v.last_read_at WHEN {mode}='bookmarks' THEN b.created_at END DESC NULLS LAST,
                CASE WHEN {sort}='popular' THEN (SELECT count(*) FROM post_views pv WHERE pv.post_id=p.id)
                     WHEN {sort}='trending' THEN (SELECT count(*) FROM post_views pv WHERE pv.post_id=p.id AND pv.created_at >= now()-interval '7 days')
                     WHEN {sort}='personalized' THEN CASE WHEN EXISTS (SELECT 1 FROM favorite_authors f WHERE f.user_id={user} AND f.author_id=p.author_id) THEN 1000 ELSE 0 END + (SELECT count(*) FROM bookmarks pb JOIN posts saved ON saved.id=pb.post_id WHERE pb.user_id={user} AND saved.author_id=p.author_id)
                END DESC NULLS LAST, p.published_at DESC,p.id DESC LIMIT 20 OFFSET {offset}
        ) r),'[]'),
        'categories',(SELECT coalesce(jsonb_agg(to_jsonb(c) ORDER BY name),'[]') FROM categories c),
        'tags',(SELECT coalesce(jsonb_agg(to_jsonb(t) ORDER BY name),'[]') FROM tags t),
        'favorites',(SELECT coalesce(jsonb_agg(to_jsonb(f)),'[]') FROM (
            SELECT u.name,u.username FROM favorite_authors f JOIN users u ON u.id=f.author_id
            WHERE f.user_id={user} AND u.status='active' AND u.role='author' ORDER BY f.created_at DESC LIMIT 10
        ) f),
        'activity',(SELECT coalesce(jsonb_agg(to_jsonb(a)),'[]') FROM (
            SELECT p.title,p.slug,'Read' AS action,v.last_read_at AS time FROM post_views v JOIN posts p ON p.id=v.post_id
                WHERE v.user_id={user} AND p.status='published' AND post_is_visible({user},p.author_id,p.visibility)
            UNION ALL SELECT p.title,p.slug,'Saved',b.created_at FROM bookmarks b JOIN posts p ON p.id=b.post_id
                WHERE b.user_id={user} AND p.status='published' AND post_is_visible({user},p.author_id,p.visibility)
            UNION ALL SELECT p.title,p.slug,'Commented on',c.created_at FROM comments c JOIN posts p ON p.id=c.post_id
                WHERE c.user_id={user} AND c.status='visible' AND p.status='published' AND post_is_visible({user},p.author_id,p.visibility)
            ORDER BY time DESC LIMIT 5
        ) a),
        'profile', (SELECT jsonb_build_object('name',name,'bio',bio,'username',username,
            'can_favorite',coalesce(id<>{user},false),'favorited',EXISTS (SELECT 1 FROM favorite_authors WHERE user_id={user} AND author_id=users.id))
            FROM users WHERE {mode}='profile' AND username={item} AND role='author' AND status='active' AND members_can_connect({user},id))
    )::text").scalar::<String>().await?;
    let data = decode(data)?;
    if mode == "profile" && data["profile"].is_null() {
        return Err(laravel::abort(404));
    }
    let title = match mode {
        "categories" => "Categories",
        "tags" => "Tags",
        "bookmarks" => "Bookmarks",
        "history" => "Reading history",
        "profile" => data["profile"]["name"].as_str().unwrap_or("Author"),
        _ => "The reading room",
    };
    Ok(page(title, mode, data.clone()))
}

pub async fn show(auth: Auth<User>, Params(slug): Params<String>) -> laravel::Result<Page> {
    let viewer = auth.id().await?;
    let signed_in = viewer.is_some();
    let data = db::transaction(async |tx| {
        let id = db::query!(tx, "SELECT id FROM posts WHERE slug={slug} AND status='published' AND post_is_visible({viewer},author_id,visibility) FOR SHARE")
            .scalar::<i64>().await?.ok_or_else(|| laravel::abort(404))?;
        if let Some(user_id) = viewer {
            db::query!(tx, "INSERT INTO post_views (post_id,user_id) VALUES ({id},{user_id})
                ON CONFLICT (post_id,user_id) DO UPDATE SET last_read_at=now()
                WHERE post_views.last_read_at < now()-interval '10 minutes'").insert().await?;
        }
        db::query!(tx, "SELECT jsonb_build_object(
            'id', p.id, 'kind',p.kind,'title',p.title,'slug',p.slug,'excerpt',p.excerpt,'content',p.content,
            'has_image',p.featured_image IS NOT NULL,'reading_time',p.reading_time,'published_at',p.published_at,'bio',u.bio,
            'related',(SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]') FROM (
                SELECT related.id,related.title,related.slug,related.excerpt,related.published_at
                FROM posts related WHERE related.status='published' AND related.kind=p.kind AND related.id<>p.id
                  AND post_is_visible({viewer},related.author_id,related.visibility)
                  AND (related.author_id=p.author_id OR related.category_id=p.category_id)
                ORDER BY (related.author_id=p.author_id) DESC,related.published_at DESC,related.id DESC LIMIT 3
            ) r),
            'seo_title',p.seo_title,'seo_description',p.seo_description,'author',u.name,'username',u.username,
            'likes',(SELECT count(*) FROM post_likes WHERE post_id=p.id),
            'liked',EXISTS (SELECT 1 FROM post_likes WHERE post_id=p.id AND user_id={viewer}),
            'bookmarked',EXISTS (SELECT 1 FROM bookmarks WHERE post_id=p.id AND user_id={viewer}),
            'reaction',(SELECT reaction FROM post_reactions WHERE post_id=p.id AND user_id={viewer}),
            'reactions',(SELECT coalesce(jsonb_object_agg(reaction,total),'{{}}') FROM (SELECT reaction,count(*) total FROM post_reactions WHERE post_id=p.id GROUP BY reaction) counts),
            'comments',(SELECT coalesce(jsonb_agg(to_jsonb(c)),'[]') FROM (
                SELECT c.id,c.parent_id,CASE WHEN members_can_connect({viewer},c.user_id) THEN u.name ELSE 'Member' END AS name,
                       CASE WHEN c.status='visible' AND members_can_connect({viewer},c.user_id) THEN c.content END content,
                       c.user_id={viewer} AS owned,c.created_at,
                       CASE WHEN members_can_connect({viewer},c.user_id) THEN c.status ELSE 'removed' END AS status
                FROM comments c JOIN users u ON u.id=c.user_id WHERE {signed_in} AND post_id=p.id ORDER BY c.id LIMIT 200
            ) c)
        )::text FROM posts p JOIN users u ON u.id=p.author_id WHERE p.id={id} AND post_is_visible({viewer},p.author_id,p.visibility)").scalar::<String>().await
    }).await?;
    let data = decode(data)?;
    Ok(page(data["title"].as_str().unwrap_or("Article"), "post", data.clone()))
}

pub async fn editor(user: Authenticated<User>) -> laravel::Result<Page> {
    role(&user, "author")?;
    edit_page(None).await
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    role(&user, "author")?;
    let post = own_post(user.id, id).await?;
    edit_page(Some(post)).await
}

async fn edit_page(post: Option<Value>) -> laravel::Result<Page> {
    let options = decode(
        db::query!(
            "SELECT jsonb_build_object(
        'categories',(SELECT coalesce(jsonb_agg(to_jsonb(c) ORDER BY name),'[]') FROM categories c),
        'tags',(SELECT coalesce(jsonb_agg(to_jsonb(t) ORDER BY name),'[]') FROM tags t)
    )::text"
        )
        .scalar::<String>()
        .await?,
    )?;
    Ok(page(
        if post.is_some() { "Edit article" } else { "New article" },
        "editor",
        serde_json::json!({ "post": post, "options": options }),
    ))
}

async fn own_post(author: u64, id: i64) -> laravel::Result<Value> {
    decode(
        db::query!(
            "SELECT (to_jsonb(p)-'featured_image'-'image_type' ||
        jsonb_build_object('has_image',p.featured_image IS NOT NULL,
            'tags',(SELECT coalesce(jsonb_agg(tag_id),'[]') FROM post_tags WHERE post_id=p.id)))::text
        FROM posts p WHERE p.id={id} AND p.author_id={author} AND p.kind='article'"
        )
        .scalar::<String>()
        .await?,
    )
}

pub async fn preview(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let data = if user.role == "admin" {
        decode(db::query!("SELECT (to_jsonb(p)-'featured_image'-'image_type'||jsonb_build_object(
            'has_image',p.featured_image IS NOT NULL,'author',u.name,'category',category.name,
            'tag_names',(SELECT coalesce(jsonb_agg(t.name ORDER BY t.name),'[]') FROM post_tags pt JOIN tags t ON t.id=pt.tag_id WHERE pt.post_id=p.id),
            'submitted_at',(SELECT max(created_at) FROM post_workflow_history WHERE post_id=p.id AND action='submit')
        ))::text FROM posts p JOIN users u ON u.id=p.author_id LEFT JOIN categories category ON category.id=p.category_id WHERE p.id={id} AND p.kind='article'")
            .scalar::<String>().await?)?
    } else {
        role(&user, "author")?;
        own_post(user.id, id).await?
    };
    Ok(page("Article preview", "preview", data))
}

pub async fn create_post(user: Authenticated<User>, Valid(input): Valid<PostInput>) -> laravel::Result<Redirect> {
    role(&user, "author")?;
    save_post(user.id, None, input).await
}

pub async fn update_post(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<PostInput>,
) -> laravel::Result<Redirect> {
    role(&user, "author")?;
    save_post(user.id, Some(id), input).await
}

async fn save_post(author: u64, id: Option<i64>, input: PostInput) -> laravel::Result<Redirect> {
    let PostInput {
        title,
        excerpt,
        content,
        category_id,
        tags,
        seo_title,
        seo_description,
    } = input;
    if tags.len() > 20 {
        return Err(laravel::abort(422));
    }
    let excerpt = excerpt.unwrap_or_default();
    let seo_title = seo_title.unwrap_or_default();
    let seo_description = seo_description.unwrap_or_default();
    let reading = content.split_whitespace().count().div_ceil(220).max(1) as i32;
    let id = db::transaction(async |tx| {
        let id = if let Some(id) = id {
            db::query!(tx, "UPDATE posts SET title={title}, excerpt={excerpt},content={content},category_id={category_id},
                seo_title={seo_title},seo_description={seo_description},reading_time={reading},status='draft',
                updated_at=now() WHERE id={id} AND author_id={author} AND kind='article' AND status IN ('draft','rejected') RETURNING id")
                .scalar::<i64>().await?
        } else {
            db::query!(tx, "INSERT INTO posts (author_id,title,slug,excerpt,content,category_id,seo_title,seo_description,reading_time)
                VALUES ({author},{title},gen_random_uuid()::text,{excerpt},{content},{category_id},{seo_title},{seo_description},{reading}) RETURNING id")
                .scalar::<i64>().await?
        }.ok_or_else(|| laravel::abort(404))?;
        db::query!(tx, "DELETE FROM post_tags WHERE post_id={id}").delete().await?;
        for tag in &tags {
            db::query!(tx, "INSERT INTO post_tags VALUES ({id},{tag}) ON CONFLICT DO NOTHING").insert().await?;
        }
        Ok(id)
    }).await;
    let id = match id {
        Err(error) if db::is_foreign_key_violation(&error) => return Err(laravel::abort(422)),
        result => result?,
    };
    Ok(Redirect::to(format!("/author/posts/{id}/edit")).with("status", "Draft saved."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct Transition {
    #[validate(required, max_length(24))]
    action: String,
    #[validate(max_length(1000))]
    reason: Option<String>,
    #[validate(max_length(40))]
    scheduled_at: Option<String>,
}

pub async fn author_transition(
    user: Authenticated<User>,
    id: Params<i64>,
    input: Valid<Transition>,
) -> laravel::Result<Redirect> {
    role(&user, "author")?;
    transition(user, id, input).await
}

pub async fn admin_transition(
    user: Authenticated<User>,
    id: Params<i64>,
    input: Valid<Transition>,
) -> laravel::Result<Redirect> {
    role(&user, "admin")?;
    transition(user, id, input).await
}

async fn transition(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<Transition>,
) -> laravel::Result<Redirect> {
    let Transition {
        action,
        reason,
        scheduled_at,
    } = input;
    let reason = reason.unwrap_or_default();
    let (expected, before, after) = match action.as_str() {
        "submit" => ("author", "draft", "pending_review"),
        "approve" => ("admin", "pending_review", "approved"),
        "reject" => ("admin", "pending_review", "rejected"),
        "publish" | "schedule" => ("author", "approved", "published"),
        "unpublish" => ("author", "published", "draft"),
        "withdraw" => ("author", "pending_review", "draft"),
        "revise" => ("author", "approved", "draft"),
        "archive" => ("author", "published", "archived"),
        "disable" => ("admin", "published", "disabled"),
        "restore" => ("admin", "disabled", "published"),
        "delete_draft" => ("author", "draft", "deleted"),
        "delete" => ("admin", "", "deleted"),
        _ => return Err(laravel::abort(422)),
    };
    role(&user, expected)?;
    let actor = user.id;
    let admin = expected == "admin";
    if admin && reason.trim().is_empty() {
        return Err(laravel::abort(422));
    }
    let scheduled = action == "schedule";
    let time = if scheduled {
        Some(
            scheduled_at
                .as_deref()
                .unwrap_or_default()
                .parse::<laravel::time::Timestamp>()
                .map_err(|_| laravel::abort(422))?,
        )
    } else {
        None
    };
    if time.is_some_and(|time| time <= laravel::now().timestamp()) {
        return Err(laravel::abort(422));
    }
    db::transaction(async |tx| {
        let previous = db::query!(tx, "SELECT (to_jsonb(p)-'featured_image'-'content')::text FROM posts p
            WHERE id={id} AND kind='article' AND (author_id={actor} OR {admin}) FOR UPDATE").scalar::<String>().await?
            .ok_or_else(|| laravel::abort(404))?;
        let previous = decode(Some(previous))?;
        if (!before.is_empty() && previous["status"] != before) || (admin && previous["author_id"] == actor) {
            return Err(laravel::abort(409));
        }
        let next = if scheduled { before } else { after };
        let before_json = previous.to_string();
        let new_json = if after == "deleted" {
            db::query!(tx,"DELETE FROM posts WHERE id={id}").delete().await?;
            "null".to_owned()
        } else {
            db::query!(tx, "UPDATE posts p SET status={next},updated_at=now(),scheduled_at={time},
                published_at=CASE WHEN {next}='published' THEN CASE WHEN {action}='restore' THEN published_at ELSE now() END ELSE published_at END,
                moderation_reason=CASE WHEN {admin} THEN {reason} ELSE moderation_reason END,
                moderated_at=CASE WHEN {admin} THEN now() ELSE moderated_at END WHERE id={id}
                RETURNING (to_jsonb(p)-'featured_image'-'content')::text").scalar::<String>().await?
                .ok_or_else(|| laravel::abort(404))?
        };
        if after != "deleted" {
            let previous_status = previous["status"].as_str().ok_or_else(|| laravel::abort(500))?;
            db::query!(tx,"INSERT INTO post_workflow_history(post_id,actor_id,action,previous_status,status,reason,scheduled_at)
                VALUES({id},{actor},{action},{previous_status},{next},nullif({reason},''),{time})").insert().await?;
        }
        if admin {
            db::query!(tx, "INSERT INTO audit_logs (admin_id,resource,target_id,action,reason,previous_state,new_state)
                VALUES ({actor},'post',{id},{action},{reason},{before_json}::text::jsonb,{new_json}::text::jsonb)").insert().await?;
            let author = previous["author_id"].as_i64().ok_or_else(|| laravel::abort(500))?;
            let message = format!("Your article was reviewed ({action}). {reason}");
            db::query!(tx,"INSERT INTO notifications (user_id,message) VALUES ({author},{message})").insert().await?;
        }
        Ok(())
    }).await?;
    Ok(if after == "deleted" {
        Redirect::to(if admin { "/admin/posts" } else { "/author/posts" })
    } else {
        Redirect::back()
    }
    .with("status", "Publishing workflow updated."))
}

pub async fn publish_due() -> laravel::Result<()> {
    db::query!(
        "WITH published AS (
        UPDATE posts p SET status='published',published_at=now(),updated_at=now(),scheduled_at=NULL
        WHERE kind='article' AND status='approved' AND scheduled_at<=now()
          AND EXISTS (SELECT 1 FROM users u WHERE u.id=p.author_id AND u.status='active' AND u.role='author')
        RETURNING id,author_id,title
    ), history AS (
        INSERT INTO post_workflow_history(post_id,action,previous_status,status)
        SELECT id,'scheduled_publication','approved','published' FROM published
    ) INSERT INTO notifications (user_id,message) SELECT author_id,'Published: '||title FROM published"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn preview_admin(user: Authenticated<User>, params: Params<i64>) -> laravel::Result<Page> {
    role(&user, "admin")?;
    preview(user, params).await
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImageInput {
    #[validate(required, image, max_kilobytes(2048))]
    image: laravel::http::UploadedFile,
}

pub async fn upload_image(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<ImageInput>,
) -> laravel::Result<Redirect> {
    role(&user, "author")?;
    let (mime, bytes) = crate::community::raster(input.image).await?;
    let author = user.id;
    let changed = db::query!(
        "UPDATE posts SET featured_image={bytes},image_type={mime},status='draft',updated_at=now()
        WHERE id={id} AND author_id={author} AND kind='article' AND status IN ('draft','rejected')"
    )
    .update()
    .await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::back().with("status", "Featured image saved."))
}

pub async fn image(auth: Auth<User>, Params(id): Params<i64>) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let viewer = user.as_ref().map(|user| user.id);
    let admin = user.is_some_and(|user| user.role == "admin");
    let row = db::query!(
        "SELECT featured_image,image_type FROM posts WHERE id={id} AND featured_image IS NOT NULL
        AND ((status='published' AND post_is_visible({viewer},author_id,visibility)) OR
             (kind='article' AND status<>'published' AND (author_id={viewer} OR {admin})))"
    )
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    let bytes = row.try_get::<Vec<u8>>("featured_image")?;
    let mime = row.try_get::<String>("image_type")?;
    Ok((
        [
            ("content-type", mime.as_str()),
            ("x-content-type-options", "nosniff"),
            ("cache-control", "private, no-store"),
        ],
        bytes,
    )
        .into_response())
}
