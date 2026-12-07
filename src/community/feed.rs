use laravel::{auth::Authenticated, db, inertia::Page, prelude::*};
use serde_json::Value;

use super::{decode, page};
use crate::models::User;

#[laravel::query]
pub struct FeedFilters {
    q: Option<String>,
    before: Option<i64>,
    #[default]
    following: bool,
}

struct FeedQuery {
    viewer: u64,
    profile: Option<String>,
    filter: FeedFilters,
}

// The repository boundary lets the feed service consume a single assembled read model.
trait FeedRepository {
    async fn read(query: FeedQuery) -> laravel::Result<Value>;
}

struct PostgresFeed;

impl FeedRepository for PostgresFeed {
    async fn read(query: FeedQuery) -> laravel::Result<Value> {
        let FeedQuery {
            viewer,
            profile,
            filter,
        } = query;
        let search: String = filter.q.unwrap_or_default().trim().chars().take(120).collect();
        let before = filter.before.unwrap_or(i64::MAX);
        let following = filter.following;
        let rows = db::query!("WITH posts_page AS (
            SELECT p.id,p.slug,p.kind,p.title,p.excerpt,CASE WHEN p.kind='update' THEN p.content ELSE '' END AS content,
                p.published_at,p.author_id,u.name,u.username,p.visibility,
                p.featured_image IS NOT NULL AS has_image
            FROM posts p JOIN users u ON u.id=p.author_id
            WHERE p.status='published' AND u.status='active'
                AND p.id<{before} AND post_is_visible({viewer},p.author_id,p.visibility)
                AND ({profile}::text IS NULL OR lower(u.username)=lower({profile}))
                AND ({search}='' OR strpos(lower(p.title || ' ' || p.excerpt || ' ' || p.content),lower({search}))>0 OR strpos(lower(u.name),lower({search}))>0)
                AND (NOT {following} OR p.author_id={viewer} OR EXISTS (
                    SELECT 1 FROM follows WHERE follower_id={viewer} AND followed_id=p.author_id
                ))
            ORDER BY p.id DESC LIMIT 21
        ), members AS NOT MATERIALIZED (
            SELECT u.id,u.name,u.username,u.bio,
                EXISTS(SELECT 1 FROM profile_images WHERE user_id=u.id AND slot='avatar') AS has_avatar,
                EXISTS(SELECT 1 FROM profile_images WHERE user_id=u.id AND slot='cover') AS has_cover,
                EXISTS(SELECT 1 FROM follows WHERE follower_id={viewer} AND followed_id=u.id) AS followed
            FROM users u WHERE u.status='active' AND members_can_connect({viewer},u.id)
        )
        SELECT jsonb_build_object(
            'posts',(SELECT coalesce(jsonb_agg(to_jsonb(rows) ORDER BY id DESC),'[]') FROM (
                SELECT p.*,
                    EXISTS(SELECT 1 FROM profile_images WHERE user_id=p.author_id AND slot='avatar') AS has_avatar,
                    EXISTS(SELECT 1 FROM post_likes WHERE post_id=p.id AND user_id={viewer}) AS liked,
                    EXISTS(SELECT 1 FROM bookmarks WHERE post_id=p.id AND user_id={viewer}) AS bookmarked,
                    (SELECT reaction FROM post_reactions WHERE post_id=p.id AND user_id={viewer}) AS reaction,
                    (SELECT count(*) FROM post_likes WHERE post_id=p.id) AS likes,
                    (SELECT count(*) FROM post_shares WHERE post_id=p.id) AS shares,
                    (SELECT count(*) FROM comments WHERE post_id=p.id AND status='visible') AS comments,
                    (SELECT coalesce(jsonb_object_agg(reaction,total),'{{}}') FROM (
                       SELECT reaction,count(*) total FROM post_reactions WHERE post_id=p.id GROUP BY reaction
                    ) totals) AS reactions
                FROM posts_page p
            ) rows),
            'profile',(SELECT to_jsonb(m) || jsonb_build_object(
                'followers',(SELECT count(*) FROM follows WHERE followed_id=m.id)
            ) FROM members m WHERE lower(m.username)=lower({profile})),
            'suggestions',(SELECT coalesce(jsonb_agg(to_jsonb(s)),'[]') FROM (
                SELECT id,name,username,has_avatar,followed FROM members
                WHERE id<>{viewer} AND (
                    ({search}='' AND NOT followed) OR strpos(lower(name || ' ' || username),lower({search}))>0
                ) AND ({search}<>'' OR NOT followed)
                ORDER BY id DESC LIMIT 8
            ) s),
            'notifications',(SELECT coalesce(jsonb_agg(to_jsonb(n)),'[]') FROM (
                SELECT id,message,read_at FROM notifications WHERE user_id={viewer} ORDER BY id DESC LIMIT 5
            ) n),
            'viewer_id',{viewer}::bigint,
            'viewer_has_avatar',EXISTS(SELECT 1 FROM profile_images WHERE user_id={viewer} AND slot='avatar'),
            'contacts',(SELECT coalesce(jsonb_agg(to_jsonb(c)),'[]') FROM (
                SELECT id,name,username,has_avatar,followed FROM members WHERE followed ORDER BY id DESC LIMIT 8
            ) c),
            'topics',(SELECT coalesce(jsonb_agg(to_jsonb(t)),'[]') FROM (
                SELECT tags.name,tags.slug,count(*) AS total FROM tags JOIN post_tags ON tag_id=tags.id
                JOIN posts p ON p.id=post_id WHERE p.kind='article' AND p.status='published'
                  AND p.published_at>=now()-interval '30 days' AND post_is_visible({viewer},p.author_id,p.visibility)
                GROUP BY tags.id ORDER BY total DESC,tags.name LIMIT 4
            ) t),
            'categories',(SELECT coalesce(jsonb_agg(to_jsonb(c)),'[]') FROM (
                SELECT categories.name,categories.slug,count(*) AS total FROM categories JOIN posts p ON p.category_id=categories.id
                WHERE p.kind='article' AND p.status='published' AND post_is_visible({viewer},p.author_id,p.visibility)
                GROUP BY categories.id ORDER BY total DESC,categories.name LIMIT 4
            ) c),
            'blocked',(SELECT coalesce(jsonb_agg(to_jsonb(b)),'[]') FROM (
                SELECT u.name,u.username FROM blocks JOIN users u ON u.id=blocked_id
                WHERE blocker_id={viewer} ORDER BY blocks.created_at DESC LIMIT 100
            ) b)
        )::text").scalar::<String>().await?;
        decode(rows)
    }
}

async fn render<R: FeedRepository>(query: FeedQuery) -> laravel::Result<Page> {
    let profile = query.profile.is_some();
    let mut data = R::read(query).await?;
    if profile && data["profile"].is_null() {
        return Err(laravel::abort(404));
    }
    let more = data["posts"].as_array_mut().and_then(|posts| {
        if posts.len() <= 20 {
            return None;
        }
        posts.truncate(20);
        posts.last().and_then(|post| post["id"].as_i64())
    });
    data["before"] = serde_json::json!(more);
    Ok(if profile {
        page("Member profile", "profile", data)
    } else {
        page("Community", "feed", data)
    })
}

pub async fn feed(user: Authenticated<User>, Query(filter): Query<FeedFilters>) -> laravel::Result<Page> {
    render::<PostgresFeed>(FeedQuery {
        viewer: user.id,
        profile: None,
        filter,
    })
    .await
}

pub async fn profile(
    user: Authenticated<User>,
    Params(profile): Params<String>,
    Query(filter): Query<FeedFilters>,
) -> laravel::Result<Page> {
    render::<PostgresFeed>(FeedQuery {
        viewer: user.id,
        profile: Some(profile),
        filter,
    })
    .await
}
