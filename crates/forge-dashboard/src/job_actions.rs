use leptos::{
    prelude::*,
    task::spawn_local,
};

use crate::{
    api::{
        ApiError,
        Job,
        JobStatus,
        cancel_job,
        get_job,
        retry_job,
    },
    format::short_id,
};

const CANCEL_QUESTION: &str = "Cancel this job? A cancelled job can never run again.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JobAction {
    Cancel,
    Retry,
}

impl JobAction {
    /// Only decides which button to show; the server decides whether the action is allowed.
    fn for_status(status: JobStatus) -> Option<Self> {
        match status {
            JobStatus::Pending | JobStatus::Retrying => Some(Self::Cancel),
            JobStatus::Failed => Some(Self::Retry),
            JobStatus::Running | JobStatus::Completed | JobStatus::Cancelled => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Cancel => "Cancel",
            Self::Retry => "Retry",
        }
    }

    fn is_confirmed(self) -> bool {
        match self {
            Self::Cancel => window()
                .confirm_with_message(CANCEL_QUESTION)
                .unwrap_or(false),
            Self::Retry => true,
        }
    }
}

fn conflict_text(action: JobAction, status: JobStatus) -> String {
    let done = match action {
        JobAction::Cancel => "cancelled",
        JobAction::Retry => "retried",
    };
    format!("This job is now {}, so it can't be {done}.", status.label())
}

fn failure_text(error: ApiError) -> &'static str {
    match error {
        ApiError::NotFound => "Job not found.",
        ApiError::Conflict => "The job changed in the meantime. Check its status and try again.",
        ApiError::Server => "Forge couldn't do that. The server log has the details.",
        ApiError::Unreachable => "Can't reach Forge, so it's unknown whether the job changed.",
    }
}

async fn perform(action: JobAction, id: String) -> Result<(), String> {
    let result = match action {
        JobAction::Cancel => cancel_job(&id).await,
        JobAction::Retry => retry_job(&id).await,
    };

    match result {
        Ok(()) => Ok(()),
        Err(ApiError::Conflict) => Err(match get_job(id).await {
            Ok(job) => conflict_text(action, job.status),
            Err(_) => failure_text(ApiError::Conflict).to_string(),
        }),
        Err(error) => Err(failure_text(error).to_string()),
    }
}

#[component]
pub fn JobActions(
    job: Job,
    notice: RwSignal<Option<String>>,
    on_done: Callback<()>,
) -> impl IntoView {
    let action = JobAction::for_status(job.status)?;
    let is_running = RwSignal::new(false);
    let name = format!("{} job {}", action.label(), short_id(&job.id));

    let run = move |_| {
        if !action.is_confirmed() {
            return;
        }
        notice.set(None);
        is_running.set(true);

        let id = job.id.clone();
        spawn_local(async move {
            // after a success the button stays disabled until the reload replaces it
            if let Err(text) = perform(action, id).await {
                notice.try_set(Some(text));
                is_running.try_set(false);
            }
            on_done.try_run(());
        });
    };

    Some(view! {
        <button type="button" aria-label=name disabled=is_running on:click=run>
            {action.label()}
        </button>
    })
}

#[component]
pub fn Notice(text: RwSignal<Option<String>>) -> impl IntoView {
    move || {
        text.get().map(|text| {
            view! {
                <p class="alert notice" role="alert">
                    {text}
                </p>
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        JobAction,
        conflict_text,
        failure_text,
    };
    use crate::api::{
        ApiError,
        JobStatus,
    };

    #[test]
    fn status_decides_which_action_is_offered() {
        let expected = [
            (JobStatus::Pending, Some(JobAction::Cancel)),
            (JobStatus::Retrying, Some(JobAction::Cancel)),
            (JobStatus::Failed, Some(JobAction::Retry)),
            (JobStatus::Running, None),
            (JobStatus::Completed, None),
            (JobStatus::Cancelled, None),
        ];

        for (status, action) in expected {
            assert_eq!(JobAction::for_status(status), action, "{status:?}");
        }
    }

    #[test]
    fn conflict_text_names_the_current_status() {
        assert_eq!(
            conflict_text(JobAction::Cancel, JobStatus::Completed),
            "This job is now Completed, so it can't be cancelled."
        );
        assert_eq!(
            conflict_text(JobAction::Retry, JobStatus::Running),
            "This job is now Running, so it can't be retried."
        );
    }

    #[test]
    fn failure_text_tells_a_refusal_from_an_unknown_result() {
        let expected = [
            (
                ApiError::Server,
                "Forge couldn't do that. The server log has the details.",
            ),
            (
                ApiError::Unreachable,
                "Can't reach Forge, so it's unknown whether the job changed.",
            ),
            (ApiError::NotFound, "Job not found."),
            (
                ApiError::Conflict,
                "The job changed in the meantime. Check its status and try again.",
            ),
        ];

        for (error, text) in expected {
            assert_eq!(failure_text(error), text);
        }
    }
}
