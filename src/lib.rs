use axum::{routing::get, Json, Router};
use serde::Serialize;
use tower_service::Service;
use worker::*;

fn router() -> Router {
    Router::new().route("/", get(root))
}

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    _env: Env,
    _ctx: Context,
) -> Result<axum::http::Response<axum::body::Body>> {
    Ok(router().call(req).await?)
}

#[derive(Serialize)]
pub struct Thing {
    message: String,
}

pub async fn root() -> Json<Thing> {
    Json(Thing {
        message: "Hello Cloudflare".to_string(),
    })
}
