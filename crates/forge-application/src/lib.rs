//! Use cases and orchestration; defines ports implemented by infrastructure.

pub mod worker;

pub use worker::handle_job;
