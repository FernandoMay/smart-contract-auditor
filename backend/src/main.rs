use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use actix_cors::Cors;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;

#[derive(Debug, Serialize, Deserialize)]
struct AuditRequest {
    contract_name: String,
    source_code: String,
    language: String,
    fuzzing_enabled: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct AuditResponse {
    audit_id: String,
    status: String,
    created_at: String,
}

#[get("/health")]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
}

#[post("/audit")]
async fn create_audit(req: web::Json<AuditRequest>) -> impl Responder {
    let audit_id = Uuid::new_v4().to_string();
    let response = AuditResponse {
        audit_id,
        status: "pending".to_string(),
        created_at: Utc::now().to_rfc3339(),
    };
    
    println!("Nueva solicitud de auditoría recibida para: {}", req.contract_name);
    
    HttpResponse::Accepted().json(response)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Iniciando servidor backend en http://127.0.0.1:8080");
    
    HttpServer::new(|| {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header();
            
        App::new()
            .wrap(cors)
            .service(health_check)
            .service(create_audit)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
