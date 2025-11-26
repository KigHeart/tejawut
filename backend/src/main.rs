use actix_web::{web, App, HttpServer, HttpResponse, middleware};
use actix_cors::Cors;
use serde_json::json;
use tracing::{info, Level};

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
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            .route("/", web::get().to(health_check))
            .route("/health", web::get().to(health_check))
            .route("/api/v1/status", web::get().to(api_status))
            .route("/api/v1/scans", web::get().to(get_scans))
            .route("/api/v1/stats", web::get().to(get_stats))
    })
    .bind(bind_address)?
    .run()
    .await
}

async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "status": "healthy",
        "service": "tejawut-backend",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn api_status() -> HttpResponse {
    HttpResponse::Ok().json(json!({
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

async fn get_scans() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "scans": [
            {
                "id": 1,
                "target": "api.example.com",
                "status": "running",
                "progress": 65,
                "agent": "Discovery"
            },
            {
                "id": 2,
                "target": "web.example.com",
                "status": "completed",
                "progress": 100,
                "agent": "Recon"
            }
        ]
    }))
}

async fn get_stats() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "total_scans": 1234,
        "critical_findings": 23,
        "assets_protected": 456,
        "resolved_issues": 892
    }))
}