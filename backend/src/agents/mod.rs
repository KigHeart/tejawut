pub mod discovery;
pub mod recon;
pub mod attack;
pub mod verification;
pub mod reporting;
pub mod orchestrator;

// Re-export for convenience
pub use discovery::DiscoveryAgent;
pub use recon::ReconAgent;
pub use attack::AttackAgent;
pub use verification::VerificationAgent;
pub use reporting::ReportingAgent;
pub use orchestrator::Orchestrator;