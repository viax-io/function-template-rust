use tokio::{
    net::TcpListener,
    signal::unix::{SignalKind, signal},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    let mut sigterm = signal(SignalKind::terminate())?;

    println!("listening on :{port}");
    axum::serve(listener, function::app())
        // let in-flight requests finish before exiting
        .with_graceful_shutdown(async move {
            tokio::select! {
                _ = sigterm.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
            println!("shutting down");
        })
        .await?;
    Ok(())
}
