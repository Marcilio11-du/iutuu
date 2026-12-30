use std::time::Duration;

use laravel::db::{self, col, values};
use laravel::errors::Status;
use laravel::now;

const MAX_ACTIVE_SESSIONS: u64 = 2;

#[derive(Debug, thiserror::Error, Status)]
pub enum SessionError {
    #[error("Esta conta está desactivada. Fala com o administrador.")]
    #[status(403)]
    AccountInactive,
}

pub async fn revoke_all(user_id: u64) -> laravel::Result<()> {
    let user_id = user_id as i64;
    let timestamp = now().timestamp();

    db::transaction(async |_| {
        db::table("sessions")
            .filter(col("user_id").eq(user_id) & col("revoked_at").is_null())
            .update(values! {
                revoked_at: timestamp,
                payload: "{}",
            })
            .await?;

        // Passwords::reset schedules destroy_others, which deletes the user's rows at the
        // end of the request. Detach the tombstones so the revoked notice reaches the device.
        db::table("sessions")
            .filter(col("user_id").eq(user_id))
            .update(values! { user_id: None::<i64> })
            .await?;

        Ok(())
    })
    .await
}

pub async fn enforce_limit(user_id: u64, session_id: &str) -> laravel::Result<()> {
    let user_id = user_id as i64;
    let lifetime: Duration = *laravel::config().session.lifetime;
    let cutoff = now()
        .timestamp()
        .checked_sub(lifetime)
        .unwrap_or(laravel::time::Timestamp::MIN);

    db::transaction(async |_| {
        let locked = db::table("users")
            .filter(col("id").eq(user_id))
            .select(["active"])
            .lock_for_update()
            .first::<(bool,)>()
            .await?;
        if !matches!(locked, Some((true,))) {
            return Err(SessionError::AccountInactive.into());
        }

        // The current session row is written below, so only the other live sessions take slots.
        let active = db::table("sessions").filter(
            col("user_id").eq(user_id)
                & col("revoked_at").is_null()
                & col("id").ne(session_id)
                & col("last_activity").ge(cutoff),
        );
        let excess = active.count().await?.saturating_sub(MAX_ACTIVE_SESSIONS - 1);

        if excess > 0 {
            let oldest: Vec<String> = active
                .order_by(col("created_at").asc())
                .order_by(col("id").asc())
                .limit(excess)
                .pluck("id")
                .await?;

            for id in oldest {
                db::table("sessions")
                    .filter(col("id").eq(&id))
                    .update(values! {
                        revoked_at: now().timestamp(),
                        payload: "{}",
                    })
                    .await?;
            }
        }

        let timestamp = now().timestamp();
        db::table("sessions")
            .upsert(
                values! {
                    id: session_id,
                    user_id: user_id,
                    payload: "{}",
                    last_activity: timestamp,
                    created_at: timestamp,
                },
                ["id"],
                ["user_id", "payload", "last_activity"],
            )
            .await?;

        Ok(())
    })
    .await
}
