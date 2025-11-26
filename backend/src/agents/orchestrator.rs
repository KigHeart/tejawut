use serde::{Deserialize, Serialize};
use crate::agents::{DiscoveryAgent, ReconAgent, AttackAgent, VerificationAgent, ReportingAgent};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Orchestrator {
    pub id: String,
    pub name: String,
    pub discovery_agent: DiscoveryAgent,
    pub recon_agent: ReconAgent,
    pub verification_agent: VerificationAgent,
    pub reporting_agent: ReportingAgent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanJob {
    pub id: String,
    pub target: String,
    pub scan_type: ScanType,
    pub status: JobStatus,
    pub progress: u8,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScanType {
    Quick,
    Standard,
    Deep,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub job_id: String,
    pub target: String,
    pub discovery_results: Option<String>,
    pub recon_results: Option<String>,
    pub findings: Vec<String>,
    pub report_id: Option<String>,
    pub completed_at: String,
}

impl Orchestrator {
    pub fn new(name: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.clone(),
            discovery_agent: DiscoveryAgent::new(format!("{}-discovery", name)),
            recon_agent: ReconAgent::new(format!("{}-recon", name)),
            verification_agent: VerificationAgent::new(format!("{}-verification", name)),
            reporting_agent: ReportingAgent::new(format!("{}-reporting", name)),
        }
    }

    pub async fn execute_scan(&self, target: String, scan_type: ScanType) -> Result<ScanResult, String> {
        tracing::info!("🚀 Starting scan for target: {}", target);

        let job_id = uuid::Uuid::new_v4().to_string();
        
        // Phase 1: Discovery
        tracing::info!("📡 Phase 1: Discovery");
        let discovery_result = self.discovery_agent
            .scan_host(target.clone())
            .await
            .map_err(|e| format!("Discovery failed: {}", e))?;

        // Phase 2: Reconnaissance
        tracing::info!("🔍 Phase 2: Reconnaissance");
        let recon_result = self.recon_agent
            .run_recon(target.clone())
            .await
            .map_err(|e| format!("Recon failed: {}", e))?;

        // Phase 3: Verification (simulated findings)
        tracing::info!("✅ Phase 3: Verification");
        let findings = vec![
            "SQL Injection in login form".to_string(),
            "XSS vulnerability in search".to_string(),
        ];

        // Phase 4: Reporting
        tracing::info!("📝 Phase 4: Generating Report");
        let report_findings = vec![
            crate::agents::reporting::ReportFinding {
                id: uuid::Uuid::new_v4().to_string(),
                title: "SQL Injection".to_string(),
                severity: "critical".to_string(),
                cvss_score: 9.8,
                description: "SQL injection vulnerability found in login form".to_string(),
                impact: "Unauthorized database access possible".to_string(),
                remediation: "Use parameterized queries".to_string(),
                references: vec!["OWASP Top 10".to_string()],
            }
        ];

        let report = self.reporting_agent.generate_report(
            target.clone(),
            report_findings,
        );

        tracing::info!("✨ Scan completed for: {}", target);

        Ok(ScanResult {
            job_id,
            target,
            discovery_results: Some(format!("{} hosts found", discovery_result.hosts_found)),
            recon_results: Some(format!("{} services detected", recon_result.services_found)),
            findings,
            report_id: Some(report.id),
            completed_at: chrono::Utc::now().to_rfc3339(),
        })
    }

    pub fn get_agent_status(&self) -> AgentStatus {
        AgentStatus {
            discovery: "ready".to_string(),
            recon: "ready".to_string(),
            attack: "ready".to_string(),
            verification: "ready".to_string(),
            reporting: "ready".to_string(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AgentStatus {
    pub discovery: String,
    pub recon: String,
    pub attack: String,
    pub verification: String,
    pub reporting: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_orchestrator() {
        let orchestrator = Orchestrator::new("TestOrch".to_string());
        let result = orchestrator.execute_scan(
            "example.com".to_string(),
            ScanType::Quick,
        ).await;
        
        assert!(result.is_ok());
    }
}