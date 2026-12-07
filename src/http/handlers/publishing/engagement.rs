use super::*;

#[laravel::input]
#[validate(authenticated)]
pub struct Engagement {
    #[validate(required, max_length(24))]
    action: String,
    #[validate(max_length(1000))]
    value: Option<String>,
    comment_id: Option<i64>,
}

async fn lock_published(tx: &mut db::AnyTransaction<'_>, post: i64, viewer: i64) -> laravel::Result<()> {
    db::query!(
        tx,
        "SELECT id FROM posts WHERE id={post} AND status='published' AND post_is_visible({viewer},author_id,visibility) FOR SHARE"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    Ok(())
}

pub async fn engage(
    user: Authenticated<User>,
    Params(post): Params<i64>,
    Valid(input): Valid<Engagement>,
) -> laravel::Result<Redirect> {
    let user = user.id as i64;
    let Engagement {
        action,
        value,
        comment_id,
    } = input;
    let value = value.unwrap_or_default();
    db::transaction(async |tx| {
        lock_published(tx,post,user).await?;
        match action.as_str() {
            "like" => { db::query!(tx,"INSERT INTO post_likes(post_id,user_id) VALUES({post},{user}) ON CONFLICT DO NOTHING").insert().await?; }
            "unlike" => { db::query!(tx,"DELETE FROM post_likes WHERE post_id={post} AND user_id={user}").delete().await?; }
            "bookmark" => { db::query!(tx,"INSERT INTO bookmarks(post_id,user_id) VALUES({post},{user}) ON CONFLICT DO NOTHING").insert().await?; }
            "unbookmark" => { db::query!(tx,"DELETE FROM bookmarks WHERE post_id={post} AND user_id={user}").delete().await?; }
            "react" if ["like","love","haha","wow","sad","angry"].contains(&value.as_str()) => {
                db::query!(tx,"INSERT INTO post_reactions(post_id,user_id,reaction) VALUES({post},{user},{value})
                    ON CONFLICT (post_id,user_id) DO UPDATE SET reaction=excluded.reaction").insert().await?;
            }
            "unreact" => { db::query!(tx,"DELETE FROM post_reactions WHERE post_id={post} AND user_id={user}").delete().await?; }
            "share" => { db::query!(tx,"INSERT INTO post_shares(post_id,user_id) VALUES({post},{user}) ON CONFLICT DO NOTHING").insert().await?; }
            "report" if !value.trim().is_empty() => {
                if let Some(comment) = comment_id {
                    visible_comment(tx,post,comment,user).await?;
                }
                db::query!(tx,"INSERT INTO reports(post_id,user_id,comment_id,reason) VALUES({post},{user},{comment_id},{value}) ON CONFLICT DO NOTHING").insert().await?;
            }
            _ => return Err(laravel::abort(422)),
        }
        Ok(())
    }).await?;
    Ok(Redirect::back().with(
        "status",
        if action == "report" {
            "Report submitted."
        } else {
            "Activity saved."
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct CommentInput {
    #[validate(required, max_length(4000))]
    content: String,
    parent_id: Option<i64>,
}

async fn visible_comment(
    tx: &mut db::AnyTransaction<'_>,
    post: i64,
    comment: i64,
    viewer: i64,
) -> laravel::Result<i64> {
    db::query!(
        tx,
        "SELECT user_id FROM comments WHERE id={comment} AND post_id={post} AND status='visible' AND members_can_connect({viewer},user_id) FOR SHARE"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::abort(404))
}

pub async fn comment(
    user: Authenticated<User>,
    Params(post): Params<i64>,
    Valid(input): Valid<CommentInput>,
) -> laravel::Result<Redirect> {
    let author = user.id as i64;
    let CommentInput { content, parent_id } = input;
    if content.trim().is_empty() {
        return Err(laravel::abort(422));
    }
    db::transaction(async |tx| {
        lock_published(tx, post, author).await?;
        let recipient = if let Some(parent) = parent_id {
            visible_comment(tx, post, parent, author).await?
        } else {
            db::query!(tx, "SELECT author_id FROM posts WHERE id={post}")
                .scalar::<i64>()
                .await?
                .ok_or_else(|| laravel::abort(404))?
        };
        db::query!(
            tx,
            "INSERT INTO comments(post_id,user_id,parent_id,content) VALUES({post},{author},{parent_id},{content})"
        )
        .insert()
        .await?;
        if recipient != author {
            let message = if parent_id.is_some() {
                "Someone replied to your comment."
            } else {
                "Someone commented on your article."
            };
            db::query!(
                tx,
                "INSERT INTO notifications(user_id,message) VALUES({recipient},{message})"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(Redirect::back().with("status", "Comment posted."))
}

pub async fn edit_comment(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<CommentInput>,
) -> laravel::Result<Redirect> {
    let author = user.id;
    let content = input.content;
    if content.trim().is_empty() {
        return Err(laravel::abort(422));
    }
    let changed = db::query!(
        "UPDATE comments c SET content={content},updated_at=now()
        WHERE id={id} AND user_id={author} AND status='visible'
          AND EXISTS (SELECT 1 FROM posts p WHERE p.id=c.post_id AND p.status='published' AND post_is_visible({author},p.author_id,p.visibility) FOR SHARE)"
    )
    .update()
    .await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::back().with("status", "Comment saved."))
}

pub async fn delete_comment(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let author = user.id;
    let changed = db::query!(
        "UPDATE comments SET content='',status='deleted',updated_at=now()
        WHERE id={id} AND user_id={author} AND status='visible'"
    )
    .update()
    .await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::back().with("status", "Comment deleted."))
}

pub async fn favorite_author(
    user: Authenticated<User>,
    Params(username): Params<String>,
    Valid(input): Valid<Engagement>,
) -> laravel::Result<Redirect> {
    let viewer = user.id;
    let author = db::query!(
        "SELECT id FROM users WHERE username={username} AND status='active' AND role='author' AND id<>{viewer} AND members_can_connect({viewer},id)"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    match input.action.as_str() {
        "favorite" => {
            db::query!(
                "INSERT INTO favorite_authors(user_id,author_id) VALUES({viewer},{author}) ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?;
        }
        "unfavorite" => {
            db::query!("DELETE FROM favorite_authors WHERE user_id={viewer} AND author_id={author}")
                .delete()
                .await?;
        }
        _ => return Err(laravel::abort(422)),
    }
    Ok(Redirect::back())
}

pub async fn discussion(user: Authenticated<User>, Params(post): Params<i64>) -> laravel::Result<Json<Value>> {
    let viewer = user.id;
    let rows = db::query!(
        "SELECT coalesce(jsonb_agg(to_jsonb(c) ORDER BY c.id),'[]')::text
        FROM posts p LEFT JOIN LATERAL (
            SELECT c.id,c.parent_id,c.created_at,c.user_id={viewer} AS owned,
                CASE WHEN members_can_connect({viewer},c.user_id) THEN u.name ELSE 'Member' END AS name,
                CASE WHEN c.status='visible' AND members_can_connect({viewer},c.user_id) THEN c.content END AS content,
                CASE WHEN members_can_connect({viewer},c.user_id) THEN c.status ELSE 'removed' END AS status
            FROM comments c JOIN users u ON u.id=c.user_id WHERE c.post_id=p.id ORDER BY c.id LIMIT 200
        ) c ON true
        WHERE p.id={post} AND p.status='published' AND post_is_visible({viewer},p.author_id,p.visibility)
        GROUP BY p.id"
    )
    .scalar::<String>()
    .await?;
    let mut comments = decode(rows)?;
    if let Some(items) = comments.as_array_mut() {
        items.retain(|item| !item["id"].is_null());
    }
    Ok(Json(comments))
}
