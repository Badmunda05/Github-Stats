use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::get,
    Form, Router,
};
use base64::{engine::general_purpose::STANDARD, Engine};
use chrono::{NaiveDate, Utc};
use futures::{stream, StreamExt};
use regex::Regex;
use serde_json::{json, Value as V};
use std::{
    collections::BTreeMap,
    env,
    sync::{Arc, LazyLock},
    time::Duration,
};
mod cards;
mod data;
mod editor;
mod social;
type Q = BTreeMap<String, String>;
type Result<T> = std::result::Result<T, &'static str>;
type Palette = [String; 5];
static THEMES: LazyLock<[BTreeMap<String, Palette>; 2]> =
    LazyLock::new(|| serde_json::from_str(include_str!("themes.json")).unwrap());
const CARDS: [(&str, &str, &str); 20] = [
    ("stats", "Stats", "📈"),
    ("profile", "Profile", "👤"),
    ("views", "Profile Views", "👁️"),
    ("langstack", "Top Languages", "💻"),
    ("top-repos", "Top Repos", "🏅"),
    ("streak", "Streak", "🔥"),
    ("contact", "Contact", "💌"),
    ("contributors", "Contributors", "👥"),
    ("activity", "Recent Activity", "⚡"),
    ("contribution-act", "Contributions", "🟩"),
    ("followers", "Followers", "👥"),
    ("stars", "Total Stars", "⭐"),
    ("forks", "Total Forks", "🍴"),
    ("pinned", "Pinned", "📌"),
    ("trophies", "Trophies", "🏆"),
    ("banner", "Banner", "🖼️"),
    ("about", "About", "🪪"),
    ("repo", "Repository", "📦"),
    ("typing", "Typing", "⌨️"),
    ("quote", "Code Quote", "💬"),
];
const STUDIO: [&str; 12] = [
    "profile",
    "stats",
    "languages",
    "projects",
    "repo",
    "activity",
    "banner",
    "pinned",
    "streak",
    "contributions",
    "trophies",
    "typing",
];
fn canonical(k: &str) -> &str {
    match k {
        "contributions" | "contrib-act" | "contrib" => "contribution-act",
        "projects" | "top" => "top-repos",
        "languages" => "langstack",
        _ => k,
    }
}
fn param<'a>(q: &'a Q, k: &str, d: &'a str) -> &'a str {
    q.get(k)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(d)
}
fn num(q: &Q, k: &str, d: usize, lo: usize, hi: usize) -> usize {
    param(q, k, "").parse().unwrap_or(d).clamp(lo, hi)
}
fn valid(u: &str) -> bool {
    (1..=39).contains(&u.len())
        && !u.starts_with('-')
        && !u.ends_with('-')
        && !u.contains("--")
        && u.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}
