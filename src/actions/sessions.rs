use laravel::db::{self, col, values};
use laravel::now;

const MAX_ACTIVE_SESSIONS: u64 = 2;

pub async fn enforce_limit(user_id: u64, session_id: &str) -> laravel::Result<()> {
    let user_id = user_id as i64;

    db::transaction(async |_| {
        db::table("users")
            .filter(col("id").eq(user_id))
            .select(["id"])
            .lock_for_update()
            .first::<(i64,)>()
            .await?;

        let active = db::table("sessions").filter(col("user_id").eq(user_id) & col("revoked_at").is_null());
        let current_is_active = db::table("sessions")
            .filter(col("id").eq(session_id) & col("user_id").eq(user_id) & col("revoked_at").is_null())
            .exists()
            .await?;
        let count = active.count().await?;
        let allowed = if current_is_active {
            MAX_ACTIVE_SESSIONS
        } else {
            MAX_ACTIVE_SESSIONS - 1
        };
        let excess = count.saturating_sub(allowed);

        if excess > 0 {
            let oldest: Vec<String> = active
                .filter(col("id").ne(session_id))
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
