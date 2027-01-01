use serde_json::Value;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::Duration;
struct Local(Child, PathBuf, String);
impl Drop for Local {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
        let _ = std::fs::remove_dir_all(&self.1);
    }
}
async fn start() -> Local {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let dir = std::env::temp_dir().join(format!("stats-{}-{port}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let child = Command::new(env!("CARGO_BIN_EXE_github-stats"))
        .env("PORT", port.to_string())
        .env("STATS_DATA_DIR", &dir)
        .env_remove("UPSTASH_REDIS_REST_URL")
        .env_remove("UPSTASH_REDIS_REST_TOKEN")
        .env_remove("VERCEL")
        .spawn()
        .unwrap();
    let app = Local(child, dir, format!("http://127.0.0.1:{port}"));
    for _ in 0..60 {
        if app
            .client()
            .get(format!("{}/health", app.2))
            .send()
            .await
            .is_ok()
        {
            return app;
        }
        tokio::time::sleep(Duration::from_millis(100)).await
    }
    panic!("Server did not start")
}
impl Local {
    fn client(&self) -> reqwest::Client {
        reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(45))
            .build()
            .unwrap()
    }
    async fn get(&self, path: &str) -> String {
        let response = self
            .client()
            .get(format!("{}{path}", self.2))
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200, "{path}");
        response.text().await.unwrap()
    }
}
#[tokio::test]
async fn counts_ignore_preview_and_head() {
    let app = start().await;
    let url = "/api/views?username=DEMO&format=json";
    app.client()
        .head(format!("{}{url}", app.2))
        .send()
        .await
        .unwrap();
    for (path, expected) in [
        (format!("{url}&preview=1"), 0),
        (url.into(), 1),
        (url.to_lowercase(), 2),
        (format!("{url}&preview=1"), 2),
    ] {
        let v: Value = serde_json::from_str(&app.get(&path).await).unwrap();
        assert_eq!(v["views"], expected);
    }
}
#[tokio::test]
async fn static_and_public_routes() {
    let app = start().await;
    for path in [
        "/",
        "/studio.html",
        "/style.css",
        "/phantom.svg",
        "/api/themes",
        "/api/typing?text=Hello",
        "/api/quote",
        "/api/contact?platform=gmail",
        "/api/about?query=hello",
    ] {
        assert!(!app.get(path).await.is_empty())
    }
}
#[tokio::test]
#[ignore = "Makes public GitHub requests; optional GH_STATS_TOKEN"]
async fn live_cards() {
    let app = start().await;
    for k in "stats profile views langstack top-repos streak contact contributors activity contribution-act followers stars forks pinned trophies banner about repo typing quote".split_whitespace(){
 let svg=app.get(&format!("/api/{k}?username=Badmunda05&repo=Badmunda05/Github-Stats&preview=1")).await;
 assert!(svg.starts_with("<svg")&&svg.ends_with("</svg>"),"{k}");
 }
    for k in "profile stats languages projects repo activity banner pinned streak contributions trophies typing".split_whitespace(){
 let path=format!("/api/card?type={k}&username=Badmunda05&repo=Github-Stats");
 assert!(app.get(&path).await.starts_with("<svg"));
 let _:Value=serde_json::from_str(&app.get(&(path+"&format=json")).await).unwrap();
 }
}
