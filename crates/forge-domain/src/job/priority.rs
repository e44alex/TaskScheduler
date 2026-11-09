/// Execution priority of a [`Job`](super::Job). `Critical > High > Normal > Low`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobPriority {
    Low,
    Normal,
    High,
    Critical,
}
