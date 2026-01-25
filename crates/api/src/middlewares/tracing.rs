use axum::{extract::Request, http::header, middleware::Next, response::Response};
use opentelemetry::trace::{FutureExt, SpanKind, TraceContextExt, Tracer};
use uuid::Uuid;

use crate::tracer::{extract_context_from_request, get_tracer};

/// Middleware to add tracing to all requests
pub async fn tracing_middleware(mut request: Request, next: Next) -> Response {
    let parent_cx = extract_context_from_request(&request);

    let span = tracing::info_span!(
        "http_request",
        "http.request.method" = %request.method(),
        "http.route" = %request.uri(),
        "http.response.status_code" = tracing::field::Empty,
    );

    let tracer = get_tracer("service".to_string());
        let span = tracer
            .span_builder("router")
            .with_kind(SpanKind::Server)
            .start_with_context(tracer, &parent_cx);
    let cx = parent_cx.with_span(span);

    let response = next.run(request).with_context(cx).await;

    response
}
