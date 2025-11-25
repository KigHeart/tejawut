use actix_web::{web, App, HttpServer, HttpResponse, middleware};
use tracing::{info, Level};
use tracing_subscriber;

mod api;
mod agents;
mod core;
mod models;
mod utils;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("🔥 Starting Tejawut Backend Server...");

    let bind_address = "0.0.0.0:8080";
    
    info!("🚀 Server running at http://{}", bind_address);

    HttpServer::new(|| {
        App::new()
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            .route("/", web::get().to(health_check))
            .route("/health", web::get().to(health_check))
            .route("/api/v1/status", web::get().to(api_status))
    })
    .bind(bind_address)?
    .run()
    .await
}

async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "tejawut-backend",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn api_status() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "operational",
        "agents": {
            "discovery": "ready",
            "recon": "ready",
            "attack": "ready",
            "verification": "ready",
            "reporting": "ready"
        }
    }))
}
