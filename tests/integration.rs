use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use function::app;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn handles_a_valid_event() {
    let data = json!({"name": "tiger", "customerId": "01234"});
    let request = Request::post("/")
        .header("content-type", "application/json")
        .header("ce-id", "1")
        .header("ce-source", "/test/integration")
        .header("ce-type", "test")
        .header("ce-specversion", "1.0")
        .body(Body::from(data.to_string()))
        .unwrap();

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers();
    assert_eq!(headers["content-type"], "application/json");
    assert_eq!(headers["ce-type"], "echo");
    assert_eq!(headers["ce-source"], "function.eventViewer");
    assert!(headers.contains_key("ce-id"));
    let body = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(serde_json::from_slice::<Value>(&body).unwrap(), data);
}

#[tokio::test]
async fn rejects_a_request_that_is_not_a_cloud_event() {
    let request = Request::post("/")
        .header("content-type", "application/json")
        .body(Body::from("{}"))
        .unwrap();

    let response = app().oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn reports_health() {
    for path in ["/health/liveness", "/health/readiness"] {
        let request = Request::get(path).body(Body::empty()).unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK, "{path}");
    }
}
