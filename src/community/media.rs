use crate::models::User;
use laravel::{auth::Authenticated, db, http::UploadedFile, prelude::*};

pub(crate) async fn raster(file: UploadedFile) -> laravel::Result<(&'static str, Vec<u8>)> {
    let mime = match file.extension() {
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        _ => return Err(laravel::abort(422)),
    };
    Ok((mime, file.bytes().await?))
}

fn slot(value: &str) -> laravel::Result<()> {
    if !matches!(value, "avatar" | "cover") {
        return Err(laravel::abort(404));
    }
    Ok(())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileImageInput {
    #[validate(required, image, max_kilobytes(2048))]
    image: UploadedFile,
}

pub async fn upload_profile_image(
    user: Authenticated<User>,
    Params(slot_name): Params<String>,
    Valid(input): Valid<ProfileImageInput>,
) -> laravel::Result<Redirect> {
    slot(&slot_name)?;
    let (mime, bytes) = raster(input.image).await?;
    let id = user.id;
    db::query!(
        "INSERT INTO profile_images(user_id,slot,content_type,image) VALUES({id},{slot_name},{mime},{bytes})
        ON CONFLICT(user_id,slot) DO UPDATE SET content_type=excluded.content_type,image=excluded.image"
    )
    .insert()
    .await?;
    Ok(Redirect::back().with("status", "Profile image updated."))
}

pub async fn profile_image(
    user: Authenticated<User>,
    Params((id, slot_name)): Params<(i64, String)>,
) -> laravel::Result<Response> {
    slot(&slot_name)?;
    let viewer = user.id;
    let row = db::query!(
        "SELECT image,content_type FROM profile_images JOIN users ON users.id=user_id
        WHERE user_id={id} AND slot={slot_name} AND users.status='active' AND members_can_connect({viewer},{id})"
    )
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    let image = row.try_get::<Vec<u8>>("image")?;
    let mime = row.try_get::<String>("content_type")?;
    Ok((
        [("content-type", mime.as_str()), ("x-content-type-options", "nosniff")],
        image,
    )
        .into_response())
}
