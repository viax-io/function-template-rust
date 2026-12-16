use axum::{
    Router,
    http::StatusCode,
    routing::{get, post},
};
use cloudevents::{AttributesReader, Event, EventBuilder, EventBuilderV10};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The payload this example expects in the event data.
/// Replace it with your own type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Customer {
    pub name: String,
    pub customer_id: String,
}

/// Your CloudEvents function, invoked with each request. This is an example
/// function which logs the incoming event and echoes the received event data
/// to the caller.
///
/// The returned event is sent back as the response. Return an error to respond
/// with a specific HTTP status code and message.
pub async fn handle(event: Event) -> Result<Event, (StatusCode, String)> {
    // YOUR CODE HERE
    println!(
        "received event: id={} type={} source={}",
        event.id(),
        event.ty(),
        event.source()
    );

    let data = event
        .data()
        .cloned()
        .ok_or_else(|| (StatusCode::BAD_REQUEST, "event has no data".to_string()))?;
    let customer: Customer = Value::try_from(data)
        .and_then(serde_json::from_value)
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("invalid event data: {e}")))?;

    // respond with a new CloudEvent
    EventBuilderV10::new()
        .id(uuid::Uuid::new_v4().to_string())
        .source("function.eventViewer")
        .ty("echo")
        .data("application/json", json!(customer))
        .build()
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("failed to build response event: {e}"),
            )
        })
}

/// Exposes the function and its health checks over HTTP.
pub fn app() -> Router {
    Router::new()
        .route("/", post(handle))
        .route("/health/liveness", get(healthy))
        .route("/health/readiness", get(healthy))
}

/// Reports that the function is up. Replace it with your own checks if the
/// function depends on other services.
async fn healthy() -> &'static str {
    "OK"
}
