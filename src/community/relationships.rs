use laravel::{auth::Authenticated, db, inertia::Page, prelude::*};

use super::{decode, page};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct RelationshipInput {
    #[validate(required, max_length(16))]
    action: String,
    #[validate(max_length(1000))]
    reason: Option<String>,
}

pub async fn relationship(
    user: Authenticated<User>,
    Params(username): Params<String>,
    Valid(input): Valid<RelationshipInput>,
) -> laravel::Result<Redirect> {
    let viewer = user.id as i64;
    let action = input.action;
    db::transaction(async |tx| {
        let target = db::query!(tx, "SELECT id FROM users WHERE username={username} AND id<>{viewer} AND status='active'")
            .scalar::<i64>().await?.ok_or_else(|| laravel::abort(404))?;
        db::query!(tx,"SELECT id FROM users WHERE id IN ({viewer},{target}) ORDER BY id FOR UPDATE").select().await?;
        match action.as_str() {
            "follow" => {
                let allowed = db::query!(tx,"SELECT members_can_connect({viewer},{target})").scalar::<bool>().await?;
                if allowed != Some(true) { return Err(laravel::abort(404)); }
                let changed = db::query!(tx,"INSERT INTO follows(follower_id,followed_id) VALUES({viewer},{target}) ON CONFLICT DO NOTHING").update().await?;
                if changed > 0 {
                    let message = format!("{} followed you.", user.name);
                    db::query!(tx,"INSERT INTO notifications(user_id,message) VALUES({target},{message})").insert().await?;
                }
            }
            "unfollow" => {
                db::query!(tx,"DELETE FROM follows WHERE follower_id={viewer} AND followed_id={target}").delete().await?;
            }
            "block" => {
                db::query!(tx,"INSERT INTO blocks(blocker_id,blocked_id) VALUES({viewer},{target}) ON CONFLICT DO NOTHING").insert().await?;
                db::query!(tx,"DELETE FROM follows WHERE (follower_id={viewer} AND followed_id={target}) OR (follower_id={target} AND followed_id={viewer})").delete().await?;
            }
            "unblock" => {
                db::query!(tx,"DELETE FROM blocks WHERE blocker_id={viewer} AND blocked_id={target}").delete().await?;
            }
            "report" => {
                let reason = input.reason.as_deref().map(str::trim).filter(|reason| !reason.is_empty()).ok_or_else(|| laravel::abort(422))?;
                db::query!(tx,"INSERT INTO member_reports(reporter_id,subject_id,reason) VALUES({viewer},{target},{reason}) ON CONFLICT DO NOTHING")
                    .insert().await?;
            }
            _ => return Err(laravel::abort(422)),
        }
        Ok(())
    }).await?;
    Ok(if action == "block" {
        Redirect::to("/community")
    } else {
        Redirect::back()
    }
    .with(
        "status",
        if action == "report" {
            "Report submitted."
        } else {
            "Relationship updated."
        },
    ))
}

#[laravel::query]
pub struct ReportFilters {
    before: Option<i64>,
}

pub async fn reports(user: Authenticated<User>, Query(filters): Query<ReportFilters>) -> laravel::Result<Page> {
    if user.role != "admin" {
        return Err(laravel::abort(403));
    }
    let offset = filters.before.unwrap_or(0).clamp(0, 10_000);
    let data = db::query!("SELECT coalesce(jsonb_agg(to_jsonb(r)),'[]')::text FROM (
        SELECT reporter_id,subject_id, reporter.name AS reporter, subject.name AS subject, r.reason,r.status,r.created_at
        FROM member_reports r JOIN users reporter ON reporter.id=r.reporter_id JOIN users subject ON subject.id=r.subject_id
        ORDER BY r.created_at DESC,r.reporter_id,r.subject_id LIMIT 21 OFFSET {offset}
    ) r").scalar::<String>().await?;
    let mut rows = decode(data)?;
    let more = rows.as_array_mut().is_some_and(|items| {
        let more = items.len() > 20;
        items.truncate(20);
        more
    });
    Ok(page(
        "Member reports",
        "reports",
        serde_json::json!({"reports":rows,"before":more.then_some(offset+20)}),
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ReviewReport {
    #[validate(required, max_length(12))]
    status: String,
    #[validate(required, max_length(1000))]
    reason: String,
}

pub async fn review_report(
    user: Authenticated<User>,
    Params((reporter, subject)): Params<(i64, i64)>,
    Valid(input): Valid<ReviewReport>,
) -> laravel::Result<Redirect> {
    if user.role != "admin" {
        return Err(laravel::abort(403));
    }
    let actor = user.id;
    let ReviewReport { status, reason } = input;
    if !matches!(status.as_str(), "resolved" | "dismissed") {
        return Err(laravel::abort(422));
    }
    let changed = db::query!("WITH updated AS (
        UPDATE member_reports SET status={status} WHERE reporter_id={reporter} AND subject_id={subject} AND status='open' RETURNING 1
    ) INSERT INTO audit_logs(admin_id,resource,target_id,action,reason,previous_state,new_state)
        SELECT {actor},'member_report',{subject},'review',{reason},jsonb_build_object('status','open','reporter_id',{reporter}::bigint),
        jsonb_build_object('status',{status}::text) FROM updated").update().await?;
    if changed == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::back().with("status", "Report reviewed."))
}
