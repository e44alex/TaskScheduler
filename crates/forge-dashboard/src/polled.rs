use std::{
    future::Future,
    mem,
    time::Duration,
};

use chrono::{
    DateTime,
    Local,
    Utc,
};
use leptos::prelude::*;

use crate::{
    api::ApiError,
    format::clock_time,
};

const REFRESH_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq)]
pub struct Loaded<T> {
    pub value: T,
    pub at: DateTime<Utc>,
}

/// The last good data next to the last error, so a failed reload does not empty the page.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot<T> {
    pub loaded: Option<Loaded<T>>,
    pub error: Option<ApiError>,
}

impl<T> Default for Snapshot<T> {
    fn default() -> Self {
        Self {
            loaded: None,
            error: None,
        }
    }
}

impl<T> Snapshot<T> {
    pub fn receive(self, result: Result<T, ApiError>, at: DateTime<Utc>) -> Self {
        match result {
            Ok(value) => Self {
                loaded: Some(Loaded { value, at }),
                error: None,
            },
            Err(error) => Self {
                error: Some(error),
                ..self
            },
        }
    }
}

pub struct Polled<T: Send + Sync + 'static> {
    pub snapshot: RwSignal<Snapshot<T>>,
    pub reload: Callback<()>,
}

/// Loads at once, every few seconds, and whenever a signal read inside `fetch` changes.
pub fn use_polled<T, Fut>(fetch: impl Fn() -> Fut + 'static) -> Polled<T>
where
    T: Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<T, ApiError>> + 'static,
{
    let is_loading = StoredValue::new(false);
    let resource = LocalResource::new(move || {
        let request = fetch();
        async move {
            is_loading.try_set_value(true);
            let result = request.await;
            is_loading.try_set_value(false);
            (result, Utc::now())
        }
    });

    let snapshot = RwSignal::new(Snapshot::default());
    Effect::new(move || {
        if let Some((result, at)) = resource.get() {
            snapshot.update(|current| *current = mem::take(current).receive(result, at));
        }
    });

    let polled = Polled {
        snapshot,
        reload: Callback::new(move |()| resource.refetch()),
    };
    let reload_when_idle = move || {
        if !is_loading.get_value() && !document().hidden() {
            polled.reload.run(());
        }
    };
    match set_interval_with_handle(reload_when_idle, REFRESH_INTERVAL) {
        Ok(interval) => on_cleanup(move || interval.clear()),
        Err(error) => leptos::logging::error!("cannot start automatic reload: {error:?}"),
    }

    polled
}

#[component]
pub fn RefreshStatus<T>(snapshot: RwSignal<Snapshot<T>>) -> impl IntoView
where
    T: Send + Sync + 'static,
{
    let has_error = Memo::new(move |_| snapshot.with(|snapshot| snapshot.error.is_some()));
    let time = Memo::new(move |_| {
        snapshot.with(|snapshot| {
            let loaded = snapshot.loaded.as_ref()?;
            Some(clock_time(&loaded.at.with_timezone(&Local)))
        })
    });
    let updated = move || match time.get() {
        Some(time) => format!("Updated {time}"),
        None => "Loading…".to_string(),
    };
    let failed = move || match time.get() {
        Some(time) => format!("Can't load jobs from Forge. Showing data from {time}."),
        None => format!(
            "Can't load jobs from Forge. Trying again every {} seconds.",
            REFRESH_INTERVAL.as_secs()
        ),
    };

    view! {
        <Show when=move || has_error.get() fallback=move || view! { <p class="updated">{updated}</p> }>
            <p class="alert" role="alert">{failed}</p>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use chrono::{
        DateTime,
        Duration,
        Utc,
    };

    use super::{
        Loaded,
        Snapshot,
    };
    use crate::api::ApiError;

    const LOADED_AT: DateTime<Utc> = DateTime::UNIX_EPOCH;

    fn loaded(value: u32, at: DateTime<Utc>) -> Option<Loaded<u32>> {
        Some(Loaded { value, at })
    }

    #[test]
    fn error_keeps_last_data() {
        let later = LOADED_AT + Duration::seconds(5);

        let snapshot = Snapshot::default()
            .receive(Ok(7), LOADED_AT)
            .receive(Err(ApiError::Unreachable), later);

        assert_eq!(snapshot.loaded, loaded(7, LOADED_AT));
        assert_eq!(snapshot.error, Some(ApiError::Unreachable));
    }

    #[test]
    fn success_replaces_data_and_clears_error() {
        let later = LOADED_AT + Duration::seconds(5);

        let snapshot = Snapshot::default()
            .receive(Ok(7), LOADED_AT)
            .receive(Err(ApiError::Server), LOADED_AT)
            .receive(Ok(8), later);

        assert_eq!(snapshot.loaded, loaded(8, later));
        assert_eq!(snapshot.error, None);
    }
}
