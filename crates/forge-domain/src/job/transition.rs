use crate::{Job, JobStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionError {
    pub from: JobStatus,
    pub to: JobStatus,
}

impl std::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "cannot transition job from {:?} to {:?}",
            self.from, self.to
        )
    }
}

impl std::error::Error for TransitionError {}

impl Job {
    pub fn cancel(self) -> Result<Self, TransitionError> {
        match self.status {
            JobStatus::Pending | JobStatus::Retrying => Ok(Self {
                status: JobStatus::Cancelled,
                ..self
            }),
            from => Err(TransitionError {
                from,
                to: JobStatus::Cancelled,
            }),
        }
    }
}
