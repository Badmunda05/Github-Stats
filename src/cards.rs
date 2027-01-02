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
pub(crate) fn label(x: usize, y: usize, size: usize, color: &str, value: &str) -> String {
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
    let colors: Vec<_> = param(q, "color", &p.a).split(',').collect();
    let a = hex(colors[0], &p.a);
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
    if k == "contributors" {
        return contributors(v,q,p);
    }
    if k == "showcase" {
        return showcase(v, q, p);
    }
    if k == "grade" {
        return grade_card(v, q, p);
    }
    if k == "vs" {
        return vs_card(v, q, p);
    }
    if k == "typing" {
        return typing(v, q, p);
    }
    let Palette {
        fg,
        muted,
        a,
        b,
        ..
    } = p;
    let user = v["login"].as_str().unwrap_or("");
    let name = CARDS.iter().find(|t| t.0 == k).unwrap().1;
    let hidden = |key: &str| {
        param(q, "hide", "")
            .split(',')
            .any(|s| s.trim().eq_ignore_ascii_case(key))
    };
    let hide_title = param(q, "hide_title", "false") == "true";
    let radius = num(q, "border_radius", p.radius, 0, 32);
    let mut w = 760;
    let mut h;
    let mut art = String::new();
    let txt = |key: &str| v[key].as_str().unwrap_or("");
    let mut top = if hide_title { 16 } else { 74 };
    let mut title = name.to_string();
    if matches!(k, "views" | "stars" | "forks" | "followers") {
        title.clear();
        if param(q,"style","")=="compact" || param(q,"compact","false")=="true" {
            w=288;
            h=48;
            art+=&label(16,30,15,fg,name);
            art+=&label(154,31,17,a,&v[k].to_string());
        } else {
            w=520;
            h=152;
            art+=&glass(16,16,488,120);
            art+=&label(35,49,17,muted,name);
            art+=&format!("<g class=\"metric\">{}</g>",label(35,99,40,a,&v[k].as_u64().map(|n|n.to_string()).unwrap_or_else(||"—".into())));
            art+=&label(35,121,13,fg,&short(&format!("@{user}"),32));
            art+=&format!(r#"<circle class="orbit" cx="442" cy="76" r="35" fill="none" stroke="url(#line)" stroke-width="2" stroke-dasharray="32 8 4 8"/><circle cx="442" cy="76" r="26" fill="{a}" opacity=".13"/>"#);
            let mark=match k {"views"=>"◉","stars"=>"★","forks"=>"⑂",_=>"◎"};
            art+=&text_at(442,85,26,b,"middle",mark);
        }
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
                r#"<clipPath id="round"><circle cx="87" cy="87" r="52"/></clipPath><circle class="orbit" cx="87" cy="87" r="57" fill="none" stroke="url(#line)" stroke-width="3" stroke-dasharray="310 48"/><image x="35" y="35" width="104" height="104" clip-path="url(#round)" href="{photo}"/>"#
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
                    art += &glass(left, 162, 167, 64);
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
            art += &glass(x, y, cw - 10, step - 10);
            let val = v[key].as_u64().unwrap_or(0);
            art += &label(x + 16, y + 27, 15, muted, n);
            art += &format!("<g class=\"metric\">{}</g>", label(x + 16, y + 65, 29, a, &val.to_string()));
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
            art += &glass(x - 4, y + 43, 710 / columns - 12, 66);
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
            art += &glass(17,top-3,726,38);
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
                art += &bar(310, top + 11, (300. * pct) as usize);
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
    animated_frame(w, h, p, q, radius, name, &art)
}

fn text_at(x: usize, y: usize, size: usize, color: &str, anchor: &str, value: &str) -> String {
    format!(
        r#"<text x="{x}" y="{y}" font-size="{size}" font-weight="600" fill="{color}" text-anchor="{anchor}">{}</text>"#,
        esc(value)
    )
}
fn frame(w: usize, h: usize, p: &Palette, q: &Q, title: &str, art: &str) -> String {
    animated_frame(w, h, p, q, num(q, "border_radius", p.radius, 0, 32), title, art)
}
fn grade_card(v: &V, q: &Q, p: &Palette) -> String {
    let Palette { fg, muted, a, .. } = p;
    let user = v["login"].as_str().unwrap_or("");
    let metrics = v["metrics"].as_array().cloned().unwrap_or_default();
    let score = v["score"].as_f64().unwrap_or(0.0);
    let letter = v["grade"].as_str().unwrap_or("D");
    let w = 560usize;
    let h = (140 + metrics.len() * 34).max(280);
    let circumference = 2.0 * std::f64::consts::PI * 58.0;
    let (cx, cy) = (104usize, 156usize);
    let mut art = label(28, 44, 22, fg, param(q, "title", "Grade"));
    art += &text_at(w - 28, 44, 15, a, "end", &format!("@{user}"));
    art += &format!(
        r#"<circle cx="{cx}" cy="{cy}" r="58" fill="none" stroke="{a}" stroke-opacity=".15" stroke-width="12"/>"#
    );
    art += &format!(
        r#"<circle cx="{cx}" cy="{cy}" r="58" fill="none" stroke="url(#line)" stroke-width="12" stroke-linecap="round" stroke-dasharray="{:.2} {:.2}" transform="rotate(-90 {cx} {cy})"/>"#,
        circumference * score.clamp(0.0, 100.0) / 100.0,
        circumference
    );
    art += &text_at(cx, cy + 16, 46, fg, "middle", letter);
    art += &text_at(
        cx,
        cy + 86,
        14,
        muted,
        "middle",
        &format!("score {score:.1}"),
    );
    for (i, m) in metrics.iter().enumerate() {
        let y = 92 + i * 34;
        let share = m["share"].as_f64().unwrap_or(0.0).clamp(0.0, 100.0);
        art += &label(220, y, 14, muted, m["label"].as_str().unwrap_or(""));
        art += &format!(
            r#"<rect x="340" y="{}" width="120" height="8" rx="4" fill="{a}" opacity=".14"/>"#,
            y - 9
        );
        art += &format!(
            r#"<rect x="340" y="{}" width="{:.1}" height="8" rx="4" fill="url(#line)"/>"#,
            y - 9,
            120.0 * share / 100.0
        );
        art += &text_at(w - 28, y, 14, a, "end", &m["value"].to_string());
    }
    frame(w, h, p, q, "Grade", &art)
}
fn vs_card(v: &V, q: &Q, p: &Palette) -> String {
    let Palette {
        fg, muted, a, b, ..
    } = p;
    let w = 720usize;
    let rows = v["rows"].as_array().cloned().unwrap_or_default();
    let h = 206 + rows.len() * 44 + 20;
    let (ga, gb) = (&v["a"], &v["b"]);
    let name_a = ga["login"].as_str().unwrap_or("");
    let name_b = gb["login"].as_str().unwrap_or("");
    let wins = |k: &str| v["wins"][k].as_u64().unwrap_or(0);
    let headline = match v["winner"].as_str().unwrap_or("tie") {
        "a" => format!("@{name_a} leads {}–{}", wins("a"), wins("b")),
        "b" => format!("@{name_b} leads {}–{}", wins("b"), wins("a")),
        _ => format!("Even at {}–{}", wins("a"), wins("b")),
    };
    let mut art = label(28, 44, 22, fg, param(q, "title", "Versus"));
    art += &text_at(28, 92, 20, a, "start", &format!("@{name_a}"));
    art += &text_at(w - 28, 92, 20, b, "end", &format!("@{name_b}"));
    art += &text_at(w / 2, 92, 14, muted, "middle", "VS");
    art += &text_at(28, 140, 40, a, "start", ga["grade"].as_str().unwrap_or("D"));
    art += &text_at(
        w - 28,
        140,
        40,
        b,
        "end",
        gb["grade"].as_str().unwrap_or("D"),
    );
    art += &text_at(
        28,
        166,
        13,
        muted,
        "start",
        &format!("score {:.1}", ga["score"].as_f64().unwrap_or(0.0)),
    );
    art += &text_at(
        w - 28,
        166,
        13,
        muted,
        "end",
        &format!("score {:.1}", gb["score"].as_f64().unwrap_or(0.0)),
    );
    art += &text_at(w / 2, 140, 16, fg, "middle", &headline);
    for (i, r) in rows.iter().enumerate() {
        let y = 206 + i * 44;
        let (x, z) = (r["a"].as_u64().unwrap_or(0), r["b"].as_u64().unwrap_or(0));
        let max = x.max(z).max(1) as f64;
        let (wa, wb) = (200.0 * x as f64 / max, 200.0 * z as f64 / max);
        let winner = r["winner"].as_str().unwrap_or("tie");
        let (left, right) = (
            if winner == "a" {
                a.as_str()
            } else {
                muted.as_str()
            },
            if winner == "b" {
                b.as_str()
            } else {
                muted.as_str()
            },
        );
        let (lo, ro) = match winner {
            "a" => (1.0, 0.35),
            "b" => (0.35, 1.0),
            _ => (0.6, 0.6),
        };
        let mid = w / 2;
        art += &text_at(
            mid,
            y,
            13,
            muted,
            "middle",
            r["label"].as_str().unwrap_or(""),
        );
        art += &format!(
            r#"<rect x="{:.1}" y="{}" width="{wa:.1}" height="8" rx="4" fill="{left}" opacity="{lo}"/>"#,
            mid as f64 - 12.0 - wa,
            y + 8
        );
        art += &format!(
            r#"<rect x="{}" y="{}" width="{wb:.1}" height="8" rx="4" fill="{right}" opacity="{ro}"/>"#,
            mid + 12,
            y + 8
        );
        art += &text_at(mid - 222, y + 16, 14, left, "end", &x.to_string());
        art += &text_at(mid + 222, y + 16, 14, right, "start", &z.to_string());
    }
    frame(w, h, p, q, "Versus", &art)
}


pub(crate) fn glass(x: usize, y: usize, w: usize, h: usize) -> String {
    format!(r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="15" fill="url(#glass)" stroke="url(#line)" stroke-opacity=".28"/>"##)
}
fn bar(x: usize, y: usize, width: usize) -> String {
    format!(r##"<rect class="language-bar" x="{x}" y="{y}" width="{width}" height="10" rx="5" fill="url(#line)"/>"##)
}

pub(crate) fn animated_frame(w: usize, h: usize, p: &Palette, q: &Q, radius: usize, title: &str, art: &str) -> String {
    let Palette { bg, bg2, a, b, border, .. } = p;
    let theme = param(q, "theme", "jamun");
    let family = if theme.starts_with("hacker_") {
        if theme.contains("matrix") {"matrix"} else if theme.contains("glitch") || theme.contains("crimson") {"glitch"} else if theme.contains("packet") || theme.contains("ice") {"circuit"} else {"terminal"}
    } else if theme.starts_with("glass_") { "prism" }
    else if theme.contains("sakura") { "sakura" }
        else if theme.contains("galaxy") { "galaxy" }
        else if theme.contains("aurora") { "aurora" }
        else if theme.contains("neon") { "neon" }
        else { "glass" };
    let motion = if param(q, "animate", "true") != "false" && w > 300 {
        r#"<style>@media(prefers-reduced-motion:no-preference){
        .orbit{transform-origin:center;transform-box:fill-box;animation:orbit 12s linear infinite}
        .metric{animation:glow 3.8s ease-in-out infinite}
        .language-bar{transform-origin:left center;transform-box:fill-box;animation:grow 1.1s cubic-bezier(.2,.8,.2,1) both,glow 4s 1s ease-in-out infinite}
        .spark{animation:twinkle 4s ease-in-out infinite;transform-box:fill-box;transform-origin:center}
        .petal{animation:drift 11s ease-in-out infinite;transform-box:fill-box;transform-origin:center}
        .veil{animation:veil 8s ease-in-out infinite}
        .trace{animation:trace 10s linear infinite}
        .codefall{animation:codefall 9s linear infinite}
        .codefall:nth-child(2n){animation-delay:-4s}
        .scan{animation:scan 7s ease-in-out infinite}
        .glitchbit{animation:glitchbit 3s steps(2,end) infinite}
        .glitchbit:nth-child(2n){animation-delay:-1s}
        .prism{animation:veil 9s ease-in-out infinite}
        @keyframes codefall{0%{opacity:.08;transform:translateY(-20px)}55%{opacity:.28}100%{opacity:.08;transform:translateY(55px)}}
        @keyframes scan{50%{transform:translateY(65px);opacity:.08}}
        @keyframes glitchbit{35%{transform:translateX(6px);opacity:.05}70%{transform:translateX(-4px)}}
        .spark:nth-child(3n),.petal:nth-child(3n){animation-delay:-3s}
        .spark:nth-child(2n),.petal:nth-child(2n){animation-delay:-6s}
        @keyframes orbit{to{transform:rotate(360deg)}}
        @keyframes glow{50%{opacity:.76;filter:drop-shadow(0 0 3px currentColor)}}
        @keyframes grow{from{transform:scaleX(0)}to{transform:scaleX(1)}}
        @keyframes twinkle{50%{opacity:.12;transform:scale(.65)}}
        @keyframes drift{50%{transform:translate(18px,32px) rotate(65deg);opacity:.16}}
        @keyframes veil{50%{opacity:.36;transform:translateX(-24px)}}
        @keyframes trace{to{stroke-dashoffset:-160}}
        }</style>"#
    } else { "" };
    let mut decor = String::new();
    if w > 300 {
        match family {
            "matrix" => {
                for i in 0..12 {
                    let x=8+i*(w-16)/12;
                    let y=18+(i*37)%(h-24);
                    decor+=&format!(r#"<g class="codefall" opacity=".16" fill="{a}" font-family="monospace" font-size="10"><text x="{x}" y="{y}">01</text><text x="{x}" y="{}">10</text><text x="{x}" y="{}">01</text></g>"#,y+14,y+28);
                }
            }
            "glitch" => {
                for i in 0..9 {
                    let y=10+i*(h-20)/9;
                    let x=if i%2==0 {0} else {w-82};
                    decor+=&format!(r#"<rect class="glitchbit" x="{x}" y="{y}" width="82" height="3" fill="{a}" opacity=".25"/><rect class="glitchbit" x="{x}" y="{}" width="45" height="2" fill="{b}" opacity=".3"/>"#,y+5);
                }
            }
            "circuit" => {
                for i in 0..5 {
                    let y=12+i*(h-24)/5;
                    decor+=&format!(r#"<path class="trace" d="M0 {y} H25 l12 12 h60 M{w} {y} h-25 l-12 -12 h-60" fill="none" stroke="url(#line)" stroke-dasharray="18 6" opacity=".25"/>"#);
                }
            }
            "terminal" => {
                for i in 0..8 {
                    let y=8+i*(h-16)/8;
                    decor+=&format!(r#"<path d="M0 {y} H{w}" stroke="{a}" stroke-opacity=".07"/>"#);
                }
                decor+=&format!(r#"<rect class="scan" x="0" y="0" width="{w}" height="2" fill="{a}" opacity=".28"/><path d="M12 22 V12 H42 M{} 12 H{} V22" stroke="{a}" stroke-opacity=".55" fill="none"/>"#,w-42,w-12);
            }
            "prism" => {
                decor+=&format!(r#"<path class="prism" d="M0 0 L{} 0 L0 {}Z M{w} {h} H{} L{w} {}Z" fill="url(#line)" opacity=".13"/>"#,w/2,h/2,w/2,h/2);
            }
            "sakura" => {
                for i in 0..14 {
                    let x = 12 + (i * 113 + 23) % (w - 24);
                    let y = 12 + (i * 67 + 10) % (h - 24);
                    decor += &format!(r#"<path class="petal" d="M{x} {y} q-12 -13 3 -17 q9 5 -3 17Z" fill="{a}" opacity=".28"/>"#);
                }
            }
            "galaxy" => {
                for i in 0..42 {
                    let x = 10 + (i * 127 + 17) % (w - 20);
                    let y = 10 + (i * 59 + 7) % (h - 20);
                    let r = 1 + i % 2;
                    decor += &format!(r#"<circle class="spark" cx="{x}" cy="{y}" r="{r}" fill="{b}" opacity=".48"/>"#);
                }
            }
            "aurora" => {
                decor += &format!(r#"<path class="veil" d="M-45 0 Q{} {} {} 0 T{} 0 L{w} 0Z" fill="url(#line)" opacity=".19"/>"#, w/4, h/2, w/2, w+40);
                decor += &format!(r#"<ellipse class="veil" cx="{}" cy="{h}" rx="{}" ry="{}" fill="url(#halo)" opacity=".7"/>"#, w/4, w/2, h/2);
            }
            "neon" => {
                decor += &format!(r#"<path class="trace" d="M0 32 H120 L152 0 M{w} {} H{} l-32 32" fill="none" stroke="url(#line)" stroke-width="2" stroke-dasharray="24 12" opacity=".45"/>"#, h-32, w-120);
            }
            _ => {}
        }
    }
    svg(w, h, title, &format!(
        r##"{motion}<defs><linearGradient id="bgg" x2="1" y2="1"><stop stop-color="{bg}"/><stop offset="1" stop-color="{bg2}"/></linearGradient><linearGradient id="line"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient><linearGradient id="glass" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{a}" stop-opacity=".17"/><stop offset="1" stop-color="{b}" stop-opacity=".035"/></linearGradient><radialGradient id="halo"><stop stop-color="{b}" stop-opacity=".27"/><stop offset="1" stop-color="{b}" stop-opacity="0"/></radialGradient><clipPath id="frame"><rect width="{w}" height="{h}" rx="{radius}"/></clipPath></defs><g clip-path="url(#frame)"><rect width="{w}" height="{h}" fill="url(#bgg)"/><ellipse class="veil" cx="{w}" cy="0" rx="490" ry="330" fill="url(#halo)"/>{decor}<g>{art}</g></g><rect x="1" y="1" width="{}" height="{}" rx="{radius}" fill="none" stroke="{border}" stroke-opacity=".5"/><rect x="1" y="1" width="{}" height="{}" rx="{radius}" fill="none" stroke="url(#line)" stroke-opacity=".75"/>"##,
        w-2,h-2,w-2,h-2))
}

fn showcase(v: &V, q: &Q, p: &Palette) -> String {
    let (fg, muted, a, b) = (&p.fg, &p.muted, &p.a, &p.b);
    let w = 760;
    let mut art = glass(22, 22, 716, 152);
    let login = v["login"].as_str().unwrap_or("");
    let display = v["name"].as_str().filter(|s| !s.is_empty()).unwrap_or(login);
    let photo = v["photo"].as_str().unwrap_or("");
    let x = if photo.is_empty() || param(q,"avatar","true") == "false" { 44 } else { 179 };
    if x != 44 {
        art += &format!(r##"<clipPath id="portrait"><circle cx="97" cy="98" r="52"/></clipPath><circle class="orbit" cx="97" cy="98" r="62" stroke="url(#line)" stroke-width="2.5" stroke-dasharray="32 8 6 8" fill="none"/><circle cx="97" cy="98" r="56" stroke="{b}" stroke-opacity=".65" fill="none"/><image x="45" y="46" width="104" height="104" clip-path="url(#portrait)" href="{}"/>"##, esc(photo));
    }
    art += &label(x,71,30,fg,&short(display,28));
    art += &label(x,104,17,a,&format!("@{login}"));
    art += &label(x,138,15,muted,&short(v["bio"].as_str().unwrap_or(""), if x == 44 {70} else {53}));
    art += &label(28,208,17,fg,"Public GitHub activity");
    for (i,(key,name)) in [("publicRepos","Repositories"),("stars","Stars"),("forks","Forks"),("followers","Followers"),("commits","Indexed commits"),("prs","Pull requests"),("issues","Issues"),("reviews","PRs reviewed"),("following","Following")].iter().enumerate() {
        let x = 22 + (i%3)*242;
        let y = 225 + (i/3)*86;
        art += &glass(x,y,232,76);
        let value = v[*key].as_u64().map(|n| n.to_string()).unwrap_or_else(|| "—".into());
        art += &label(x+14,y+24,13,muted,name);
        art += &format!("<g class=\"metric\">{}</g>",label(x+14,y+57,27,a,&value));
    }
    let mut y = 502;
    art += &label(28,y,17,fg,"Languages · original repos");
    y += 18;
    let rows = v["languages"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let total = rows.iter().filter_map(|r| r[1].as_u64()).sum::<u64>().max(1);
    if rows.is_empty() {
        art += &label(28,y+22,15,muted,"No public languages");
        y+=38;
    }
    for row in rows.iter().take(5) {
        let share = row[1].as_u64().unwrap_or(0) as f64 / total as f64;
        art += &label(28,y+22,15,fg,&short(row[0].as_str().unwrap_or(""),22));
        art += &rect(275,y+12,360,10,5,a,0.15);
        art += &bar(275,y+12,(360.0*share) as usize);
        art += &text_at(730,y+22,14,b,"end",&format!("{:.1}%",share*100.0));
        y+=38;
    }
    y+=28;
    art += &label(28,y,17,fg,"Streak & contributions");
    y+=17;
    for (i,(key,name)) in [("current","Current streak"),("longest","Longest streak"),("total","Contributions")].iter().enumerate() {
        let x=22+i*242;
        art += &glass(x,y,232,76);
        let value=v["streak"][*key].as_u64().map(|n| if *key=="total" {n.to_string()} else {format!("{n} days")}).unwrap_or_else(|| "Unavailable".into());
        art += &label(x+14,y+24,13,muted,name);
        art += &label(x+14,y+56,23,a,&value);
    }
    y+=99;
    if let Some(through)=v["streak"]["through"].as_str() {
        art += &label(28,y,12,muted,&format!("Public calendar through {through}"));
        y+=28;
    }
    art += &label(28,y,17,fg,"Pinned repositories");
    y+=15;
    if let Some(pins)=v["pinned"].as_array() {
        if pins.is_empty() {
            art += &label(28,y+24,15,muted,"No public pins found");
            y+=45;
        }
        for (i,pin) in pins.iter().take(6).enumerate() {
            let x=22+(i%2)*363;
            let top=y+(i/2)*62;
            art += &glass(x,top,353,52);
            art += &label(x+14,top+31,15,fg,&short(pin["fullName"].as_str().unwrap_or(""),34));
        }
        y+=pins.len().min(6).div_ceil(2)*62;
    } else {
        art += &label(28,y+24,15,muted,"Pinned repositories unavailable");
        y+=45;
    }
    if v["partial"]==true {
        art += &label(28,y+20,13,muted,"Public repo scan is partial (up to 500 repositories).");
        y+=30;
    }
    animated_frame(w,y+24,p,q,num(q,"border_radius",p.radius,0,32),"Complete Profile",&art)
}

fn contributors(v:&V,q:&Q,p:&Palette)->String {
    let rows=v["contributors"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let mut art=label(24,40,23,&p.fg,"Public contributors");
    art+=&label(24,65,15,&p.muted,&short(v["repository"].as_str().unwrap_or(""),65));
    let mut y=84;
    for (i,row) in rows.iter().take(24).enumerate() {
        let x=22+(i%2)*362;
        let top=y+(i/2)*84;
        let cx=x+37;let cy=top+36;
        let user=row["login"].as_str().unwrap_or("");
        let photo=row["photo"].as_str().unwrap_or("");
        art+=&glass(x,top,352,74);
        art+=&format!(r#"<circle class="orbit" cx="{cx}" cy="{cy}" r="26" fill="none" stroke="url(#line)" stroke-width="2" stroke-dasharray="34 7"/>"#);
        if photo.starts_with("data:image/") {
            art+=&format!(r#"<clipPath id="contrib{i}"><circle cx="{cx}" cy="{cy}" r="22"/></clipPath><image x="{}" y="{}" width="44" height="44" href="{}" clip-path="url(#contrib{i})"/>"#,cx-22,cy-22,esc(photo));
        } else {
            art+=&format!(r#"<circle cx="{cx}" cy="{cy}" r="22" fill="{}" opacity=".22"/>"#,p.a);
            art+=&text_at(cx,cy+6,17,&p.fg,"middle",&user.chars().take(1).collect::<String>());
        }
        art+=&label(x+76,top+30,16,&p.fg,&short(user,25));
        let count=row["contributions"].as_u64().map(|n|format!("{n} contributions")).unwrap_or_else(||"Count unavailable".into());
        art+=&label(x+76,top+53,13,&p.muted,&count);
    }
    if rows.is_empty() {
        art+=&label(24,y+24,16,&p.muted,"No public contributors found");
        y+=45;
    } else {y+=rows.len().min(24).div_ceil(2)*84;}
    art+=&label(24,y+18,12,&p.muted,"Public contribution history · not repository access permissions");
    animated_frame(760,y+38,p,q,num(q,"border_radius",p.radius,0,32),"Contributors",&art)
}
