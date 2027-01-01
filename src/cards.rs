use super::*;
pub fn svg(w: usize, h: usize, title: &str, body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" font-family="system-ui,Arial,sans-serif" fill="white"><title>{}</title>{body}</svg>"#,
        esc(title)
    )
}
fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    } else {
        s.into()
    }
}
fn label(x: usize, y: usize, size: usize, color: &str, value: &str) -> String {
    format!(
        r#"<text x="{x}" y="{y}" font-size="{size}" font-weight="600" fill="{color}">{}</text>"#,
        esc(value)
    )
}
fn rect(x: usize, y: usize, w: usize, h: usize, r: usize, c: &str, opacity: f32) -> String {
    format!(
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{c}" opacity="{opacity}"/>"#
    )
}
fn hex(s: &str, d: &str) -> String {
    let raw = s.trim_start_matches('#');
    if matches!(raw.len(), 3 | 6 | 8) && raw.bytes().all(|b| b.is_ascii_hexdigit()) {
        format!("#{raw}")
    } else {
        d.to_owned()
    }
}
fn typing(v: &V, q: &Q, p: &Palette) -> String {
    let w = num(q, "width", 720, 160, 1400);
    let h = num(q, "height", 86, 38, 420);
    let size = num(q, "size", 28, 10, 64).min(h - 10);
    let speed = num(q, "speed", 80, 20, 500);
    let pause = num(q, "pause", 1300, 0, 10000);
    let lines: Vec<_> = v["message"]
        .as_str()
        .unwrap_or("")
        .split(';')
        .take(10)
        .map(|s| short(s.trim(), 90))
        .collect();
    let motion = param(q, "animate", "true") != "false";
    let colors: Vec<_> = param(q, "color", &p[3]).split(',').collect();
    let a = hex(colors[0], &p[3]);
    let b = hex(colors.get(1).unwrap_or(&""), &a);
    let mut body = format!(
        r#"<defs><linearGradient id="ink"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient></defs>"#
    );
    body += &rect(0, 0, w, h, 10, &hex(param(q, "bg", ""), "transparent"), 1.);
    let max = lines
        .iter()
        .map(|s| s.chars().count())
        .max()
        .unwrap_or(1)
        .max(1);
    let duration = (speed * max + pause) * lines.len();
    let step = 100. / lines.len() as f64;
    for (i, s) in lines.iter().enumerate() {
        let count = s.chars().count().max(1);
        let fs = size.min(((w - 20) * 10 / (count + 1) / 6).max(8));
        let width = ((count + 1) * fs * 6 / 10).min(w - 10);
        let x = if param(q, "center", "false") == "true" {
            (w - width) / 2
        } else {
            8
        };
        let y = (h + fs * 7 / 10) / 2;
        let percent = (speed * max) as f64 / (speed * max + pause) as f64 * step * 0.85;
        let close = if param(q, "erase", "true") == "false" {
            step * 0.999
        } else {
            step * 0.86
        };
        let cursor = if param(q, "cursor", "true") == "false" {
            ""
        } else {
            "▏"
        };
        let weight = if param(q, "weight", "") == "700" {
            "700"
        } else {
            "500"
        };
        let font = esc(param(q, "font", "monospace"));
        let delay = i * duration / lines.len();
        if motion {
            body += &format!(
                r#"<style>@keyframes t{i}{{0%{{width:0}}{percent}%,{close}%{{width:{width}px}}{step}%,100%{{width:0}}}}#w{i}{{animation:t{i} {duration}ms steps({count}) {delay}ms infinite}}@media(prefers-reduced-motion:reduce){{#w{i}{{animation:none;width:{}px}}}}</style>"#,
                if i == 0 { width } else { 0 }
            );
        }
        body += &format!(
            r#"<clipPath id="c{i}"><rect id="w{i}" x="{x}" width="{}" height="{h}"/></clipPath><text clip-path="url(#c{i})" x="{x}" y="{y}" font-family="{font},monospace" font-weight="{weight}" font-size="{fs}" fill="url(#ink)" textLength="{width}" lengthAdjust="spacingAndGlyphs">{}</text>"#,
            if motion { 0 } else { width },
            esc(&format!("{s}{cursor}"))
        );
        if !motion {
            break;
        }
    }
    svg(w, h, "Typing", &body)
}
pub fn render(k: &str, v: &V, q: &Q, p: &Palette, studio: bool) -> String {
    if k == "typing" {
        return typing(v, q, p);
    }
    let [bg, fg, muted, a, b] = p;
    let user = v["login"].as_str().unwrap_or("");
    let name = CARDS.iter().find(|t| t.0 == k).unwrap().1;
    let hidden = |key: &str| {
        param(q, "hide", "")
            .split(',')
            .any(|s| s.trim().eq_ignore_ascii_case(key))
    };
    let hide_title = param(q, "hide_title", "false") == "true";
    let radius = num(q, "border_radius", 18, 0, 32);
    let mut w = 760;
    let mut h;
    let mut art = String::new();
    let txt = |key: &str| v[key].as_str().unwrap_or("");
    let mut top = if hide_title { 16 } else { 74 };
    let mut title = name.to_string();
    if matches!(k, "views" | "stars" | "forks" | "followers") {
        w = 288;
        h = 48;
        title.clear();
        art += &label(16, 30, 15, fg, name);
        art += &label(154, 31, 17, a, &v[k].to_string());
    } else if k == "quote" {
        title.clear();
        h = 110;
        let notes = [
            "Build the smallest thing you can test.",
            "Write the test you wish you had yesterday.",
            "Leave the next reader a shorter path.",
            "A clear name saves a comment.",
            "Start with one working example.",
        ];
        art += &label(25, 34, 14, a, "DEV NOTE");
        art += &label(
            25,
            78,
            23,
            fg,
            notes[Utc::now().timestamp() as usize / 86400 % notes.len()],
        );
    } else if matches!(k, "profile" | "banner" | "about") {
        title.clear();
        h = if k == "profile" { 337 } else { 239 };
        let photo = txt("photo");
        let x = if photo.is_empty() { 30 } else { 166 };
        if !photo.is_empty() {
            art += &format!(
                r#"<clipPath id="round"><circle cx="87" cy="87" r="52"/></clipPath><circle cx="87" cy="87" r="57" fill="none" stroke="url(#line)" stroke-width="3" stroke-dasharray="310 48"/><image x="35" y="35" width="104" height="104" clip-path="url(#round)" href="{photo}"/>"#
            );
        }
        let display = param(q, "title", v["name"].as_str().unwrap_or(user));
        art += &label(x, 62, 32, fg, &short(display, 23));
        art += &label(x, 96, 19, a, &format!("@{user}"));
        let bio = param(q, "query", txt("bio"));
        if k == "about" {
            let chars: Vec<char> = bio.chars().collect();
            for (i, chunk) in chars.chunks(46).take(4).enumerate() {
                art += &label(
                    x,
                    126 + i * 27,
                    num(q, "size", 17, 12, 20),
                    muted,
                    &chunk.iter().collect::<String>(),
                )
            }
        } else {
            art += &label(x, 132, 16, muted, &short(bio, 53));
            if param(q, "hide_stats", "false") != "true" {
                for (i, (key, n)) in [
                    ("followers", "Followers"),
                    ("publicRepos", "Public repos"),
                    ("stars", "Stars"),
                    ("forks", "Forks"),
                ]
                .iter()
                .enumerate()
                {
                    let left = 26 + i * 180;
                    art += &rect(left, 162, 167, 64, 12, a, 0.10);
                    art += &label(left + 14, 190, 21, fg, &v[key].to_string());
                    art += &label(left + 14, 211, 13, muted, n)
                }
            }
            if k == "profile" {
                art += &label(28, 266, 13, muted, "PRIMARY LANGUAGES");
                for (i, row) in v["languages"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .take(5)
                    .enumerate()
                {
                    art += &label(
                        28 + i * 144,
                        302,
                        17,
                        a,
                        &short(row[0].as_str().unwrap_or(""), 12),
                    );
                }
            }
        }
    } else if k == "contribution-act" {
        title = format!("{} contributions", v["total"]);
        h = top + 144;
        let days = v["days"].as_array().unwrap();
        let offset = if days.is_empty() {
            0
        } else {
            use chrono::Datelike;
            NaiveDate::parse_from_str(days[0]["date"].as_str().unwrap(), "%Y-%m-%d")
                .unwrap()
                .weekday()
                .num_days_from_sunday() as usize
        };
        for (i, d) in days.iter().enumerate() {
            let j = i + offset;
            let opacity = 0.1 + d["level"].as_u64().unwrap_or(0) as f32 * 0.22;
            art += &format!(
                "<g><title>{}: {}</title>{}</g>",
                d["date"].as_str().unwrap(),
                d["count"],
                rect(28 + j / 7 * 13, top + j % 7 * 13, 10, 10, 2, a, opacity)
            );
        }
        art += &label(
            28,
            top + 119,
            14,
            muted,
            &format!(
                "{} active days   ·   Through {}",
                v["active"],
                txt("through")
            ),
        );
    } else if k == "streak" || k == "stats" || k == "trophies" {
        let metrics = match k {
            "streak" => vec![
                ("current", "Current streak"),
                ("longest", "Longest streak"),
                ("total", "Contributions"),
            ],
            "stats" => vec![
                ("publicRepos", "Repos"),
                ("stars", "Stars"),
                ("forks", "Forks"),
                ("followers", "Followers"),
                ("following", "Following"),
                ("commits", "Indexed commits"),
                ("prs", "Pull requests"),
                ("issues", "Issues"),
                ("reviews", "PRs reviewed"),
                ("gists", "Public gists"),
                ("originals", "Originals"),
            ],
            _ => vec![
                ("originals", "Builder"),
                ("stars", "Stargazer"),
                ("forks", "Forks"),
                ("followers", "Audience"),
            ],
        };
        let cols = if k == "trophies" {
            num(q, "columns", 4, 2, 4)
        } else {
            3
        };
        let cw = 712 / cols;
        let step = if param(q, "compact", "false") == "true" {
            87
        } else {
            109
        };
        let mut count: usize = 0;
        for (key, n) in metrics {
            if v[key].is_null() || hidden(key) || key == "publicRepos" && hidden("repos") {
                continue;
            }
            let x = 24 + count % cols * cw;
            let y = top + count / cols * step;
            art += &rect(x, y, cw - 10, step - 10, 14, a, 0.09);
            let val = v[key].as_u64().unwrap_or(0);
            art += &label(x + 16, y + 27, 15, muted, n);
            art += &label(x + 16, y + 65, 29, a, &val.to_string());
            if k == "trophies" && step > 90 {
                let tier = [1, 5, 10, 25, 50, 100, 250, 500, 1000]
                    .iter()
                    .filter(|&&t| t <= val)
                    .count();
                art += &label(x + 16, y + 87, 12, b, &format!("◆  TIER {tier}"))
            }
            count += 1;
        }
        h = top + count.div_ceil(cols) * step + 16;
        if k == "streak" {
            art += &label(
                28,
                h,
                14,
                muted,
                &format!(
                    "Through {}   ·   {} active days in this calendar",
                    txt("through"),
                    v["active"]
                ),
            );
            h += 22
        }
    } else if k == "repo" {
        let r = &v["project"];
        let repo = r["name"].as_str().unwrap_or("");
        title = short(param(q, "title", repo), 30);
        h = top + 142;
        if !hidden("description") {
            art += &label(
                28,
                top + 12,
                16,
                fg,
                &short(
                    param(q, "description", r["description"].as_str().unwrap_or("")),
                    72,
                ),
            );
        }
        let columns = num(q, "columns", 5, 2, 5);
        let mut idx = 0;
        for (key, n) in [
            ("stars", "Stars"),
            ("forks", "Forks"),
            ("issues", "Issues"),
            ("language", "Language"),
            ("branch", "Branch"),
            ("watchers", "Watchers"),
            ("license", "License"),
            ("size", "Size (KiB)"),
            ("created", "Created"),
            ("updated", "Updated"),
        ] {
            if hidden(key) || hidden("stats") {
                continue;
            }
            if r[key].is_null() {
                continue;
            }
            let x = 28 + (idx % columns) * (710 / columns);
            let y = top + (idx / columns) * 72;
            art += &label(x, y + 62, 14, muted, n);
            art += &label(
                x,
                y + 90,
                17,
                a,
                &short(
                    r[key]
                        .as_str()
                        .map(String::from)
                        .unwrap_or_else(|| r[key].to_string())
                        .as_str(),
                    11,
                ),
            );
            idx += 1;
            h = y + 122;
        }
    } else {
        let lang = k == "langstack";
        let data = match k {
            "langstack" => "languages",
            "pinned" => "pinned",
            "activity" => "recent",
            _ => "top",
        };
        let rows = v[data].as_array().unwrap();
        let cap = num(
            q,
            "limit",
            if lang {
                10
            } else if k == "pinned" {
                6
            } else if studio {
                4
            } else {
                5
            },
            1,
            15,
        );
        let total = rows
            .iter()
            .filter(|r| !hidden(r[0].as_str().unwrap_or("")))
            .filter_map(|r| r[1].as_u64())
            .sum::<u64>()
            .max(1);
        if lang {
            title = if v["bytes"] == true {
                "Most used languages · bytes"
            } else {
                "Languages · repositories"
            }
            .into()
        }
        let mut used = 0;
        for row in rows {
            let key = if lang {
                row[0].as_str()
            } else if k == "pinned" {
                row["fullName"].as_str()
            } else {
                row["name"].as_str()
            }
            .unwrap_or("");
            if hidden(key) {
                continue;
            }
            art += &label(
                26,
                top + 23,
                16,
                fg,
                &short(key, if k == "pinned" { 62 } else { 28 }),
            );
            if lang {
                let pct = row[1].as_u64().unwrap_or(0) as f64 / total as f64;
                art += &rect(310, top + 11, 300, 10, 5, a, 0.12);
                art += &rect(310, top + 11, (300. * pct) as usize, 10, 5, a, 0.9);
                art += &label(630, top + 23, 15, b, &format!("{:.1}%", 100. * pct))
            } else if k != "pinned" {
                art += &label(
                    384,
                    top + 23,
                    15,
                    muted,
                    &short(row["language"].as_str().unwrap_or("—"), 14),
                );
                let info = if k == "activity" {
                    row["pushed"].as_str().unwrap_or("").into()
                } else {
                    format!("★ {}   ·   {} forks", row["stars"], row["forks"])
                };
                art += &label(548, top + 23, 15, a, &info)
            }
            top += 42;
            used += 1;
            if used >= cap {
                break;
            }
        }
        if used == 0 {
            art += &label(28, top + 24, 16, muted, "No matching public entries");
            top += 40
        }
        if v["partial"] == true {
            art += &label(
                28,
                top + 15,
                13,
                muted,
                "Sample of up to 500 public repositories",
            );
            top += 28
        }
        h = top + 18;
    }
    if !hide_title && !title.is_empty() {
        art += &label(26, 44, 23, fg, &title);
        art += &label(510, 43, 15, b, &short(&format!("@{user}"), 21));
    }
    let motion = if param(q, "animate", "true") != "false" && w > 300 {
        "<style>@media(prefers-reduced-motion:no-preference){.art{animation:up .55s ease-out both}@keyframes up{from{opacity:0;transform:translateY(5px)}to{opacity:1;transform:translateY(0)}}}</style>"
    } else {
        ""
    };
    svg(
        w,
        h,
        name,
        &format!(
            r#"{motion}<defs><linearGradient id="line"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient><radialGradient id="halo"><stop stop-color="{b}" stop-opacity=".23"/><stop offset="1" stop-color="{b}" stop-opacity="0"/></radialGradient><clipPath id="frame"><rect width="{w}" height="{h}" rx="{radius}"/></clipPath></defs><g clip-path="url(#frame)"><rect width="{w}" height="{h}" fill="{bg}"/><ellipse cx="{w}" cy="0" rx="490" ry="330" fill="url(#halo)"/><g class="art">{art}</g></g><rect x="1" y="1" width="{}" height="{}" rx="{radius}" stroke="url(#line)" stroke-opacity=".6" fill="none"/>"#,
            w - 2,
            h - 2
        ),
    )
}
