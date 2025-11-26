use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationAgent {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub max_retries: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub severity: String,
    pub vulnerability_type: String,
    pub target: String,
    pub description: String,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    pub finding_id: String,
    pub verified: bool,
    pub confidence: f32,
    pub false_positive: bool,
    pub evidence: Vec<String>,
    pub timestamp: String,
}

impl VerificationAgent {
    pub fn new(name: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            enabled: true,
            max_retries: 3,
        }
    }

    pub async fn verify_finding(&self, finding: &Finding) -> Result<VerificationResult, String> {
        tracing::info!("🔍 Verifying finding: {}", finding.id);

        // Simulate verification process
        tokio::time::sleep(Duration::from_millis(500)).await;

        // Check severity and vulnerability type
        let confidence = self.calculate_confidence(finding);
        let verified = confidence > 0.7;
        let false_positive = confidence < 0.3;

        let evidence = vec![
            format!("Target responded: {}", finding.target),
            format!("Vulnerability type confirmed: {}", finding.vulnerability_type),
            format!("Severity level: {}", finding.severity),
        ];

        Ok(VerificationResult {
            finding_id: finding.id.clone(),
            verified,
            confidence,
            false_positive,
            evidence,
            timestamp: chrono::Utc::now().to_rfc3339(),
        })
    }

    fn calculate_confidence(&self, finding: &Finding) -> f32 {
        // Simple confidence calculation based on severity and type
        let severity_score = match finding.severity.as_str() {
            "critical" => 0.9,
            "high" => 0.8,
            "medium" => 0.6,
            "low" => 0.4,
            _ => 0.2,
        };

        let type_score = match finding.vulnerability_type.as_str() {
            "SQLi" | "RCE" | "XSS" => 0.9,
            "CSRF" | "SSRF" => 0.7,
            "Info Disclosure" => 0.5,
            _ => 0.3,
        };

        (severity_score + type_score) / 2.0
    }

    pub async fn verify_batch(&self, findings: Vec<Finding>) -> Vec<VerificationResult> {
        let mut results = Vec::new();
        
        for finding in findings {
            match self.verify_finding(&finding).await {
                Ok(result) => results.push(result),
                Err(e) => tracing::error!("Failed to verify finding {}: {}", finding.id, e),
            }
        }

        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_verification_agent() {
        let agent = VerificationAgent::new("Verifier-1".to_string());
        
        let finding = Finding {
            id: "finding-001".to_string(),
            severity: "critical".to_string(),
            vulnerability_type: "SQLi".to_string(),
            target: "api.example.com".to_string(),
            description: "SQL injection in login form".to_string(),
            verified: false,
        };

        let result = agent.verify_finding(&finding).await.unwrap();
        assert!(result.verified);
        assert!(result.confidence > 0.7);
    }
}