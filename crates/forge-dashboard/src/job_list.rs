use chrono::{
    DateTime,
    Local,
    Utc,
};
use leptos::{
    either::Either,
    prelude::*,
};
use leptos_router::{
    components::A,
    hooks::use_query_map,
};

use crate::{
    BASE_PATH,
    api::{
        Job,
        JobStatus,
        list_jobs,
    },
    format::{
        date_time,
        relative_time,
        short_id,
    },
    job_actions::{
        JobActions,
        Notice,
    },
    polled::{
        RefreshStatus,
        use_polled,
    },
};

const PAGE_SIZE: u32 = 50;
const FIRST_PAGE: u32 = 1;
const LAST_PAGE: u32 = u32::MAX / PAGE_SIZE;

#[derive(Debug, Clone, PartialEq)]
struct JobPage {
    number: u32,
    jobs: Vec<Job>,
    has_older: bool,
}

impl JobPage {
    /// Expects up to one job more than fits: the API gives no total, so the extra job is the sign.
    fn new(number: u32, mut fetched: Vec<Job>) -> Self {
        let has_older = fetched.len() > PAGE_SIZE as usize;
        fetched.truncate(PAGE_SIZE as usize);
        Self {
            number,
            jobs: fetched,
            has_older,
        }
    }

    fn rows_label(&self) -> String {
        let skipped = (self.number - 1) as usize * PAGE_SIZE as usize;
        format!("{}-{}", skipped + 1, skipped + self.jobs.len())
    }
}

fn page_from_query(raw: Option<&str>) -> u32 {
    raw.and_then(|raw| raw.parse().ok())
        .filter(|number| (FIRST_PAGE..=LAST_PAGE).contains(number))
        .unwrap_or(FIRST_PAGE)
}

fn page_href(number: u32) -> String {
    if number == FIRST_PAGE {
        BASE_PATH.to_string()
    } else {
        format!("{BASE_PATH}?page={number}")
    }
}

fn empty_text(number: u32) -> &'static str {
    if number == FIRST_PAGE {
        "No jobs yet."
    } else {
        "No jobs on this page."
    }
}

#[component]
pub fn JobList() -> impl IntoView {
    let query = use_query_map();
    let requested = Memo::new(move |_| query.with(|query| page_from_query(query.get_str("page"))));
    let polled = use_polled(move || {
        let number = requested.get();
        async move {
            let jobs = list_jobs(PAGE_SIZE + 1, (number - 1) * PAGE_SIZE).await?;
            Ok(JobPage::new(number, jobs))
        }
    });
    let snapshot = polled.snapshot;
    let reload = polled.reload;
    let notice = RwSignal::new(None);

    let page = Memo::new(move |_| {
        snapshot.with(|snapshot| snapshot.loaded.as_ref().map(|loaded| loaded.value.clone()))
    });
    let now = Memo::new(move |_| {
        snapshot.with(|snapshot| {
            snapshot
                .loaded
                .as_ref()
                .map_or_else(Utc::now, |loaded| loaded.at)
        })
    });
    let jobs = move || page.get().map(|page| page.jobs).unwrap_or_default();
    let has_jobs =
        move || page.with(|page| page.as_ref().is_some_and(|page| !page.jobs.is_empty()));
    let empty = move || page.with(|page| page.as_ref().map(|page| empty_text(page.number)));
    let rows_label = move || page.with(|page| page.as_ref().map(JobPage::rows_label));
    let newer = Memo::new(move |_| {
        page.with(|page| {
            let number = page.as_ref()?.number;
            (number > FIRST_PAGE).then(|| number - 1)
        })
    });
    let older = Memo::new(move |_| {
        page.with(|page| {
            let page = page.as_ref()?;
            page.has_older.then(|| page.number + 1)
        })
    });

    view! {
        <div class="page-title">
            <h1>"Jobs"</h1>
            <RefreshStatus snapshot />
        </div>
        <Notice text=notice />
        <Show when=has_jobs fallback=move || view! { <p class="empty">{empty}</p> }>
            <div class="table-scroll">
                <table>
                    <thead>
                        <tr>
                            <th scope="col">"Status"</th>
                            <th scope="col">"Type"</th>
                            <th scope="col">"Attempts"</th>
                            <th scope="col">"Created"</th>
                            <th scope="col">"Scheduled"</th>
                            <th scope="col">"Job"</th>
                            <th scope="col">"Action"</th>
                        </tr>
                    </thead>
                    <tbody>
                        <For each=jobs key=|job| job.clone() let:job>
                            <JobRow job now notice reload />
                        </For>
                    </tbody>
                </table>
            </div>
        </Show>
        <nav class="pager" aria-label="Pages">
            <PageLink text="Newer" page=newer />
            <Show when=has_jobs>
                <span>{rows_label}</span>
            </Show>
            <PageLink text="Older" page=older />
        </nav>
    }
}

