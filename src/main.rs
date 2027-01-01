use std::env;
#[tokio::main]
async fn main() {
    let router = github_stats::router();
    let port = env::var("PORT").unwrap_or("3000".into());
    let socket = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .unwrap();
    println!("GitHub Stats http://localhost:{port}");
    axum::serve(socket, router).await.unwrap();
}
