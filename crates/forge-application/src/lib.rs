//! Use cases and orchestration; defines ports implemented by infrastructure.

pub mod job_manager;
pub mod worker;

#[cfg(any(test, feature = "test-util"))]
pub mod test_util;

pub use worker::handle_job;
