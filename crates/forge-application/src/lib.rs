//! Use cases and orchestration; defines ports implemented by infrastructure.

pub mod job_manager;
pub mod worker;

pub use worker::handle_job;
