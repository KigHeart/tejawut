use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportingAgent {
    pub id: String,
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanReport {
    pub id: String,
    pub target: String,
    pub scan_date: String,
    pub executive_summary: String,
    pub findings: Vec<ReportFinding>,
    pub statistics: ReportStatistics,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportFinding {
    pub id: String,
    pub title: String,
    pub severity: String,
    pub cvss_score: f32,
    pub description: String,
    pub impact: String,
    pub remediation: String,
    pub references: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportStatistics {
    pub total_findings: u32,
    pub critical: u32,
    pub high: u32,
    pub medium: u32,
    pub low: u32,
    pub info: u32,
}

impl ReportingAgent {
    pub fn new(name: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            enabled: true,
        }
    }

    pub fn generate_report(&self, target: String, findings: Vec<ReportFinding>) -> ScanReport {
        tracing::info!("📝 Generating report for: {}", target);

        let statistics = self.calculate_statistics(&findings);
        let executive_summary = self.generate_executive_summary(&target, &statistics);
        let recommendations = self.generate_recommendations(&statistics);

        ScanReport {
            id: uuid::Uuid::new_v4().to_string(),
            target,
            scan_date: chrono::Utc::now().to_rfc3339(),
            executive_summary,
            findings,
            statistics,
            recommendations,
        }
    }

    fn calculate_statistics(&self, findings: &[ReportFinding]) -> ReportStatistics {
        let mut stats = ReportStatistics {
            total_findings: findings.len() as u32,
            critical: 0,
            high: 0,
            medium: 0,
            low: 0,
            info: 0,
        };

        for finding in findings {
            match finding.severity.to_lowercase().as_str() {
                "critical" => stats.critical += 1,
                "high" => stats.high += 1,
                "medium" => stats.medium += 1,
                "low" => stats.low += 1,
                "info" => stats.info += 1,
                _ => {}
            }
        }

        stats
    }

    fn generate_executive_summary(&self, target: &str, stats: &ReportStatistics) -> String {
        format!(
            "Security assessment of {} identified {} total findings: {} critical, {} high, {} medium, {} low, and {} informational issues. Immediate attention is required for critical and high severity vulnerabilities.",
            target,
            stats.total_findings,
            stats.critical,
            stats.high,
            stats.medium,
            stats.low,
            stats.info
        )
    }

    fn generate_recommendations(&self, stats: &ReportStatistics) -> Vec<String> {
        let mut recommendations = Vec::new();

        if stats.critical > 0 {
            recommendations.push(
                "URGENT: Address all critical vulnerabilities within 24-48 hours".to_string()
            );
        }

        if stats.high > 0 {
            recommendations.push(
                "Prioritize remediation of high severity issues within 1 week".to_string()
            );
        }

        recommendations.push(
            "Implement regular security scanning and penetration testing".to_string()
        );

        recommendations.push(
            "Conduct security awareness training for development team".to_string()
        );

        recommendations.push(
            "Review and update security policies and procedures".to_string()
        );

        recommendations
    }

    pub fn export_to_json(&self, report: &ScanReport) -> Result<String, String> {
        serde_json::to_string_pretty(report)
            .map_err(|e| format!("Failed to serialize report: {}", e))
    }

    pub fn export_to_markdown(&self, report: &ScanReport) -> String {
        let mut markdown = String::new();
        
        markdown.push_str(&format!("# Security Assessment Report\n\n"));
        markdown.push_str(&format!("**Target:** {}\n", report.target));
        markdown.push_str(&format!("**Date:** {}\n\n", report.scan_date));
        
        markdown.push_str("## Executive Summary\n\n");
        markdown.push_str(&format!("{}\n\n", report.executive_summary));
        
        markdown.push_str("## Statistics\n\n");
        markdown.push_str(&format!("- **Total Findings:** {}\n", report.statistics.total_findings));
        markdown.push_str(&format!("- **Critical:** {}\n", report.statistics.critical));
        markdown.push_str(&format!("- **High:** {}\n", report.statistics.high));
        markdown.push_str(&format!("- **Medium:** {}\n", report.statistics.medium));
        markdown.push_str(&format!("- **Low:** {}\n", report.statistics.low));
        markdown.push_str(&format!("- **Info:** {}\n\n", report.statistics.info));
        
        markdown.push_str("## Findings\n\n");
        for (idx, finding) in report.findings.iter().enumerate() {
            markdown.push_str(&format!("### {}. {} ({})\n\n", idx + 1, finding.title, finding.severity));
            markdown.push_str(&format!("**CVSS Score:** {}\n\n", finding.cvss_score));
            markdown.push_str(&format!("**Description:** {}\n\n", finding.description));
            markdown.push_str(&format!("**Impact:** {}\n\n", finding.impact));
            markdown.push_str(&format!("**Remediation:** {}\n\n", finding.remediation));
        }
        
        markdown.push_str("## Recommendations\n\n");
        for (idx, rec) in report.recommendations.iter().enumerate() {
            markdown.push_str(&format!("{}. {}\n", idx + 1, rec));
        }
        
        markdown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_report_generation() {
        let agent = ReportingAgent::new("Reporter-1".to_string());
        
        let findings = vec![
            ReportFinding {
                id: "1".to_string(),
                title: "SQL Injection".to_string(),
                severity: "critical".to_string(),
                cvss_score: 9.8,
                description: "SQL injection found".to_string(),
                impact: "Data breach possible".to_string(),
                remediation: "Use parameterized queries".to_string(),
                references: vec![],
            }
        ];

        let report = agent.generate_report("api.example.com".to_string(), findings);
        assert_eq!(report.statistics.critical, 1);
        assert_eq!(report.statistics.total_findings, 1);
    }
}