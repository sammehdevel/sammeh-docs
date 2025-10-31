use std::{collections::HashMap, str::FromStr};

use axum::{
    Router,
    extract::{Path, Query, State},
    response::Html,
    routing::get,
};
use rise::config::load_config;
use tera::{Context, Tera};
use tower_http::{
    compression::CompressionLayer,
    services::{ServeDir, ServeFile},
};
use tracing::Level;

#[derive(Clone)]
pub struct AppState {
    pub templates: Tera,
    pub global_parameters: HashMap<String, String>,
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = load_config()?;

    tracing_subscriber::fmt()
        .with_max_level(Level::from_str(&cfg.log_level).unwrap_or(Level::INFO))
        .init();
    tracing::trace!("Config::{:?}", cfg);
    tracing::debug!("Started application");
    let mut global_parameters = HashMap::new();
    global_parameters.insert(String::from("title"), String::from("Sammeh - 2"));

    let app_state = AppState {
        templates: Tera::new("web/**/*.html").unwrap(),
        global_parameters,
    };
    // build our application with a route
    let app = Router::new()
        .route("/", get(handle_home))
        .route("/fragments/v1/{*path}", get(htmx_handler))
        .with_state(app_state)
        .layer(CompressionLayer::new())
        .nest_service(
            "/static",
            ServeDir::new("static").not_found_service(ServeFile::new("static/index.html")),
        );

    let port = u32::from_str(&cfg.port).unwrap_or(9999);
    let host = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(host.clone()).await.unwrap();
    let server = axum::serve(listener, app);
    tracing::info!("Starting server at http://{host}");
    server.await?;
    Ok(())
}

async fn handle_home(State(state): State<AppState>) -> Html<String> {
    let mut context = Context::new();
    add_map_to_context(&state.global_parameters, &mut context);
    Html(state.templates.render("index.html", &context).unwrap())
}

async fn htmx_handler(
    State(state): State<AppState>,
    Path(path_frag): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Html<String> {
    handle(&state, path_frag.clone(), &params).await
}

async fn handle(
    state: &AppState,
    path_frag: String,
    params: &HashMap<String, String>,
) -> Html<String> {
    let mut context = Context::new();
    add_map_to_context(&state.global_parameters, &mut context);
    add_map_to_context(params, &mut context);
    Html(
        state
            .templates
            .render(&(path_frag + ".html"), &context)
            .unwrap(),
    )
}

fn add_map_to_context(map: &HashMap<String, String>, context: &mut Context) {
    map.iter().for_each(|(k, v)| {
        context.insert(k, &v);
    });
}
