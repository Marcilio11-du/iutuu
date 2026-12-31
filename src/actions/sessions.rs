use std::time::Duration;

use laravel::db::{self, col, values};
use laravel::now;

const MAX_ACTIVE_SESSIONS: u64 = 2;

pub async fn enforce_limit(user_id: u64, session_id: &str) -> laravel::Result<()> {
    let user_id = user_id as i64;
    let lifetime: Duration = *laravel::config().session.lifetime;
    let cutoff = now()
        .timestamp()
        .checked_sub(lifetime)
        .unwrap_or(laravel::time::Timestamp::MIN);

    db::transaction(async |_| {
        db::table("users")
            .filter(col("id").eq(user_id))
            .select(["id"])
            .lock_for_update()
            .first::<(i64,)>()
            .await?;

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
