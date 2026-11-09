/// How failed job attempts are retried.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_delay: u32,
    pub max_delay: u32,
    pub multiplier: f64,
    pub jitter: bool,
}
