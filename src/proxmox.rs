use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct ProxmoxClient {
    client: Client,
    base_url: String,
    auth_cookie: Option<String>,
    csrf_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AuthResponse {
    data: AuthData,
}

#[derive(Debug, Deserialize)]
pub struct AuthData {
    ticket: String,
    #[serde(rename = "CSRFPreventionToken")]
    csrf_prevention_token: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Resource {
    pub id: String,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub node: String,
    pub status: String,
    pub name: Option<String>,
    pub vmid: Option<u32>,
    
    // Resource usage
    pub cpu: Option<f64>,
    pub maxcpu: Option<u32>,
    pub mem: Option<u64>,
    pub maxmem: Option<u64>,
    pub disk: Option<u64>,
    pub maxdisk: Option<u64>,
    pub diskread: Option<u64>,
    pub diskwrite: Option<u64>,
    pub netin: Option<u64>,
    pub netout: Option<u64>,
    pub uptime: Option<u64>,
    
    // Storage specific
    pub content: Option<String>,
    pub storage: Option<String>,
    pub shared: Option<u8>,
}

#[derive(Debug, Deserialize)]
pub struct NodeStatus {
    pub node: String,
    pub status: String,
    pub cpu: f64,
    pub maxcpu: u32,
    pub mem: u64,
    pub maxmem: u64,
    pub disk: u64,
    pub maxdisk: u64,
    pub uptime: u64,
    pub level: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct StorageStatus {
    pub storage: String,
    pub content: String,
    pub active: u8,
    pub enabled: u8,
    pub used: u64,
    pub total: u64,
    pub avail: u64,
    #[serde(rename = "type")]
    pub storage_type: String,
}

#[derive(Debug, Deserialize)]
pub struct BackupJob {
    pub id: String,
    /// Enabled status (1 = enabled, 0 = disabled)
    #[serde(default)]
    pub enabled: u8,
    pub schedule: String,
    pub vmid: Option<String>,
    pub node: Option<String>,
    /// Next scheduled run timestamp (unix epoch)
    #[serde(rename = "next-run")]
    pub next_run: Option<i64>,
    pub storage: Option<String>,
    pub mode: Option<String>,
}

impl ProxmoxClient {
    pub fn new(base_url: &str, verify_ssl: bool) -> Result<Self> {
        let client = Client::builder()
            .danger_accept_invalid_certs(!verify_ssl)
            .timeout(Duration::from_secs(30))
            .build()?;
        
        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            auth_cookie: None,
            csrf_token: None,
        })
    }
    
    pub async fn login(&mut self, username: &str, password: &str) -> Result<()> {
        let url = format!("{}/api2/json/access/ticket", self.base_url);
        
        let params = [
            ("username", username),
            ("password", password),
        ];
        
        let response = self.client
            .post(&url)
            .form(&params)
            .send()
            .await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Authentication failed: {}", response.status());
        }
        
        let auth_data: AuthResponse = response.json().await?;
        self.auth_cookie = Some(format!("PVEAuthCookie={}", auth_data.data.ticket));
        self.csrf_token = Some(auth_data.data.csrf_prevention_token);
        
        Ok(())
    }
    
    pub async fn get_cluster_resources(&self) -> Result<Vec<Resource>> {
        let url = format!("{}/api2/json/cluster/resources", self.base_url);
        
        let response = self.client
            .get(&url)
            .header("Cookie", self.auth_cookie.as_ref().unwrap())
            .send()
            .await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to get resources: {}", response.status());
        }
        
        #[derive(Deserialize)]
        struct ResponseWrapper {
            data: Vec<Resource>,
        }
        
        let wrapper: ResponseWrapper = response.json().await?;
        Ok(wrapper.data)
    }
    
    pub async fn get_node_status(&self, node: &str) -> Result<NodeStatus> {
        let url = format!("{}/api2/json/nodes/{}/status", self.base_url, node);
        
        let response = self.client
            .get(&url)
            .header("Cookie", self.auth_cookie.as_ref().unwrap())
            .send()
            .await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to get node status: {}", response.status());
        }
        
        #[derive(Deserialize)]
        struct ResponseWrapper {
            data: NodeStatus,
        }
        
        let wrapper: ResponseWrapper = response.json().await?;
        Ok(wrapper.data)
    }
    
    pub async fn get_storage_status(&self, node: &str) -> Result<Vec<StorageStatus>> {
        let url = format!("{}/api2/json/nodes/{}/storage", self.base_url, node);
        
        let response = self.client
            .get(&url)
            .header("Cookie", self.auth_cookie.as_ref().unwrap())
            .send()
            .await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to get storage status: {}", response.status());
        }
        
        #[derive(Deserialize)]
        struct ResponseWrapper {
            data: Vec<StorageStatus>,
        }
        
        let wrapper: ResponseWrapper = response.json().await?;
        Ok(wrapper.data)
    }
    
    pub async fn get_backup_jobs(&self) -> Result<Vec<BackupJob>> {
        let url = format!("{}/api2/json/cluster/backup", self.base_url);
        
        let response = self.client
            .get(&url)
            .header("Cookie", self.auth_cookie.as_ref().unwrap())
            .send()
            .await?;
        
        if !response.status().is_success() {
            anyhow::bail!("Failed to get backup jobs: {}", response.status());
        }
        
        #[derive(Deserialize)]
        struct ResponseWrapper {
            data: Vec<BackupJob>,
        }
        
        let wrapper: ResponseWrapper = response.json().await?;
        Ok(wrapper.data)
    }
}