use axum::http::StatusCode;
use cloudevents::{AttributesReader, Event, EventBuilder, EventBuilderV10};
use function::{Customer, handle};
use serde_json::{Value, json};

fn event_builder() -> EventBuilderV10 {
    EventBuilderV10::new()
        .id("01234")
        .ty("com.example.cloudevents.test")
        .source("/test")
}

fn event_with(data: Value) -> Event {
    event_builder()
        .data("application/json", data)
        .build()
        .unwrap()
}

#[tokio::test]
async fn handles_a_valid_event() {
    let customer = Customer {
        name: "tiger".to_string(),
        customer_id: "01234".to_string(),
    };

    let response = handle(event_with(json!(customer))).await.unwrap();

    assert_eq!(response.ty(), "echo");
    assert_eq!(response.source().to_string(), "function.eventViewer");
    let data = Value::try_from(response.data().unwrap().clone()).unwrap();
    assert_eq!(data, json!({"name": "tiger", "customerId": "01234"}));
}

#[tokio::test]
async fn rejects_missing_data() {
    let (status, _) = handle(event_builder().build().unwrap()).await.unwrap_err();
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rejects_invalid_data() {
    let (status, _) = handle(event_with(json!("not a customer")))
        .await
        .unwrap_err();
    assert_eq!(status, StatusCode::BAD_REQUEST);
}
