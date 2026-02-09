use axum::body::Body;
use axum::extract::MatchedPath;
use axum::http::Request;
use axum::middleware::Next;
use axum::response::Response;
use metrics_exporter_prometheus::PrometheusHandle;
use once_cell::sync::OnceCell;

static METRICS: OnceCell<PrometheusHandle> = OnceCell::new();

pub fn init_metrics() -> PrometheusHandle {
    METRICS
        .get_or_init(|| {
            metrics_exporter_prometheus::PrometheusBuilder::new()
                .install_recorder()
                .expect("install prometheus recorder")
        })
        .clone()
}

pub async fn request_metrics_middleware(req: Request<Body>, next: Next) -> Response {
    let method = req.method().as_str().to_string();
    let path = req
        .extensions()
        .get::<MatchedPath>()
        .map(|p| p.as_str().to_string())
        .unwrap_or_else(|| req.uri().path().to_string());

    let _ = metrics::counter!(
        "http_requests_total",
        "method" => method.clone(),
        "path" => path.clone()
    );

    let response = next.run(req).await;
    let status = response.status().as_u16().to_string();
    let _ = metrics::counter!(
        "http_responses_total",
        "method" => method,
        "path" => path,
        "status" => status
    );

    response
}
