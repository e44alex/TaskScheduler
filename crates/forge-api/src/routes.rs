pub async fn root() -> &'static str {
    "Hello, world!"
}

pub async fn health() -> &'static str {
    "OK"
}

pub async fn not_found() -> &'static str {
    "Not found"
}

pub async fn jobs() -> &'static str {
    "Jobs"
}

pub async fn create_job() -> &'static str {
    "Create job"
}

pub async fn update_job() -> &'static str {
    "Update job"
}

pub async fn delete_job() -> &'static str {
    "Delete job"
}
