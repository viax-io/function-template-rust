# Rust Cloud Events Function

Welcome to your new Rust function project! The boilerplate function code can
be found in [`src/lib.rs`](./src/lib.rs). This function is meant to respond to
[Cloud Events](https://cloudevents.io/).

## Getting started

1. Set the name of your function in [`viax.yaml`](./viax.yaml).
2. Replace the example code in `handle` with your own.

The routes are defined in `app` in the same file. The HTTP server and graceful
shutdown are set up in [`src/main.rs`](./src/main.rs).

You can also rename the package in [`Cargo.toml`](./Cargo.toml). Commit
`Cargo.lock`, so that the platform builds with the same dependency versions.

## Local execution

Requires Rust 1.89 or later.

```console
cargo run
```

The function listens on port `8080`, or on the port set in the `PORT`
environment variable, and exposes three endpoints.

* `/` The endpoint for your function.
* `/health/readiness` The endpoint for a readiness health check
* `/health/liveness` The endpoint for a liveness health check

You can use `curl` to `POST` an event to the function endpoint:

```console
curl -i -X POST -d '{"name": "Tiger", "customerId": "0123456789"}' \
  -H'Content-type: application/json' \
  -H'Ce-id: 1' \
  -H'Ce-source: cloud-event-example' \
  -H'Ce-type: dev.knative.example' \
  -H'Ce-specversion: 1.0' \
  http://localhost:8080
```

The example function echoes the event data back in a new event. It responds with
`HTTP 400 Bad Request` if the request is not a valid CloudEvent, or if its data
is missing or cannot be parsed as a `Customer`.

## Handle Signature

```rust
pub async fn handle(event: Event) -> Result<Event, (StatusCode, String)>
```

* Return `Ok(event)` to send the event back to the caller as the response.
* Return `Err((status, message))` to respond with a specific HTTP status code.

`handle` is an [axum](https://docs.rs/axum) handler, so it can take other
extractors and return any type that implements `IntoResponse`. For example, use
`Result<StatusCode, (StatusCode, String)>` if your function has no response
event. See the [CloudEvents Rust SDK](https://docs.rs/cloudevents-sdk) for
working with events.

### Health Checks

Both health checks respond with `200 OK` while the server is running. If your
function depends on other services, replace `healthy` with your own checks.

## Testing

This function project includes a [unit test](./tests/unit.rs) and an
[integration test](./tests/integration.rs).

```console
cargo test
```

## Packaging

```console
./build.sh
```

This checks that the function compiles and creates `fn.zip` with its sources.
The binary is built by the viax platform, for the `runtime` set in `viax.yaml`.
