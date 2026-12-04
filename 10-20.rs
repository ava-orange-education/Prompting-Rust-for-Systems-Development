// src/database.rs

use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub user_id: i64,
    pub expires_at: i64,
}

#[derive(Debug)]
pub enum DatabaseError {
    ConnectionError(String),
    QueryError(String),
    NotFound,
    Conflict(String),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DatabaseError::ConnectionError(msg) =>
                write!(f, "Database connection error: {}", msg),
            DatabaseError::QueryError(msg) =>
                write!(f, "Query error: {}", msg),
            DatabaseError::NotFound =>
                write!(f, "Record not found"),
            DatabaseError::Conflict(msg) =>
                write!(f, "Conflict: {}", msg),
        }
    }
}

impl Error for DatabaseError {}

#[async_trait::async_trait]
pub trait Database: Send + Sync {
    async fn get_user_by_id(&self, id: i64) -> Result<User, DatabaseError>;
    async fn get_user_by_username(&self, username: &str)
        -> Result<User, DatabaseError>;
    async fn create_user(&self, username: &str, email: &str, password_hash: &str)
        -> Result<User, DatabaseError>;

    async fn create_session(&self, user_id: i64, expires_at: i64)
        -> Result<Session, DatabaseError>;
    async fn get_session(&self, session_id: &str)
        -> Result<Session, DatabaseError>;
    async fn delete_session(&self, session_id: &str)
        -> Result<(), DatabaseError>;
}
