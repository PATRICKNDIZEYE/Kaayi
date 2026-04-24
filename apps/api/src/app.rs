use axum::{
    Json, Router,
    extract::State,
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
};
use qaai_domain::{CreateProjectRequest, CreateTestRunRequest, Project, TestRun};
use serde::Serialize;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use crate::state::{AppState, StateError};

pub fn build_router(state: AppState) -> Router {
    let cors = state
        .settings()
        .cors_allow_origin
        .as_deref()
        .and_then(|value| HeaderValue::from_str(value).ok())
        .map(|origin| {
            CorsLayer::new()
                .allow_origin(origin)
                .allow_headers(Any)
                .allow_methods(Any)
        })
        .unwrap_or_else(|| {
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods(Any)
        });

    Router::new()
        .route("/healthz", get(health))
        .route("/api/v1/projects", get(list_projects).post(create_project))
        .route(
            "/api/v1/test-runs",
            get(list_test_runs).post(create_test_run),
        )
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: state.settings().app_name.clone(),
        environment: state.settings().environment.to_string(),
        version: state.settings().release_sha.clone(),
    })
}

async fn list_projects(State(state): State<AppState>) -> Json<CollectionResponse<Project>> {
    let items = state.list_projects().await;
    Json(CollectionResponse::new(items))
}

async fn create_project(
    State(state): State<AppState>,
    Json(payload): Json<CreateProjectRequest>,
) -> impl IntoResponse {
    let project = state.create_project(payload).await;
    (StatusCode::CREATED, Json(project))
}

async fn list_test_runs(State(state): State<AppState>) -> Json<CollectionResponse<TestRun>> {
    let items = state.list_test_runs().await;
    Json(CollectionResponse::new(items))
}

async fn create_test_run(
    State(state): State<AppState>,
    Json(payload): Json<CreateTestRunRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let run = state.create_test_run(payload).await?;
    Ok((StatusCode::ACCEPTED, Json(run)))
}

#[derive(Debug)]
enum ApiError {
    NotFound(String),
}

impl From<StateError> for ApiError {
    fn from(value: StateError) -> Self {
        match value {
            StateError::ProjectNotFound(project_id) => {
                Self::NotFound(format!("project {project_id} was not found"))
            }
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::NotFound(message) => (StatusCode::NOT_FOUND, message),
        };

        (status, Json(ErrorResponse { error: message })).into_response()
    }
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: &'static str,
    service: String,
    environment: String,
    version: String,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Debug, Serialize)]
struct CollectionResponse<T> {
    items: Vec<T>,
    count: usize,
}

impl<T> CollectionResponse<T> {
    fn new(items: Vec<T>) -> Self {
        let count = items.len();
        Self { items, count }
    }
}
