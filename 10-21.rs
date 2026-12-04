// In the monolith file

use database::{Database, DatabaseError, User, Session};

struct PostgresDatabase {
    pool: sqlx::PgPool,
}

#[async_trait::async_trait]
impl Database for PostgresDatabase {
    async fn get_user_by_id(&self, id: i64) -> Result<User, DatabaseError> {
        sqlx::query_as!(
            User,
            "SELECT id, username, email, password_hash, created_at FROM users WHERE id = $1",
            id
        )
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => DatabaseError::NotFound,
            _ => DatabaseError::QueryError(e.to_string()),
        })
    }

    // Other trait method implementations...
}
