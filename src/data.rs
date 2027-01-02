use super::*;
use std::{collections::HashMap, time::Instant};
use tokio::sync::{Mutex, Semaphore};
type Entry = (Instant, Arc<Vec<u8>>);
pub struct App {
    client: reqwest::Client,
    cache: Mutex<HashMap<String, Entry>>,
    locks: Vec<Mutex<()>>,
    slots: Semaphore,
}
impl App {
    pub fn new() -> Self {
        Self {
            client: reqwest::Client::builder()
                .user_agent("Pbx-Studio-Github-Stats")
                .timeout(Duration::from_secs(9))
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .unwrap(),
            cache: Mutex::new(HashMap::new()),
            locks: (0..97).map(|_| Mutex::new(())).collect(),
            slots: Semaphore::new(16),
        }
    }
    async fn fetch(&self, url: String, auth: bool, max: usize) -> Result<Arc<Vec<u8>>> {
        let idx = url.bytes().fold(0usize, |a, b| (a * 31 + b as usize) % 97);
        let _lock = self.locks[idx].lock().await;
        if let Some((t, b)) = self.cache.lock().await.get(&url) {
            if t.elapsed().as_secs() < 600 {
                return Ok(b.clone());
            }
        }
        let _slot = self.slots.acquire().await.unwrap();
        let mut r = self.client.get(&url).header("Accept-Language", "en-US");
        if auth && url.starts_with("https://api.github.com/") {
            if let Ok(token) = env::var("GH_STATS_TOKEN") {
                r = r.bearer_auth(token)
            }
        }
        let mut res = r.send().await.map_err(|_| "GitHub network error")?;
        match res.status().as_u16() {
            200 => {}
            204 => return Ok(Arc::new(b"[]".to_vec())),
            403 | 429 => return Err("GitHub rate limit reached"),
            404 => return Err("Public resource not found"),
            _ => return Err("GitHub is unavailable"),
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = res.chunk().await.map_err(|_| "Incomplete response")? {
            if bytes.len() + chunk.len() > max {
                return Err("Response too large");
            }
            bytes.extend_from_slice(&chunk);
        }
        let buf = Arc::new(bytes);
        let mut cache = self.cache.lock().await;
        cache.retain(|_, (t, _)| t.elapsed().as_secs() < 600);
        while cache.len() >= 512
            || cache.values().map(|e| e.1.len()).sum::<usize>() + buf.len() > 32_000_000
        {
            if let Some(old) = cache
                .iter()
                .min_by_key(|(_, e)| e.0)
                .map(|(k, _)| k.clone())
            {
                cache.remove(&old);
            } else {
                break;
            }
        }
        cache.insert(url, (Instant::now(), buf.clone()));
        Ok(buf)
    }
    pub async fn api(&self, path: &str, auth: bool) -> Result<V> {
        let bytes = self
            .fetch(format!("https://api.github.com/{path}"), auth, 5_000_000)
            .await?;
        serde_json::from_slice(&bytes).map_err(|_| "Unreadable GitHub data")
    }
    pub async fn avatar(&self, id: u64) -> String {
        if let Ok(b) = self
            .fetch(
                format!("https://avatars.githubusercontent.com/u/{id}?s=128"),
                false,
                160000,
            )
            .await
        {
            let kind = if b.starts_with(b"\x89PNG\r\n\x1a\n") {
                "png"
            } else if b.starts_with(b"\xff\xd8\xff") {
                "jpeg"
            } else if b.get(8..12) == Some(b"WEBP") {
                "webp"
            } else {
                return String::new();
            };
            return format!("data:image/{kind};base64,{}", STANDARD.encode(&*b));
        }
        String::new()
    }
    async fn views(&self, u: &str, read: bool) -> Result<u64> {
        let key = format!("profile-views:{}", u.to_ascii_lowercase());
        let url = env::var("UPSTASH_REDIS_REST_URL");
        let token = env::var("UPSTASH_REDIS_REST_TOKEN");
        if env::var_os("VERCEL").is_some() || url.is_ok() || token.is_ok() {
            let url = url.map_err(|_| "Missing Redis URL")?;
            if !url.starts_with("https://") {
                return Err("Invalid Redis URL");
            }
            let v = self
                .client
                .post(url)
                .bearer_auth(token.map_err(|_| "Missing Redis token")?)
                .json(&[if read { "GET" } else { "INCR" }, &key])
                .send()
                .await
                .map_err(|_| "Redis unavailable")?
                .error_for_status()
                .map_err(|_| "Redis unavailable")?
                .json::<V>()
                .await
                .map_err(|_| "Redis error")?;
            if read && v.get("result") == Some(&V::Null) {
                return Ok(0);
            }
            return v["result"]
                .as_u64()
                .or_else(|| v["result"].as_str()?.parse().ok())
                .ok_or("Redis error");
        }
        tokio::task::spawn_blocking(move||->rusqlite::Result<u64>{
let dir=env::var("STATS_DATA_DIR").unwrap_or(".stats-data".into());
let _=std::fs::create_dir_all(&dir);
let db=rusqlite::Connection::open(std::path::Path::new(&dir).join("views.sqlite"))?;
db.execute_batch("PRAGMA busy_timeout=3000; CREATE TABLE IF NOT EXISTS views (id TEXT PRIMARY KEY, hits INTEGER NOT NULL)")?;
let sql=if read{"SELECT coalesce((SELECT hits FROM views WHERE id=?1),0)"}else{"INSERT INTO views VALUES (?1,1) ON CONFLICT(id) DO UPDATE SET hits=hits+1 RETURNING hits"};
db.query_row(sql,[key],|r|r.get(0))}).await.map_err(|_|"Counter error")?.map_err(|_|"Counter storage unavailable")
    }
}
pub fn calendar(html: &str) -> Result<V> {
    let re = |p| Regex::new(p).unwrap();
    let tips: HashMap<_, _> =
        re(r#"<tool-tip\b[^>]*\bfor="([^"]+)"[^>]*>\s*(No|[\d,]+) contributions?"#)
            .captures_iter(html)
            .map(|c| {
                (
                    c[1].to_string(),
                    c[2].replace(',', "").parse::<u64>().unwrap_or(0),
                )
            })
            .collect();
    let id = re(r#"\bid="([^"]+)""#);
    let date = re(r#"data-date="([^"]+)""#);
    let mut rows = BTreeMap::new();
    for cell in re(r"<td\b[^>]*data-date=[^>]*>").find_iter(html) {
        let c = cell.as_str();
        if let (Some(i), Some(d)) = (id.captures(c), date.captures(c)) {
            let day = NaiveDate::parse_from_str(&d[1], "%Y-%m-%d").map_err(|_| "Invalid date")?;
            rows.insert(day, *tips.get(&i[1]).ok_or("Calendar format unavailable")?);
        }
    }
    let mut days = vec![];
    let (mut run, mut longest, mut total, mut active, mut prior) = (0, 0, 0, 0, 0);
    let mut prev = None;
    for (d, n) in rows.iter().skip(rows.len().saturating_sub(366)) {
        if let Some(last) = prev {
            if d.signed_duration_since(last).num_days() != 1 {
                return Err("Incomplete GitHub calendar");
            }
        }
        prev = Some(*d);
        total += n;
        prior = run;
        if *n > 0 {
            run += 1;
            active += 1
        } else {
            run = 0
        }
        longest = longest.max(run);
        days.push(json!({"date":d.to_string(),"count":n,"level":match n{0=>0,1..=3=>1,4..=7=>2,8..=12=>3,_=>4}}));
    }
    let through = prev.ok_or("Calendar unavailable")?;
    Ok(
        json!({"days":days,"through":through.to_string(),"total":total,"active":active,"longest":longest,"current":if run==0{prior}else{run}}),
    )
}
pub fn pins(html: &str) -> Vec<V> {
    let mut out = vec![];
    if !Regex::new(r"(?is)<h2\b[^>]*>\s*Pinned\b")
        .unwrap()
        .is_match(html)
    {
        return out;
    }
    let re = Regex::new(r#"href="/([\w-]+/[\w.-]+)""#).unwrap();
    for part in html.split("pinned-item-list-item-content").skip(1).take(6) {
        if let Some(m) = re.captures(part.split("</li>").next().unwrap()) {
            out.push(json!({"fullName":&m[1]}))
        }
    }
    out
}
fn project(r: &V) -> V {
    json!({"name":r["name"],"stars":r["stargazers_count"],"forks":r["forks_count"],"language":r["language"],"description":r["description"],"pushed":r["pushed_at"].as_str().and_then(|x|x.get(..10)),"branch":r["default_branch"],"issues":r["open_issues_count"],"watchers":r["subscribers_count"],"license":r["license"]["spdx_id"],"topics":r["topics"],"size":r["size"],"created":r["created_at"],"updated":r["updated_at"]})
}
pub fn summarize(u: &V, rs: &[V], studio: bool) -> V {
    let mut rows: Vec<_> = rs
        .iter()
        .filter(|r| r["fork"] == false && r["private"] == false)
        .map(project)
        .collect();
    let mut langs = BTreeMap::new();
    for r in &rows {
        if let Some(l) = r["language"].as_str() {
            *langs.entry(l.to_owned()).or_insert(0u64) += 1
        }
    }
    let mut languages: Vec<_> = langs.into_iter().collect();
    languages.sort_by_key(|r| std::cmp::Reverse(r.1));
    let sum = |k: &str| rows.iter().filter_map(|r| r[k].as_u64()).sum::<u64>();
    let stars = sum("stars");
    let forks = sum("forks");
    let limit = if studio { 4 } else { 10 };
    rows.sort_by_key(|r| std::cmp::Reverse(r["pushed"].as_str().unwrap_or("").to_string()));
    let recent: Vec<_> = rows
        .iter()
        .filter(|r| !r["pushed"].is_null())
        .take(limit)
        .cloned()
        .collect();
    rows.sort_by_key(|r| std::cmp::Reverse((r["stars"].as_u64(), r["forks"].as_u64())));
    json!({"login":u["login"],"id":u["id"],"name":u["name"],"since":u["created_at"].as_str().and_then(|x|x.get(..4)),"bio":u["bio"],"followers":u["followers"],"following":u["following"],"publicRepos":u["public_repos"],"originals":rows.len(),"sampled":rs.len(),"partial":(rs.len()as u64)<u["public_repos"].as_u64().unwrap_or(0),"stars":stars,"forks":forks,"languages":languages,"recent":recent,"top":rows.into_iter().take(limit).collect::<Vec<_>>()})
}
pub async fn load(app: &App, u: &str, k: &str, q: &Q, studio: bool, read: bool) -> Result<V> {
    match k {
        "views" => return Ok(json!({"login":u,"views":app.views(u,read).await?})),
        "typing" => {
            return Ok(json!({"login":u,"message":param(q,"text",&format!("Hello, I’m @{u}"))}))
        }
        "quote" => return Ok(json!({"login":u})),
        "repo" => {
            let (owner, repo) = slug(u, param(q, "repo", ""))?;
            let r = app.api(&format!("repos/{owner}/{repo}"), true).await?;
            if r["private"] != false {
                return Err("Public repository not found");
            }
            return Ok(json!({"login":owner,"project":project(&r)}));
        }
        "streak" | "contribution-act" | "pinned" => {
            let mut url = format!("https://github.com/users/{u}/contributions");
            if let Ok(y) = param(q, "year", "").parse::<u16>() {
                if (2008..=Utc::now().format("%Y").to_string().parse().unwrap()).contains(&y) {
                    url += &format!("?from={y}-01-01&to={y}-12-31")
                }
            }
            if k == "pinned" {
                url = format!("https://github.com/{u}")
            }
            let b = app.fetch(url, false, 4_000_000).await?;
            let s = String::from_utf8_lossy(&b);
            let mut v = if k == "pinned" {
                json!({"pinned":pins(&s)})
            } else {
                calendar(&s)?
            };
            v["login"] = json!(u);
            return Ok(v);
        }
        "about" if u.is_empty() => return Ok(json!({"login":"About me"})),
        _ => {}
    }
    let user = app.api(&format!("users/{u}"), true).await?;
    let mut rows = vec![];
    if !matches!(k, "followers" | "about") {
        for i in 1..=5 {
            if rows.len() as u64 >= user["public_repos"].as_u64().unwrap_or(0) {
                break;
            }
            let page = app
                .api(
                    &format!("users/{u}/repos?type=owner&sort=pushed&per_page=100&page={i}"),
                    true,
                )
                .await?;
            let results = page.as_array().ok_or("Missing public repositories")?;
            rows.extend(results.iter().cloned());
            if results.len() < 100 {
                break;
            }
        }
    }
    let mut v = summarize(&user, &rows, studio);
    if k == "showcase" || (k == "stats" && !studio) {
        v["gists"] = user["public_gists"].clone();
        // Use only public search results. Missing scopes / rate limits should not look like zero.
        let searches = [
            (
                "commits",
                format!("search/commits?q=author:{u}+is:public&per_page=1"),
            ),
            (
                "prs",
                format!("search/issues?q=author:{u}+type:pr+is:public&per_page=1"),
            ),
            (
                "issues",
                format!("search/issues?q=author:{u}+type:issue+is:public&per_page=1"),
            ),
            (
                "reviews",
                format!("search/issues?q=reviewed-by:{u}+type:pr+is:public&per_page=1"),
            ),
        ];
        let mut results = stream::iter(searches.map(|(k, p)| (k.to_string(), p)))
            .map(|(key, path)| async move {
                (
                    key,
                    tokio::time::timeout(Duration::from_secs(5), app.api(&path, true)).await,
                )
            })
            .buffer_unordered(4);
        while let Some((key, result)) = results.next().await {
            if let Ok(Ok(r)) = result {
                if r["incomplete_results"] == false && r["total_count"].is_u64() {
                    v[key] = r["total_count"].clone()
                }
            }
        }
    }
    if k == "langstack" && !studio {
        let paths: Vec<_> = rows
            .iter()
            .filter(|r| {
                r["private"] == false
                    && (r["fork"] == false || param(q, "include_forks", "false") == "true")
            })
            .filter_map(|r| r["name"].as_str())
            .take(100)
            .map(|r| format!("repos/{u}/{r}/languages"))
            .collect();
        let mut stream = stream::iter(paths)
            .map(|p| async move { app.api(&p, true).await })
            .buffer_unordered(8);
        let mut totals = BTreeMap::new();
        let mut complete = true;
        let until = tokio::time::Instant::now() + Duration::from_secs(9);
        loop {
            let r = match tokio::time::timeout_at(until, stream.next()).await {
                Ok(Some(r)) => r,
                Ok(None) => break,
                Err(_) => {
                    complete = false;
                    break;
                }
            };
            if let Ok(V::Object(map)) = r {
                for (key, value) in map {
                    *totals.entry(key).or_insert(0u64) += value.as_u64().unwrap_or(0)
                }
            } else {
                complete = false;
                break;
            }
        }
        if complete {
            let mut sorted: Vec<_> = totals.into_iter().collect();
            sorted.sort_by_key(|r| std::cmp::Reverse(r.1));
            v["languages"] = json!(sorted);
            v["bytes"] = json!(true)
        }
    }
    if matches!(k, "profile" | "about" | "banner" | "showcase")
        && param(q, "avatar", "true") != "false"
        && param(q, "format", "svg") != "json"
    {
        if let Some(id) = user["id"].as_u64() {
            v["photo"] = json!(app.avatar(id).await)
        }
    }
    if k == "showcase" {
        let (cal, pinned) = tokio::join!(
            app.fetch(format!("https://github.com/users/{u}/contributions"), false, 4_000_000),
            app.fetch(format!("https://github.com/{u}"), false, 4_000_000)
        );
        // Missing upstream sections remain null, never falsely displayed as zero.
        if let Ok(bytes) = cal {
            if let Ok(calendar) = calendar(&String::from_utf8_lossy(&bytes)) {
                v["streak"] = calendar;
            }
        }
        if let Ok(bytes) = pinned {
            v["pinned"] = json!(pins(&String::from_utf8_lossy(&bytes)));
        }
    }
    if k == "trophies" {
        v["awards"] = json!(["originals", "stars", "forks", "followers"]
            .map(|key| json!({"metric":key,"count":v[key]})))
    }
    Ok(v)
}

