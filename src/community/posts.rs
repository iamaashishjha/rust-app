use laravel::validation::invalid;
use laravel::{auth::Authenticated, db, http::UploadedFile, inertia::Page, prelude::*};

use super::{decode, media::raster, page};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateInput {
    #[validate(max_length(4000))]
    content: Option<String>,
    #[validate(required, max_length(16))]
    visibility: String,
    #[validate(image, max_kilobytes(2048))]
    image: Option<UploadedFile>,
}

impl UpdateInput {
    fn validate_audience(&self) -> laravel::Result<()> {
        if !matches!(self.visibility.as_str(), "public" | "members" | "followers" | "only_me") {
            invalid!(visibility => "Choose a supported audience.");
        }
        Ok(())
    }
}

pub async fn create_post(user: Authenticated<User>, Valid(input): Valid<UpdateInput>) -> laravel::Result<Redirect> {
    save(user.id, None, input).await?;
    Ok(Redirect::back().with("status", "Post published."))
}

pub async fn edit_post(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    let owner = user.id;
    let data = db::query!(
        "SELECT jsonb_build_object('id',id,'content',content,'visibility',visibility,
        'has_image',featured_image IS NOT NULL,'slug',slug)::text FROM posts
        WHERE id={id} AND author_id={owner} AND kind='update' AND status='published'"
    )
    .scalar::<String>()
    .await?;
    Ok(page("Edit post", "edit", decode(data)?))
}

pub async fn update_post(
    user: Authenticated<User>,
    Params(id): Params<i64>,
    Valid(input): Valid<UpdateInput>,
) -> laravel::Result<Redirect> {
    save(user.id, Some(id), input).await?;
    Ok(Redirect::to("/community").with("status", "Post updated."))
}

async fn save(owner: u64, id: Option<i64>, input: UpdateInput) -> laravel::Result<()> {
    input.validate_audience()?;
    let UpdateInput {
        content,
        visibility,
        image,
    } = input;
    let (mime, bytes) = match image {
        Some(image) => {
            let (mime, bytes) = raster(image).await?;
            (Some(mime), Some(bytes))
        }
        None => (None, None),
    };
    let content = content.unwrap_or_default();
    if content.trim().is_empty() && bytes.is_none() {
        let has_photo = if let Some(id) = id {
            db::query!(
                "SELECT featured_image IS NOT NULL FROM posts WHERE id={id} AND author_id={owner}
                AND kind='update' AND status='published'"
            )
            .scalar::<bool>()
            .await?
            .ok_or_else(|| laravel::abort(404))?
        } else {
            false
        };
        if !has_photo {
            invalid!(content => "Write an update or attach a photo.");
        }
    }
    let excerpt: String = content.chars().take(160).collect();
    let title: String = content
        .lines()
        .next()
        .unwrap_or("Community post")
        .chars()
        .take(100)
        .collect();
    if let Some(id) = id {
        let changed = db::query!("UPDATE posts SET content={content},visibility={visibility},title={title},excerpt={excerpt},
            featured_image=coalesce({bytes}::bytea,featured_image),image_type=coalesce({mime}::text,image_type),updated_at=now()
            WHERE id={id} AND author_id={owner} AND kind='update' AND status='published'").update().await?;
        if changed == 0 {
            return Err(laravel::abort(404));
        }
    } else {
        db::query!("INSERT INTO posts(author_id,title,slug,excerpt,content,kind,visibility,status,published_at,featured_image,image_type)
            VALUES({owner},{title},gen_random_uuid()::text,{excerpt},{content},'update',{visibility},'published',now(),{bytes},{mime})")
            .insert().await?;
    }
    Ok(())
}

pub async fn delete_post(user: Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let owner = user.id;
    let changed = db::query!(
        "UPDATE posts SET status='archived',updated_at=now()
        WHERE id={id} AND author_id={owner} AND kind='update' AND status='published'"
    )
    .update()
    .await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::to("/community").with("status", "Post removed from the feed."))
}
