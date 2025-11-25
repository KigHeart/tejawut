use super::{Agent, AgentTask, AgentResult, AgentError, AgentType, Finding, Severity};
use serde::{Deserialize, Serialize};
use std::process::Command;
use std::time::Instant;
use tracing::{info, warn, error};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryAgent {
    pub nmap_path: String,
    pub timeout: u64,
    pub max_rate: u32,
    pub scan_types: Vec<ScanType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ScanType {
    Quick,      // -T4 -F
    Standard,   // -T4 -p-
    Stealth,    // -sS -T2
    Aggressive, // -A -T4
    UDP,        // -sU
    Version,    // -sV
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryResult {
    pub hosts: Vec<Host>,
    pub total_hosts: usize,
    pub total_ports: usize,
    pub scan_duration: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Host {
    pub ip: String,
    pub hostname: Option<String>,
    pub status: String,
    pub ports: Vec<Port>,
    pub os_matches: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Port {
    pub port: u16,
    pub protocol: String,
    pub state: String,
    pub service: String,
    pub version: Option<String>,
    pub product: Option<String>,
}

impl DiscoveryAgent {
    pub fn new() -> Self {
        Self {
            nmap_path: "nmap".to_string(),
            timeout: 600, // 10 minutes
            max_rate: 1000,
            scan_types: vec![ScanType::Standard],
        }
    }

    pub fn with_config(nmap_path: String, timeout: u64, scan_types: Vec<ScanType>) -> Self {
        Self {
            nmap_path,
            timeout,
            max_rate: 1000,
            scan_types,
        }
    }

    fn build_nmap_command(&self, target: &str, scan_type: &ScanType) -> Vec<String> {
        let mut args = vec![
            "-oX".to_string(),
            "-".to_string(), // Output to stdout
            "--max-rate".to_string(),
            self.max_rate.to_string(),
        ];

        match scan_type {
            ScanType::Quick => {
                args.extend(vec!["-T4".to_string(), "-F".to_string()]);
            }
            ScanType::Standard => {
                args.extend(vec!["-T4".to_string(), "-p-".to_string()]);
            }
            ScanType::Stealth => {
                args.extend(vec!["-sS".to_string(), "-T2".to_string()]);
            }
            ScanType::Aggressive => {
                args.extend(vec!["-A".to_string(), "-T4".to_string()]);
            }
            ScanType::UDP => {
                args.extend(vec!["-sU".to_string(), "--top-ports".to_string(), "100".to_string()]);
            }
            ScanType::Version => {
                args.extend(vec!["-sV".to_string(), "-T4".to_string()]);
            }
        }

        args.push(target.to_string());
        args
    }

    fn execute_nmap(&self, target: &str, scan_type: &ScanType) -> Result<String, AgentError> {
        info!("Executing nmap scan: {:?} on target: {}", scan_type, target);

        let args = self.build_nmap_command(target, scan_type);
        
        let output = Command::new(&self.nmap_path)
            .args(&args)
            .output()
            .map_err(|e| AgentError::ExecutionFailed(format!("Failed to execute nmap: {}", e)))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(AgentError::ExecutionFailed(format!("Nmap failed: {}", stderr)));
        }

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        Ok(stdout)
    }

    fn parse_nmap_xml(&self, xml: &str) -> Result<DiscoveryResult, AgentError> {
        // Simplified XML parsing - in production use a proper XML parser like quick-xml
        info!("Parsing nmap XML output...");
        
        // For now, return a mock result structure
        // TODO: Implement proper XML parsing
        let result = DiscoveryResult {
            hosts: vec![],
            total_hosts: 0,
            total_ports: 0,
            scan_duration: 0.0,
        };

        Ok(result)
    }

    fn convert_to_findings(&self, discovery_result: DiscoveryResult) -> Vec<Finding> {
        let mut findings = Vec::new();

        for host in discovery_result.hosts {
            for port in &host.ports {
                if port.state == "open" {
                    let severity = match port.port {
                        21 | 23 | 445 | 3389 => Severity::High,
                        22 | 80 | 443 => Severity::Medium,
                        _ => Severity::Low,
                    };

                    let title = format!(
                        "Open port detected: {}/{} on {}",
                        port.port, port.protocol, host.ip
                    );

                    let description = format!(
                        "Service: {}\nVersion: {}\nProduct: {}",
                        port.service,
                        port.version.as_ref().unwrap_or(&"Unknown".to_string()),
                        port.product.as_ref().unwrap_or(&"Unknown".to_string())
                    );

                    findings.push(Finding {
                        id: uuid::Uuid::new_v4().to_string(),
                        severity,
                        title,
                        description,
                        evidence: vec![
                            format!("Host: {}", host.ip),
                            format!("Port: {}/{}", port.port, port.protocol),
                            format!("State: {}", port.state),
                        ],
                        remediation: Some(self.generate_remediation(&port)),
                        cvss_score: None,
                        cve_ids: vec![],
                    });
                }
            }
        }

        findings
    }

    fn generate_remediation(&self, port: &Port) -> String {
        match port.port {
            21 => "Consider disabling FTP or using SFTP/FTPS instead.".to_string(),
            23 => "Disable Telnet and use SSH for secure remote access.".to_string(),
            445 => "Ensure SMB is properly configured with strong authentication.".to_string(),
            3389 => "Secure RDP with strong passwords and network-level authentication.".to_string(),
            _ => format!("Review if port {} needs to be exposed.", port.port),
        }
    }
}

impl Agent for DiscoveryAgent {
    fn execute(&self, task: &AgentTask) -> Result<AgentResult, AgentError> {
        info!("🔍 Discovery Agent starting execution for task: {}", task.id);
        let start = Instant::now();

        let target = &task.target;
        
        // Validate target format
        if !self.validate(task) {
            return Err(AgentError::InvalidConfiguration(
                "Invalid target format".to_string()
            ));
        }

        let mut all_findings = Vec::new();

        // Execute each scan type
        for scan_type in &self.scan_types {
            match self.execute_nmap(target, scan_type) {
                Ok(xml_output) => {
                    match self.parse_nmap_xml(&xml_output) {
                        Ok(discovery_result) => {
                            let findings = self.convert_to_findings(discovery_result);
                            all_findings.extend(findings);
                        }
                        Err(e) => {
                            warn!("Failed to parse nmap output: {}", e);
                        }
                    }
                }
                Err(e) => {
                    error!("Nmap execution failed: {}", e);
                    return Err(e);
                }
            }
        }

        let execution_time = start.elapsed().as_secs_f64();

        info!(
            "✅ Discovery Agent completed. Found {} findings in {:.2}s",
            all_findings.len(),
            execution_time
        );

        Ok(AgentResult {
            task_id: task.id.clone(),
            findings: all_findings,
            metadata: serde_json::json!({
                "scan_types": self.scan_types,
                "target": target,
                "execution_time": execution_time,
            }),
            execution_time,
        })
    }

    fn validate(&self, task: &AgentTask) -> bool {
        // Basic validation - check if target is not empty
        !task.target.is_empty()
    }

    fn get_type(&self) -> AgentType {
        AgentType::Discovery
    }
}

impl Default for DiscoveryAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discovery_agent_creation() {
        let agent = DiscoveryAgent::new();
        assert_eq!(agent.nmap_path, "nmap");
        assert_eq!(agent.timeout, 600);
    }

    #[test]
    fn test_build_nmap_command() {
        let agent = DiscoveryAgent::new();
        let args = agent.build_nmap_command("192.168.1.1", &ScanType::Quick);
        assert!(args.contains(&"192.168.1.1".to_string()));
        assert!(args.contains(&"-T4".to_string()));
        assert!(args.contains(&"-F".to_string()));
    }
}
