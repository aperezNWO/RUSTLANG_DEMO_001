use crate::{
    algorithms::run_random_dijkstra,
    engine::{generate_julia, generate_leaf, generate_mandelbrot},
    models::{
        fetch_access_logs, fetch_persons, AccessLog, Bounds, FractalParams, FractalPoint,
        PersonaTable,
    },
};
use axum::{
    extract::Query,
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::Serialize;
use tracing::{error, info};

#[derive(Serialize)]
pub struct RustVersionResponse {
    rust_version: &'static str,
}

#[derive(Serialize)]
pub struct ServerVersionResponse {
    server_version: &'static str,
}

#[derive(Serialize)]
pub struct AppVersionResponse {
    app_version: &'static str,
}

fn extract_request_id(headers: &HeaderMap) -> &str {
    headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("unknown")
}

pub async fn zero_handler(headers: HeaderMap) -> StatusCode {
    let request_id = extract_request_id(&headers);
    info!(%request_id, "ping() called.");
    StatusCode::NO_CONTENT
}

pub async fn get_all_logs(
    headers: HeaderMap,
) -> Result<Json<Vec<AccessLog>>, (StatusCode, String)> {
    let request_id = extract_request_id(&headers);
    info!(%request_id, "get_all_logs() called.");
    fetch_access_logs().await.map(Json).map_err(|e| {
        error!(%request_id, error = ?e, "Database error while fetching logs");
        (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    })
}

pub async fn get_all_persons(
    headers: HeaderMap,
) -> Result<Json<Vec<PersonaTable>>, (StatusCode, String)> {
    let request_id = extract_request_id(&headers);
    info!(%request_id, "get_all_persons() called.");
    fetch_persons().await.map(Json).map_err(|e| {
        error!(%request_id, error = ?e, "Database error while fetching persons");
        (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    })
}

pub async fn get_fractal_handler(
    headers: HeaderMap,
    Query(params): Query<FractalParams>,
) -> Json<Vec<FractalPoint>> {
    let request_id = extract_request_id(&headers);
    let max_iterations = params.max_iterations.unwrap_or(500);

    let default_bounds = if params.kind == 1 {
        Bounds {
            x_min: -2.0,
            x_max: 1.0,
            y_min: -1.2,
            y_max: 1.2,
        }
    } else {
        Bounds {
            x_min: -1.5,
            x_max: 1.5,
            y_min: -1.5,
            y_max: 1.5,
        }
    };

    let bounds = match (params.x_min, params.x_max, params.y_min, params.y_max) {
        (Some(x_min), Some(x_max), Some(y_min), Some(y_max)) => Bounds {
            x_min,
            x_max,
            y_min,
            y_max,
        },
        _ => default_bounds,
    };

    info!(
        %request_id,
        kind = params.kind,
        bounds = ?bounds,
        max_iterations,
        "get_fractal_handler() called"
    );

    let points = match params.kind {
        1 => generate_mandelbrot(bounds, max_iterations),
        2 => generate_julia(bounds, max_iterations),
        3 => generate_leaf(),
        _ => vec![],
    };

    info!(
        %request_id,
        points_count = points.len(),
        "get_fractal_handler() completed"
    );

    Json(points)
}

pub async fn generate_random_vertex(headers: HeaderMap) -> String {
    let request_id = extract_request_id(&headers);
    info!(%request_id, "generate_random_vertex() called.");

    run_random_dijkstra()
}

pub async fn get_rust_version(headers: HeaderMap) -> Json<RustVersionResponse> {
    let request_id = extract_request_id(&headers);
    info!(%request_id, "get_rust_version() called.");
    Json(RustVersionResponse {
        rust_version: "Edition 2021",
    })
}

pub async fn get_server_version(headers: HeaderMap) -> Json<ServerVersionResponse> {
    let request_id = extract_request_id(&headers);
    info!(%request_id, "get_server_version() called.");
    Json(ServerVersionResponse {
        server_version: env!("CARGO_PKG_VERSION"),
    })
}

pub async fn get_app_version(headers: HeaderMap) -> Json<AppVersionResponse> {
    let request_id = extract_request_id(&headers);
    info!(%request_id, "get_app_version() called.");
    Json(AppVersionResponse {
        app_version: "1.0.1",
    })
}