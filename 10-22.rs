// src/main.rs

use router::Router;
use database::PostgresDatabase;
use auth::Authenticator;
use jobs::JobProcessor;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_pool = create_db_pool().await?;
    let database = PostgresDatabase::new(db_pool);

    let authenticator = Authenticator::new(database.clone());
    let job_processor = JobProcessor::new(database.clone());

    let router = Router::new(database, authenticator, job_processor);

    let addr = ([127, 0, 0, 1], 3000).into();
    let server = router.into_server(addr);

    println!("Server running on {}", addr);
    server.await?;

    Ok(())
}