fn slug<'a>(u: &'a str, raw: &'a str) -> Result<(&'a str, &'a str)> {
    let s = raw
        .trim_start_matches("https://github.com/")
        .trim_end_matches('/');
    let (a, b) = s.split_once('/').unwrap_or((u, s));
    if !valid(a)
        || b.len() > 100
        || b.trim_matches('.').is_empty()
        || !b
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
    {
        return Err("Enter a public owner/repository");
    }
    Ok((a, b))
}
fn esc(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn reply(status: u16, mime: &str, body: String, cache: bool) -> Response {
    (StatusCode::from_u16(status).unwrap(),[("content-type",mime),("x-content-type-options","nosniff"),("referrer-policy","no-referrer"),("access-control-allow-origin","*"),("cache-control",if cache{"public, max-age=300, s-maxage=600"}else{"no-store"}),("content-security-policy","default-src 'none'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'")],body).into_response()
}
const SVG: &str = "image/svg+xml; charset=utf-8";
const JSON: &str = "application/json";
async fn api(
    State(app): State<Arc<data::App>>,
    Path(route): Path<String>,
    Query(q): Query<Q>,
    method: Method,
) -> Response {
    let studio = route == "card";
    let key = if studio {
        param(&q, "type", "profile")
    } else {
        &route
    };
    let k = canonical(key);
    let palettes = &THEMES[studio as usize];
    if k == "themes" {
        return reply(200,JSON,json!({"count":palettes.len(),"themes":palettes.keys().collect::<Vec<_>>(),"studio":THEMES[1].keys().collect::<Vec<_>>()}).to_string(),true);
    }
    if !CARDS.iter().any(|c| c.0 == k) || (studio && !STUDIO.contains(&key)) {
        return reply(
            404,
            JSON,
            json!({"error":"Unknown card"}).to_string(),
            false,
        );
    }
    let u = param(&q, "username", if studio { "Badmunda05" } else { "" });
    let theme = param(&q, "theme", "jamun");
    let palette = if theme == "random" {
        palettes
            .values()
            .nth(Utc::now().timestamp_subsec_nanos() as usize % palettes.len())
    } else {
        palettes.get(theme)
    };
    let json_out = param(&q, "format", "svg") == "json" || param(&q, "debug", "0") == "1";
    let result = async {
        if palette.is_none() || !matches!(param(&q, "format", "svg"), "svg" | "json") {
            return Err("Invalid theme or format");
        }
        if !valid(u)
            && !matches!(
                k,
                "contact" | "contributors" | "repo" | "typing" | "about" | "quote"
            )
        {
            return Err("Enter a valid GitHub username");
        }
        if !u.is_empty() && !valid(u) {
            return Err("Invalid username");
        }
        if k == "contact" {
            return social::badges(&q);
        }
        if k == "contributors" {
            return social::people(&app, u, &q).await;
        }
        let v = data::load(
            &app,
            u,
            k,
            &q,
            studio,
            method == Method::HEAD || param(&q, "preview", "0") == "1",
        )
        .await?;
        if json_out {
            return Ok(v.to_string());
        }
        Ok(cards::render(k, &v, &q, palette.unwrap(), studio))
    };
    let use_json = json_out && !matches!(k, "contact" | "contributors");
    match tokio::time::timeout(Duration::from_secs(32), result)
        .await
        .unwrap_or(Err("Timed out fetching public data"))
    {
        Ok(b) => reply(
            200,
            if use_json { JSON } else { SVG },
            b,
            k != "views" && theme != "random",
        ),
        Err(e) => {
            let status = if e.contains("not found") {
                404
            } else if e.contains("Invalid") || e.starts_with("Enter") {
                400
            } else {
                502
            };
            if use_json {
                reply(status, JSON, json!({"error":e}).to_string(), false)
            } else {
                reply(
                    status,
                    SVG,
                    format!(
                        r##"<svg xmlns="http://www.w3.org/2000/svg" width="620" height="80"><rect width="620" height="80" rx="16" fill="#25173c"/><text x="20" y="46" fill="white" font-family="sans-serif">{}</text></svg>"##,
                        esc(e)
                    ),
                    false,
                )
            }
        }
    }
}
fn page(h: HeaderMap, q: Q, studio: bool) -> Response {
    reply(
        200,
        "text/html; charset=utf-8",
        editor::html(&h, &q, studio),
        false,
    )
}
pub fn router() -> Router {
    let router = Router::new()
        .route(
            "/",
            get(|h: HeaderMap, Query(q): Query<Q>| async move { page(h, q, false) })
                .post(|h: HeaderMap, Form(q): Form<Q>| async move { page(h, q, false) }),
        )
        .route(
            "/studio.html",
            get(|h: HeaderMap, Query(q): Query<Q>| async move { page(h, q, true) }),
        )
        .route(
            "/phantom.svg",
            get(|| async { reply(200, SVG, include_str!("../public/phantom.svg").into(), true) }),
        )
        .route(
            "/style.css",
            get(|| async {
                reply(
                    200,
                    "text/css",
                    include_str!("../public/style.css").into(),
                    true,
                )
            }),
        )
        .route("/health", get(|| async { "ok" }))
        .route(
            "/api/{route}",
            get(api).options(|| async {
                (
                    [
                        ("access-control-allow-origin", "*"),
                        ("access-control-allow-methods", "GET, HEAD, OPTIONS"),
                    ],
                    (),
                )
            }),
        )
        .with_state(Arc::new(data::App::new()));
    router
}

#[cfg(test)]
mod tests;
