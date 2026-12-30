use std::path::Path as FilePath;

use axum::{
    Router,
    extract::Path,
    http::{
        StatusCode,
        header,
    },
    response::{
        IntoResponse,
        Response,
    },
    routing::get,
};
use rust_embed::{
    EmbeddedFile,
    RustEmbed,
};

const INDEX: &str = "index.html";
const CACHE_REVALIDATE: &str = "no-cache";
const CACHE_FOREVER: &str = "public, max-age=31536000, immutable";
const NOT_BUILT: &str = "The dashboard is not built. Run \"trunk build --release\" in \
    crates/forge-dashboard, then build forge-server again.";

#[derive(RustEmbed)]
#[folder = "../forge-dashboard/dist"]
#[allow_missing = true]
struct Assets;

pub fn router() -> Router {
    router_for::<Assets>()
}

pub fn is_built() -> bool {
    <Assets as RustEmbed>::get(INDEX).is_some()
}

fn router_for<A: RustEmbed + 'static>() -> Router {
    Router::new()
        .route("/dashboard", get(index::<A>))
        .route("/dashboard/", get(index::<A>))
        .route("/dashboard/{*path}", get(asset_or_index::<A>))
}

async fn index<A: RustEmbed>() -> Response {
    match A::get(INDEX) {
        Some(file) => file_response(file, CACHE_REVALIDATE),
        None => (StatusCode::NOT_FOUND, NOT_BUILT).into_response(),
    }
}

async fn asset_or_index<A: RustEmbed>(Path(path): Path<String>) -> Response {
    if path == INDEX || A::get(INDEX).is_none() {
        return index::<A>().await;
    }

    match A::get(&path) {
        Some(file) => file_response(file, CACHE_FOREVER),
        None if FilePath::new(&path).extension().is_some() => StatusCode::NOT_FOUND.into_response(),
        None => index::<A>().await,
    }
}

fn file_response(file: EmbeddedFile, cache_control: &'static str) -> Response {
    let headers = [
        (header::CONTENT_TYPE, file.metadata.mimetype().to_string()),
        (header::CACHE_CONTROL, cache_control.to_string()),
    ];
    (headers, file.data).into_response()
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{
            Body,
            to_bytes,
        },
        http::{
            HeaderName,
            Request,
            StatusCode,
            header,
        },
        response::Response,
    };
    use rust_embed::RustEmbed;
    use tower::ServiceExt;

    use super::router_for;

    #[derive(RustEmbed)]
    #[folder = "tests/fixtures/dashboard"]
    struct Built;

    #[derive(RustEmbed)]
    #[folder = "tests/fixtures/missing"]
    #[allow_missing = true]
    struct NotBuilt;

    async fn get<A: RustEmbed + 'static>(uri: &str) -> Response {
        let request = Request::get(uri).body(Body::empty()).expect("valid uri");
        router_for::<A>()
            .oneshot(request)
            .await
            .expect("router is infallible")
    }

    fn header_of(response: &Response, name: HeaderName) -> &str {
        response.headers()[name].to_str().expect("text header")
    }

    async fn text(response: Response) -> String {
        let bytes = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("readable body");
        String::from_utf8(bytes.to_vec()).expect("utf-8 body")
    }

    #[tokio::test]
    async fn page_paths_return_index() {
        for uri in [
            "/dashboard",
            "/dashboard/",
            "/dashboard/jobs/0192f0c4-7d1e-7a52-b1c3-5e0d9c41a3f1",
        ] {
            let response = get::<Built>(uri).await;

            assert_eq!(response.status(), StatusCode::OK, "{uri}");
            assert_eq!(header_of(&response, header::CONTENT_TYPE), "text/html");
            assert_eq!(header_of(&response, header::CACHE_CONTROL), "no-cache");
            assert!(text(response).await.contains("fixture index"), "{uri}");
        }
    }

    #[tokio::test]
    async fn asset_returns_its_type_and_is_cached() {
        let response = get::<Built>("/dashboard/style-1234.css").await;

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(header_of(&response, header::CONTENT_TYPE), "text/css");
        assert_eq!(
            header_of(&response, header::CACHE_CONTROL),
            "public, max-age=31536000, immutable"
        );
    }

    #[tokio::test]
    async fn missing_asset_is_not_found() {
        let response = get::<Built>("/dashboard/app-9999.js").await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn encoded_parent_path_is_not_found() {
        let response = get::<Built>("/dashboard/%2e%2e/%2e%2e/%2e%2e/Cargo.toml").await;

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn unbuilt_dashboard_explains_how_to_build() {
        for uri in ["/dashboard", "/dashboard/style-1234.css"] {
            let response = get::<NotBuilt>(uri).await;

            assert_eq!(response.status(), StatusCode::NOT_FOUND, "{uri}");
            assert!(
                text(response).await.contains("trunk build --release"),
                "{uri}"
            );
        }
    }
}
