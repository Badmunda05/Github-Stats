use axum::{
    extract::Request,
    middleware::{self, Next},
    response::Response,
};
use tower::Layer;
use vercel_runtime::{axum::VercelLayer, run, Error};
async fn original_path(mut req: Request, next: Next) -> Response {
    if req.uri().path() == "/api/handler" {
        let query = req.uri().query().unwrap_or_default();
        let mut path = String::new();
        let mut args = url::form_urlencoded::Serializer::new(String::new());
        for (key, val) in url::form_urlencoded::parse(query.as_bytes()) {
            if key == "__path" {
                path = val.into_owned()
            } else {
                args.append_pair(&key, &val);
            }
        }
        let args = args.finish();
        if path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/.-_".contains(&b))
        {
            if let Ok(uri) = format!("/{}?{}", path.trim_start_matches('/'), args).parse() {
                *req.uri_mut() = uri
            }
        }
    }
    next.run(req).await
}
#[tokio::main]
async fn main() -> Result<(), Error> {
    let app = github_stats::router().layer(middleware::from_fn(original_path));
    run(VercelLayer::new().layer(app)).await
}
