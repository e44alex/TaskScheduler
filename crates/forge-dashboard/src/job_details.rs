use chrono::{
    DateTime,
    Local,
    Utc,
};
use leptos::prelude::*;
use leptos_router::{
    components::A,
    hooks::use_params_map,
};

use crate::{
    BASE_PATH,
    api::{
        ApiError,
        Job,
        get_job,
    },
    format::date_time,
    job_actions::{
        JobActions,
        Notice,
    },
    job_list::StatusLabel,
    polled::{
        RefreshStatus,
        use_polled,
    },
};

const NO_DATE: &str = "—";

#[component]
pub fn JobDetails() -> impl IntoView {
    let params = use_params_map();
    let requested = Memo::new(move |_| params.with(|params| params.get("id").unwrap_or_default()));
    let polled = use_polled(move || {
        let id = requested.get();
        async move { get_job(id.clone()).await.map(|job| (id, job)) }
    });
    let snapshot = polled.snapshot;
    let reload = polled.reload;
    let notice = RwSignal::new(None);

    let is_missing =
        Memo::new(move |_| snapshot.with(|snapshot| snapshot.error == Some(ApiError::NotFound)));
    // the last good data can belong to the job that was open before this one
    let job = Memo::new(move |_| {
        snapshot.with(|snapshot| {
            let (id, job) = &snapshot.loaded.as_ref()?.value;
            (*id == requested.get()).then(|| job.clone())
        })
    });

    view! {
        <div class="page-title">
            <A href=BASE_PATH>"Jobs"</A>
            <Show when=move || !is_missing.get()>
                <RefreshStatus snapshot />
            </Show>
        </div>
        <Show when=move || !is_missing.get() fallback=|| view! { <p>"Job not found"</p> }>
            <Notice text=notice />
            {move || job.get().map(|job| view! { <JobFacts job notice reload /> })}
        </Show>
    }
}

#[component]
fn JobFacts(job: Job, notice: RwSignal<Option<String>>, reload: Callback<()>) -> impl IntoView {
    view! {
        <div class="page-title">
            <h1 class="job-title">{job.job_type.clone()}</h1>
            <JobActions job=job.clone() notice on_done=reload />
        </div>
        <p>
            <StatusLabel status=job.status />
        </p>
        <dl class="facts">
            <dt>"Job"</dt>
            <dd>{job.id}</dd>
            <dt>"Attempts"</dt>
            <dd>{job.attempts}</dd>
            <dt>"Retry limit"</dt>
            <dd>{job.max_retries}</dd>
            <dt>"Created"</dt>
            <dd>{date_text(Some(job.created_at))}</dd>
            <dt>"Scheduled"</dt>
            <dd>{date_text(Some(job.scheduled_at))}</dd>
            <dt>"Started"</dt>
            <dd>{date_text(job.started_at)}</dd>
            <dt>"Finished"</dt>
            <dd>{date_text(job.completed_at)}</dd>
        </dl>
        {job
            .last_error
            .map(|error| {
                view! {
                    <h2>"Last error"</h2>
                    <pre class="error-text">{error}</pre>
                }
            })}
    }
}

fn date_text(at: Option<DateTime<Utc>>) -> String {
    at.map_or_else(
        || NO_DATE.to_string(),
        |at| date_time(&at.with_timezone(&Local)),
    )
}
