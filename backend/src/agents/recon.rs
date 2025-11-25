use super::{Agent, AgentTask, AgentResult, AgentError, AgentType, Finding, Severity};
use serde::{Deserialize, Serialize};
use std::process::Command;
use std::time::Instant;
use tracing::{info, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconAgent {
    pub tools_enabled: Vec<ReconTool>,
    pub timeout: u64,
    pub depth: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReconTool {
    Subfinder,    // Subdomain enumeration
    Amass,        // Network mapping
    Nikto,        // Web server scanner
    WhatWeb,      // Web technology identifier
    Wappalyzer,   // Technology profiler
    DirBuster,    // Directory enumeration
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconResult {
    pub subdomains: Vec<String>,
    pub technologies: Vec<Technology>,
    pub directories: Vec<String>,
    pub vulnerabilities: Vec<Vulnerability>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Technology {
    pub name: String,
    pub version: Option<String>,
    pub category: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vulnerability {
    pub name: String,
    pub description: String,
    pub severity: Severity,
    pub cve: Option<String>,
}

impl ReconAgent {
    pub fn new() -> Self {
        Self {
            tools_enabled: vec![
                ReconTool::Subfinder,
                ReconTool::WhatWeb,
                ReconTool::DirBuster,
            ],
            timeout: 900, // 15 minutes
            depth: 3,
        }
    }

    fn run_subfinder(&self, domain: &str) -> Result<Vec<String>, AgentError> {
        info!("Running subfinder on domain: {}", domain);
        
        let output = Command::new("subfinder")
            .args(&["-d", domain, "-silent"])
            .output()
            .map_err(|e| AgentError::ToolNotFound(format!("subfinder: {}", e)))?;

        if output.status.success() {
            let subdomains = String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(|s| s.to_string())
                .collect();
            Ok(subdomains)
        } else {
            Err(AgentError::ExecutionFailed("subfinder failed".to_string()))
        }
    }

    fn run_whatweb(&self, target: &str) -> Result<Vec<Technology>, AgentError> {
        info!("Running WhatWeb on target: {}", target);
        
        let output = Command::new("whatweb")
            .args(&[target, "--log-json=-"])
            .output()
            .map_err(|e| AgentError::ToolNotFound(format!("whatweb: {}", e)))?;

        if output.status.success() {
            // Parse JSON output
            // Simplified for now
            Ok(vec![])
        } else {
            warn!("WhatWeb execution failed");
            Ok(vec![])
        }
    }

    fn run_nikto(&self, target: &str) -> Result<Vec<Vulnerability>, AgentError> {
        info!("Running Nikto on target: {}", target);
        
        let output = Command::new("nikto")
            .args(&["-h", target, "-Format", "json"])
            .output()
            .map_err(|e| AgentError::ToolNotFound(format!("nikto: {}", e)))?;

        if output.status.success() {
            // Parse Nikto JSON output
            Ok(vec![])
        } else {
            warn!("Nikto execution failed");
            Ok(vec![])
        }
    }

    fn analyze_recon_data(&self, recon_result: &ReconResult) -> Vec<Finding> {
        let mut findings = Vec::new();

        // Subdomain findings
        if recon_result.subdomains.len() > 10 {
            findings.push(Finding {
                id: uuid::Uuid::new_v4().to_string(),
                severity: Severity::Info,
                title: "Large subdomain footprint detected".to_string(),
                description: format!(
                    "Found {} subdomains, indicating a large attack surface",
                    recon_result.subdomains.len()
                ),
                evidence: recon_result.subdomains.iter().take(10).cloned().collect(),
                remediation: Some("Review subdomain exposure and disable unused subdomains".to_string()),
                cvss_score: None,
                cve_ids: vec![],
            });
        }

        // Technology findings
        for tech in &recon_result.technologies {
            if let Some(version) = &tech.version {
                if self.is_outdated_version(&tech.name, version) {
                    findings.push(Finding {
                        id: uuid::Uuid::new_v4().to_string(),
                        severity: Severity::Medium,
                        title: format!("Outdated {} version detected", tech.name),
                        description: format!("Using {} version {}, which may have known vulnerabilities", tech.name, version),
                        evidence: vec![format!("Technology: {} {}", tech.name, version)],
                        remediation: Some(format!("Update {} to the latest version", tech.name)),
                        cvss_score: None,
                        cve_ids: vec![],
                    });
                }
            }
        }

        // Vulnerability findings
        for vuln in &recon_result.vulnerabilities {
            findings.push(Finding {
                id: uuid::Uuid::new_v4().to_string(),
                severity: vuln.severity.clone(),
                title: vuln.name.clone(),
                description: vuln.description.clone(),
                evidence: vec![],
                remediation: None,
                cvss_score: None,
                cve_ids: vuln.cve.as_ref().map(|c| vec![c.clone()]).unwrap_or_default(),
            });
        }

        findings
    }

    fn is_outdated_version(&self, _tech: &str, _version: &str) -> bool {
        // TODO: Implement version checking against CVE databases
        false
    }
}

impl Agent for ReconAgent {
    fn execute(&self, task: &AgentTask) -> Result<AgentResult, AgentError> {
        info!("🔎 Recon Agent starting execution for task: {}", task.id);
        let start = Instant::now();

        let target = &task.target;

        // Determine if target is domain or URL
        let is_domain = !target.starts_with("http");

        let mut recon_result = ReconResult {
            subdomains: vec![],
            technologies: vec![],
            directories: vec![],
            vulnerabilities: vec![],
        };

        // Run subdomain enumeration if it's a domain
        if is_domain && self.tools_enabled.contains(&ReconTool::Subfinder) {
            match self.run_subfinder(target) {
                Ok(subdomains) => recon_result.subdomains = subdomains,
                Err(e) => warn!("Subfinder failed: {}", e),
            }
        }

        // Run web technology detection
        if self.tools_enabled.contains(&ReconTool::WhatWeb) {
            match self.run_whatweb(target) {
                Ok(techs) => recon_result.technologies = techs,
                Err(e) => warn!("WhatWeb failed: {}", e),
            }
        }

        // Run web vulnerability scanning
        if self.tools_enabled.contains(&ReconTool::Nikto) {
            match self.run_nikto(target) {
                Ok(vulns) => recon_result.vulnerabilities = vulns,
                Err(e) => warn!("Nikto failed: {}", e),
            }
        }

        let findings = self.analyze_recon_data(&recon_result);
        let execution_time = start.elapsed().as_secs_f64();

        info!(
            "✅ Recon Agent completed. Found {} findings in {:.2}s",
            findings.len(),
            execution_time
        );

        Ok(AgentResult {
            task_id: task.id.clone(),
            findings,
            metadata: serde_json::json!({
                "tools_used": self.tools_enabled,
                "subdomains_found": recon_result.subdomains.len(),
                "technologies_found": recon_result.technologies.len(),
            }),
            execution_time,
        })
    }

    fn validate(&self, task: &AgentTask) -> bool {
        !task.target.is_empty()
    }

    fn get_type(&self) -> AgentType {
        AgentType::Recon
    }
}

impl Default for ReconAgent {
    fn default() -> Self {
        Self::new()
    }
}
