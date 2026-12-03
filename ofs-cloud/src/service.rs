use crate::operations;
use axum::{
    extract::{DefaultBodyLimit, Path, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use ofs_core::calculation::{estimate_fixed_frame, CostEstimate};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use subtle::ConstantTimeEq;

pub fn router(token: &str) -> Result<Router, &'static str> {
    if token.len() < 32 || !token.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("OFS_API_TOKEN requires at least 32 printable, non-space ASCII characters");
    }
    let token = Arc::<str>::from(token);
    let estimate_api = Router::new()
        .route("/api/v1/estimates/fixed-frame", post(estimate))
        .route_layer(middleware::from_fn_with_state(token.clone(), authorize))
        .layer(DefaultBodyLimit::max(4096));
    // The calculations of the app on a project or on frames from templates (operations.rs).
    let operations_api = Router::new()
        .route("/api/v1/operations", get(list_operations))
        .route("/api/v1/operations/{name}", post(run_operation))
        .route_layer(middleware::from_fn_with_state(token, authorize))
        .layer(DefaultBodyLimit::max(MAX_PROJECT_BYTES));
    Ok(estimate_api.merge(operations_api).route(
        "/api/v1/health",
        get(|| async { Json(json!({"status":"ok", "version":env!("CARGO_PKG_VERSION")})) }),
    ))
}

const MAX_PROJECT_BYTES: usize = 8 * 1024 * 1024;

async fn list_operations() -> Json<serde_json::Value> {
    Json(operations::list())
}

async fn run_operation(
    Path(name): Path<String>,
    body: Option<Json<operations::Input>>,
) -> Response {
    let input = body.map(|Json(input)| input).unwrap_or_default();
    // The calculations are CPU work: off the async runtime.
    let result = tokio::task::spawn_blocking(move || operations::run(&name, &input)).await;
    match result {
        Ok(Ok(value)) => Json(json!({"ok": true, "version": env!("CARGO_PKG_VERSION"), "result": value})).into_response(),
        Ok(Err(operations::Error::Input(message))) => error(StatusCode::UNPROCESSABLE_ENTITY, "invalid_input", &message),
        Ok(Err(operations::Error::Unknown(name))) => error(StatusCode::NOT_FOUND, "unknown_operation", &format!("Unknown operation: {name}")),
        Err(_) => error(StatusCode::INTERNAL_SERVER_ERROR, "core_error", "The calculation failed."),
    }
}

fn error(status: StatusCode, code: &str, message: &str) -> Response {
    (status, Json(json!({"ok": false, "error": {"code": code, "message": message}}))).into_response()
}

async fn authorize(State(expected): State<Arc<str>>, req: Request, next: Next) -> Response {
    let provided = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("Bearer"))
        .map(|(_, value)| value.as_bytes())
        .unwrap_or_default();
    if !bool::from(expected.as_bytes().ct_eq(provided)) {
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
        )
            .into_response();
    }
    next.run(req).await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FixedFrame {
    width_mm: f64,
    height_mm: f64,
}

async fn estimate(
    Json(input): Json<FixedFrame>,
) -> Result<Json<CostEstimate>, (StatusCode, &'static str)> {
    estimate_fixed_frame(input.width_mm, input.height_mm)
        .map(Json)
        .ok_or((
            StatusCode::UNPROCESSABLE_ENTITY,
            "widthMm must be 200–6000 and heightMm 200–4000",
        ))
}