#[component]
fn JobRow(
    job: Job,
    now: Memo<DateTime<Utc>>,
    notice: RwSignal<Option<String>>,
    reload: Callback<()>,
) -> impl IntoView {
    let details_href = format!("{BASE_PATH}/jobs/{}", job.id);
    let id = short_id(&job.id);

    view! {
        <tr>
            <td>
                <StatusLabel status=job.status />
            </td>
            <td class="job-type">{job.job_type.clone()}</td>
            <td>{job.attempts}</td>
            <TimeCell at=job.created_at now />
            <TimeCell at=job.scheduled_at now />
            <td>
                <A href=details_href>{id}</A>
            </td>
            <td>
                <JobActions job notice on_done=reload />
            </td>
        </tr>
    }
}

#[component]
fn TimeCell(at: DateTime<Utc>, now: Memo<DateTime<Utc>>) -> impl IntoView {
    view! {
        <td class="time" title=date_time(&at.with_timezone(&Local))>
            {move || relative_time(at, now.get())}
        </td>
    }
}

#[component]
pub fn StatusLabel(status: JobStatus) -> impl IntoView {
    let label = status.label();
    view! { <span class=format!("status status-{}", label.to_lowercase())>{label}</span> }
}

#[component]
fn PageLink(text: &'static str, page: Memo<Option<u32>>) -> impl IntoView {
    move || match page.get() {
        Some(number) => Either::Left(view! { <A href=page_href(number)>{text}</A> }),
        None => Either::Right(view! { <span class="disabled">{text}</span> }),
    }
}

#[cfg(test)]
mod tests {
    use chrono::{
        DateTime,
        Utc,
    };

    use super::{
        JobPage,
        empty_text,
        page_from_query,
        page_href,
    };
    use crate::api::{
        Job,
        JobStatus,
    };

    fn jobs(count: usize) -> Vec<Job> {
        let job = Job {
            id: "0192f0c4-7d1e-7a52-b1c3-5e0d9c41a3f1".to_string(),
            job_type: "document.generate".to_string(),
            status: JobStatus::Pending,
            attempts: 0,
            max_retries: 3,
            created_at: DateTime::<Utc>::UNIX_EPOCH,
            scheduled_at: DateTime::<Utc>::UNIX_EPOCH,
            started_at: None,
            completed_at: None,
            last_error: None,
        };
        vec![job; count]
    }

    #[test]
    fn invalid_page_numbers_mean_page_one() {
        for raw in [None, Some("0"), Some("-1"), Some("abc"), Some("4294967295")] {
            assert_eq!(page_from_query(raw), 1, "{raw:?}");
        }
        assert_eq!(page_from_query(Some("2")), 2);
    }

    #[test]
    fn extra_job_means_there_is_an_older_page() {
        let full = JobPage::new(2, jobs(51));
        assert_eq!(full.jobs.len(), 50);
        assert!(full.has_older);

        let last = JobPage::new(2, jobs(50));
        assert_eq!(last.jobs.len(), 50);
        assert!(!last.has_older);
    }

    #[test]
    fn rows_label_counts_from_the_first_page() {
        assert_eq!(JobPage::new(2, jobs(50)).rows_label(), "51-100");
        assert_eq!(JobPage::new(2, jobs(3)).rows_label(), "51-53");
    }

    #[test]
    fn page_href_leaves_out_the_first_page_number() {
        assert_eq!(page_href(1), "/dashboard");
        assert_eq!(page_href(2), "/dashboard?page=2");
    }

    #[test]
    fn empty_text_tells_no_jobs_from_no_more_jobs() {
        assert_eq!(empty_text(1), "No jobs yet.");
        assert_eq!(empty_text(9), "No jobs on this page.");
    }
}
