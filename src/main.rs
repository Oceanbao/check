use axum::{
    routing::get,
    Router,
};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    // Build our application with a single route
    let app = Router::new().route("/check", get(check_handler));

    // Run it on localhost:3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("Server running on http://localhost:3000");
    
    axum::serve(listener, app).await.unwrap();
}

async fn check_handler() -> &'static str {
    // Sleep for 2 seconds
    sleep(Duration::from_secs(2)).await;
    "hello world"
}
