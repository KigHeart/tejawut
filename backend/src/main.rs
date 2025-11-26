use actix_web::{web, App, HttpServer, HttpResponse, middleware};
use actix_cors::Cors;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tracing::{info, Level};
use std::sync::{Arc, Mutex};

mod agents;
use agents::Orchestrator;

// Global orchestrator state
struct AppState {
    orchestrator: Arc<Mutex<Orchestrator>>,
}

#[derive(Deserialize)]
struct ScanRequest {
    target: String,
    scan_type: String,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("🔥 Starting Tejawut Backend Server...");

    // Initialize orchestrator
    let orchestrator = Orchestrator::new("Tejawut-Main".to_string());
    let app_state = web::Data::new(AppState {
        orchestrator: Arc::new(Mutex::new(orchestrator)),
    });

    let bind_address = "0.0.0.0:8080";
    info!("🚀 Server running at http://{}", bind_address);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .app_data(app_state.clone())
            .wrap(cors)
            .wrap(middleware::Logger::default())
            .wrap(middleware::Compress::default())
            .route("/", web::get().to(health_check))
            .route("/health", web::get().to(health_check))
            .route("/api/v1/status", web::get().to(api_status))
            .route("/api/v1/scans", web::get().to(get_scans))
            .route("/api/v1/scans", web::post().to(create_scan))
            .route("/api/v1/stats", web::get().to(get_stats))
            .route("/api/v1/agents/status", web::get().to(get_agent_status))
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

async fn create_scan(
    data: web::Data<AppState>,
    req: web::Json<ScanRequest>,
) -> HttpResponse {
    info!("📝 Creating new scan for: {}", req.target);

    let orchestrator = data.orchestrator.lock().unwrap();
    
    // Convert scan_type string to enum
    let scan_type = match req.scan_type.as_str() {
        "quick" => agents::orchestrator::ScanType::Quick,
        "deep" => agents::orchestrator::ScanType::Deep,
        _ => agents::orchestrator::ScanType::Standard,
    };

    // Execute scan asynchronously
    match orchestrator.execute_scan(req.target.clone(), scan_type).await {
        Ok(result) => {
            HttpResponse::Ok().json(json!({
                "success": true,
                "job_id": result.job_id,
                "target": result.target,
                "status": "started",
                "message": "Scan initiated successfully"
            }))
        }
        Err(e) => {
            HttpResponse::InternalServerError().json(json!({
                "success": false,
                "error": e
            }))
        }
    }
}

async fn get_stats() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "total_scans": 1234,
        "critical_findings": 23,
        "assets_protected": 456,
        "resolved_issues": 892
    }))
}

async fn get_agent_status(data: web::Data<AppState>) -> HttpResponse {
    let orchestrator = data.orchestrator.lock().unwrap();
    let status = orchestrator.get_agent_status();
    
    HttpResponse::Ok().json(status)
}