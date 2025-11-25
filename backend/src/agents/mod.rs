pub mod discovery;
pub mod recon;
pub mod attack;
pub mod verification;
pub mod reporting;
pub mod orchestrator;

use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentType {
    Discovery,
    Recon,
    Attack,
    Verification,
    Reporting,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentStatus {
    Idle,
    Running,
    Completed,
    Failed,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTask {
    pub id: String,
    pub agent_type: AgentType,
    pub target: String,
    pub parameters: serde_json::Value,
    pub status: AgentStatus,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}

pub trait Agent {
    fn execute(&self, task: &AgentTask) -> Result<AgentResult, AgentError>;
    fn validate(&self, task: &AgentTask) -> bool;
    fn get_type(&self) -> AgentType;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResult {
    pub task_id: String,
    pub findings: Vec<Finding>,
    pub metadata: serde_json::Value,
    pub execution_time: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub severity: Severity,
    pub title: String,
    pub description: String,
    pub evidence: Vec<String>,
    pub remediation: Option<String>,
    pub cvss_score: Option<f32>,
    pub cve_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("Execution failed: {0}")]
    ExecutionFailed(String),
    
    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),
    
    #[error("Timeout exceeded")]
    Timeout,
    
    #[error("Tool not found: {0}")]
    ToolNotFound(String),
}

impl fmt::Display for AgentType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgentType::Discovery => write!(f, "Discovery"),
            AgentType::Recon => write!(f, "Reconnaissance"),
            AgentType::Attack => write!(f, "Attack"),
            AgentType::Verification => write!(f, "Verification"),
            AgentType::Reporting => write!(f, "Reporting"),
        }
    }
}
