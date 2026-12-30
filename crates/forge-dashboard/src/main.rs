mod api;
mod format;
mod job_actions;
mod job_details;
mod job_list;
mod polled;

use leptos::{
    mount::mount_to_body,
    prelude::*,
};
use leptos_router::{
    components::{
        A,
        Route,
        Router,
        Routes,
    },
    path,
};

use crate::{
    job_details::JobDetails,
    job_list::JobList,
};

const BASE_PATH: &str = "/dashboard";

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Router base=BASE_PATH>
            <header class="site-header">
                <A href=BASE_PATH exact=true>
                    "Forge"
                </A>
            </header>
            <main>
                <Routes fallback=|| view! { <p>"Page not found."</p> }>
                    <Route path=path!("/") view=JobList />
                    <Route path=path!("/jobs/:id") view=JobDetails />
                </Routes>
            </main>
        </Router>
    }
}
