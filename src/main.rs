mod proxmox;
mod metrics;

use actix_web::{web, App, HttpResponse, HttpServer, middleware::Logger};
use anyhow::Result;
use clap::Parser;
use log::info;
use prometheus::{Encoder, Registry, TextEncoder};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time;

use crate::proxmox::ProxmoxClient;
use crate::metrics::Metrics;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Config {
    /// Proxmox VE server URL
    #[arg(long, env = "PROXMOX_URL", default_value = "https://192.168.1.25:8006")]
    proxmox_url: String,
    
    /// Proxmox username (e.g., root@pam or user@pve)
    #[arg(long, env = "PROXMOX_USERNAME")]
    username: String,
    
    /// Proxmox password
    #[arg(long, env = "PROXMOX_PASSWORD")]
    password: String,
    
    /// Metrics port
    #[arg(long, env = "METRICS_PORT", default_value = "9221")]
    metrics_port: u16,
    
    /// Poll interval in seconds
    #[arg(long, env = "POLL_INTERVAL", default_value = "30")]
    poll_interval: u64,
    
    /// Log level
    #[arg(long, env = "LOG_LEVEL", default_value = "info")]
    log_level: String,
    
    /// Verify SSL certificates
    #[arg(long, env = "VERIFY_SSL", default_value = "true")]
    verify_ssl: bool,
}

#[derive(Clone)]
struct AppState {
    registry: Registry,
    metrics: Arc<Metrics>,
}

async fn metrics_handler(data: web::Data<AppState>) -> HttpResponse {
    let encoder = TextEncoder::new();
    let metric_families = data.registry.gather();
    let mut buffer = Vec::new();
    encoder.encode(&metric_families, &mut buffer).unwrap();
    
    HttpResponse::Ok()
        .content_type("text/plain; version=0.0.4")
        .body(buffer)
}

async fn poll_proxmox(
    client: Arc<Mutex<ProxmoxClient>>,
    metrics: Arc<Metrics>,
    config: Arc<Config>,
) {
    let mut interval = time::interval(Duration::from_secs(config.poll_interval));
    
    loop {
        interval.tick().await;
        
        // Clone to release lock quickly
        let client_clone = {
            let client_guard = client.lock().unwrap();
            (*client_guard).clone()
        };
        
        // Get cluster resources (VMs, containers, nodes)
        match client_clone.get_cluster_resources().await {
            Ok(resources) => {
                metrics.update_resources(&resources);
                
                // Get unique nodes for storage queries
                let nodes: Vec<String> = resources
                    .iter()
                    .filter(|r| r.resource_type == "node")
                    .map(|r| r.node.clone())
                    .collect();
                
                // Get storage status for each node
                for node in nodes {
                    match client_clone.get_storage_status(&node).await {
                        Ok(storages) => {
                            metrics.update_storage(&node, &storages);
                        }
                        Err(e) => {
                            log::error!("Failed to get storage status for node {}: {}", node, e);
                        }
                    }
                }
            }
            Err(e) => {
                log::error!("Failed to get cluster resources: {}", e);
                
                // Try to re-authenticate
                let username = config.username.clone();
                let password = config.password.clone();
                
                let mut new_client = ProxmoxClient::new(&config.proxmox_url, config.verify_ssl).unwrap();
                if let Ok(()) = new_client.login(&username, &password).await {
                    let mut client_guard = client.lock().unwrap();
                    *client_guard = new_client;
                } else {
                    log::error!("Failed to re-authenticate");
                }
            }
        }
        
        // Get backup jobs
        match client_clone.get_backup_jobs().await {
            Ok(jobs) => {
                metrics.update_backup_jobs(&jobs);
            }
            Err(e) => {
                log::warn!("Failed to get backup jobs: {}", e);
                // Non-critical, continue
            }
        }
    }
}

#[actix_web::main]
async fn main() -> Result<()> {
    let config = Config::parse();
    
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(&config.log_level))
        .init();
    
    info!("Starting Proxmox Exporter v{}", env!("CARGO_PKG_VERSION"));
    
    // Create Prometheus registry
    let registry = Registry::new();
    let metrics = Arc::new(Metrics::new(&registry)?);
    
    // Create Proxmox client
    let mut proxmox_client = ProxmoxClient::new(&config.proxmox_url, config.verify_ssl)?;
    
    // Authenticate
    info!("Authenticating with Proxmox VE at {}", config.proxmox_url);
    proxmox_client.login(&config.username, &config.password).await?;
    info!("Authentication successful");
    
    let client = Arc::new(Mutex::new(proxmox_client));
    let config = Arc::new(config);
    
    // Start polling task
    {
        let client = client.clone();
        let metrics = metrics.clone();
        let config = config.clone();
        tokio::spawn(async move {
            poll_proxmox(client, metrics, config).await;
        });
    }
    
    let app_state = AppState {
        registry: registry.clone(),
        metrics: metrics.clone(),
    };
    
    // Start HTTP server
    info!("Starting metrics server on port {}", config.metrics_port);
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(Logger::default())
            .route("/metrics", web::get().to(metrics_handler))
            .route("/", web::get().to(|| async { 
                HttpResponse::Ok().body("Proxmox Exporter\n\nMetrics available at /metrics\n") 
            }))
    })
    .bind(("0.0.0.0", config.metrics_port))?
    .run()
    .await?;
    
    Ok(())
}
