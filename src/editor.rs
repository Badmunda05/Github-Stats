use super::*;
fn enc(q: &Q) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(q)
        .finish()
}
fn origin(h: &HeaderMap) -> String {
    if let Ok(s) = env::var("PUBLIC_BASE_URL").or_else(|_| env::var("RENDER_EXTERNAL_URL")) {
        if let Ok(url) = url::Url::parse(&s) {
            if matches!(url.scheme(), "http" | "https") && url.host().is_some() {
                return url.origin().ascii_serialization();
            }
        }
    }
    let host = h
        .get("host")
        .and_then(|v| v.to_str().ok())
        .filter(|s| {
            s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".:-[]".contains(&b))
        })
        .unwrap_or("localhost:3000");
    let proto =
        if host.starts_with("localhost") || host.starts_with("127.") || host.starts_with("[::1]") {
            "http"
        } else {
            "https"
        };
    format!("{proto}://{host}")
}
fn field(q: &Q, key: &str, name: &str, default: &str) -> String {
    format!(
        r#"<label>{name}<input name="{key}" value="{}" maxlength="500" autocomplete="off"></label>"#,
        esc(param(q, key, default))
    )
}
fn choices(key: &str, name: &str, list: &[&str], value: &str) -> String {
    let mut html = format!(r#"<label>{name}<select name="{key}">"#);
    for item in list {
        html += &format!(
            "<option {}>{}</option>",
            if *item == value { "selected" } else { "" },
            esc(item)
        )
    }
    html + "</select></label>"
}
fn embed(base: &str, path: &str, alt: &str, link: &str) -> [String; 3] {
    let url = format!("{base}{path}");
    [
        format!("[![{alt}]({url})]({link})"),
        format!(
            r#"<a href="{link}"><img src="{}" alt="{alt}"></a>"#,
            esc(&url)
        ),
        url,
    ]
}
fn card_path(k: &str, q: &Q, studio: bool) -> String {
    let mut opts = q.clone();
    if studio {
        opts.insert("type".into(), k.into());
    }
    format!("/api/{}?{}", if studio { "card" } else { k }, enc(&opts))
}
pub fn html(h: &HeaderMap, q: &Q, studio: bool) -> String {
    let base = origin(h);
    let route = if studio { "/studio.html" } else { "/" };
    let other = if studio { "/" } else { "/studio.html" };
    let switch = if studio { "Advanced" } else { "Studio" };
    let requested = param(q, "u", param(q, "username", "Badmunda05")).trim_start_matches('@');
    let user = if valid(requested) {
        requested
    } else {
        "Badmunda05"
    };
    let key = param(q, "card", "profile");
    let list: Vec<_> = CARDS
        .iter()
        .filter_map(|&(k, l, e)| {
            if studio {
                STUDIO
                    .iter()
                    .find(|&&s| canonical(s) == k)
                    .map(|&s| (s, if s == "languages" { "Languages" } else { l }, e))
            } else {
                Some((k, l, e))
            }
        })
        .collect();
    let &(kind, label, _) = list
        .iter()
        .find(|&&(k, _, _)| canonical(key) == k || key == k)
        .unwrap_or(&list[1]);
    let k = canonical(kind);
    let themes = &THEMES[studio as usize];
    let theme = param(q, "theme", "jamun");
    let theme = if themes.contains_key(theme) || theme == "random" {
        theme
    } else {
        "jamun"
    };
    let mut tiles = String::new();
    let mut palette = String::new();
    // Only carry public card settings into theme links, never contact form data.
    let mut selection = if matches!(k, "contact" | "contributors") {
        Q::from([("card".into(), "profile".into())])
    } else {
        q.iter()
            .filter(|(key, value)| key.len() <= 32 && value.len() <= 512)
            .take(32)
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<Q>()
    };
    selection.insert("u".into(), user.into());
    for (name, p) in themes {
        selection.insert("theme".into(), name.clone());
        palette += &format!(
            r#"<a href="{route}?{}#editor" aria-current="{}"><i style="background:linear-gradient(115deg,{} 45%,{} 45% 72%,{} 72%)"></i>{}</a>"#,
            esc(&enc(&selection)),
            name == theme,
            p.bg,
            p.a,
            p.b,
            esc(&name.replace(['_', '-'], " "))
        );
    }
    for (path, title, _) in &list {
        let endpoint = if studio {
            format!("type={path}")
        } else {
            format!("/api/{path}")
        };
        tiles += &format!(
            r#"<a class="ep" href="{route}?u={user}&amp;card={path}&amp;theme={theme}#editor"><b>{title}</b><code>{endpoint}</code></a>"#
        );
    }
    let mut fields = String::new();
    let mut opts = Q::from([
        ("username".into(), user.to_string()),
        ("theme".into(), theme.into()),
    ]);
    let mut info = if user != requested {
        "Invalid username. Showing the sample account.".to_owned()
    } else {
        String::new()
    };
    let mut link = format!("https://github.com/{user}");
    let mut contact = vec![];
    if k == "contact" {
        opts.clear();
        info =
            "Enter public handles or URLs. Empty fields are skipped. The full preview is a sample."
                .into();
        for [n, _, _] in social::BADGES.iter() {
            fields += &field(q, n, n, "")
        }
        match social::links(q) {
            Ok(v) if !v.is_empty() => {
                opts.insert(
                    "platform".into(),
                    v.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join(","),
                );
                contact = v
            }
            Err(msg) => info = msg.into(),
            _ => {}
        }
    } else {
        if k == "views" {
            info = "Counts badge requests, not unique visitors. This preview is excluded.".into();
        }
        if matches!(k, "contributors" | "repo") {
            let repo = param(q, "repo", "Badmunda05/Github-Stats");
            fields += &field(q, "repo", "Public repository · owner/name", repo);
            if let Ok((a, b)) = slug(user, repo) {
                link = format!("https://github.com/{a}/{b}");
                if k == "contributors" {
                    link += "/graphs/contributors"
                }
            }
            opts.insert("repo".into(), repo.into());
        }
        let mut inputs = vec![];
        match k {
            "langstack" => {
                inputs.push(("limit", "Rows", "10"));
                inputs.push(("hide", "Hide languages · comma separated", ""));
                info = if studio {
                    "By primary repository language."
                } else {
                    "By language bytes. Falls back to repository counts when limited."
                }
                .into()
            }
            "contributors" => inputs.push(("limit", "Avatars · 1 to 24", "12")),
            "vs" => inputs.push(("vs", "Compare with (GitHub username)", "cntox")),
            "top-repos" | "activity" => inputs.push(("limit", "Rows · 1 to 10", "5")),
            "trophies" => inputs.push(("columns", "Columns · 2 to 4", "4")),
            "streak" | "contribution-act" => {
                inputs.push(("year", "Year · blank for rolling calendar", ""))
            }
            "repo" => inputs.extend([
                ("title", "Custom title", ""),
                ("columns", "Columns", "5"),
                ("description", "Description", ""),
                ("hide", "Hide fields · comma separated", ""),
            ]),
            "stats" => inputs.push(("hide", "Hide metrics · comma separated", "")),
            "about" => inputs.extend([("query", "About text", ""), ("size", "Text size", "17")]),
            "typing" => inputs.extend([
                ("text", "Text · separate phrases with ;", ""),
                ("font", "Font family", "monospace"),
                ("color", "Hex colors · comma separated", ""),
                ("bg", "Background hex", ""),
                ("size", "Font size", "28"),
                ("speed", "Milliseconds per character", "80"),
                ("pause", "Pause in ms", "1300"),
                ("width", "Width", "720"),
                ("height", "Height", "86"),
                ("weight", "Weight", "500"),
            ]),
            _ => {}
        }
        if k != "contributors" {
            let names = themes
                .keys()
                .map(String::as_str)
                .chain(["random"])
                .collect::<Vec<_>>();
            fields += r#"<button class="browse" type="button" popovertarget="themes">Browse themes</button>"#;
            fields += &choices("theme", "Theme", &names, theme);
            if k != "typing" {
                inputs.push(("border_radius", "Corner radius", "18"))
            }
            let pal = &themes[if theme == "random" { "jamun" } else { theme }];
            let (c, d) = (&pal.a, &pal.b);
            fields += &format!(
                r#"<div class="sample" style="background:linear-gradient(100deg,{c},{d})"></div>"#
            );
        }
        for (key, n, default) in inputs {
            fields += &field(q, key, n, default);
            let v = param(q, key, default);
            if !v.is_empty() {
                opts.insert(key.to_string(), v.into());
            }
        }
        for (key, n, default, show) in [
            ("animate", "Animation", "true", k != "contributors"),
            (
                "hide_title",
                "Hide title",
                "false",
                matches!(
                    k,
                    "streak"
                        | "pinned"
                        | "langstack"
                        | "top-repos"
                        | "stats"
                        | "trophies"
                        | "contribution-act"
                        | "activity"
                ),
            ),
            (
                "include_forks",
                "Include forks",
                "false",
                k == "langstack" && !studio,
            ),
            (
                "avatar",
                "Avatar",
                "true",
                matches!(k, "profile" | "about" | "banner" | "showcase"),
            ),
            ("compact", "Compact stats", "false", k == "stats"),
            ("hide_stats", "Hide stats", "false", k == "banner"),
            ("center", "Center", "false", k == "typing"),
            ("cursor", "Cursor", "true", k == "typing"),
            ("erase", "Erase", "true", k == "typing"),
        ] {
            if show {
                let v = param(q, key, default);
                fields += &choices(key, n, &["true", "false"], v);
                opts.insert(key.into(), v.into());
            }
        }
    }
    let path = card_path(kind, &opts, studio);
    let mut out = embed(&base, &path, label, &link);
    if k == "contact" {
        out = ["".into(), "".into(), "".into()];
        for (i, (n, target)) in contact.iter().enumerate() {
            let lines = embed(&base, &format!("/api/contact?platform={n}"), n, target);
            for (j, line) in lines.iter().enumerate() {
                if i > 0 {
                    out[j] += if j == 2 {
                        "\n"
                    } else if i % 3 != 0 {
                        " "
                    } else if j == 0 {
                        "  \n"
                    } else {
                        "<br>\n"
                    }
                }
                out[j] += line;
            }
        }
    }
    let preview = if k == "views" {
        format!("{path}&preview=1")
    } else {
        path.clone()
    };
    let mut code = String::new();
    for (n, s) in ["Markdown", "HTML", "Image URL"].iter().zip(out) {
        code += &format!(
            r#"<label>{n}<textarea rows="3" readonly spellcheck="false">{}</textarea></label>"#,
            esc(&s)
        )
    }
    let mut bundle = String::new();
    for &(part, name, _) in &list {
        if matches!(
            part,
            "contact" | "contributors" | "repo" | "about" | "typing" | "vs"
        ) {
            continue;
        }
        let mut p = Q::new();
        p.insert("username".into(), user.into());
        p.insert("theme".into(), theme.into());
        bundle += &embed(
            &base,
            &card_path(part, &p, studio),
            name,
            &format!("https://github.com/{user}"),
        )[0];
        bundle += "\n\n";
    }
    let dark = if param(q, "mode", "") == "dark" {
        "checked"
    } else {
        ""
    };
    let post = if k == "contact" { "post" } else { "get" };
    let json_link = if studio {
        format!(r#"<a href="{}&amp;format=json">JSON ↗</a>"#, esc(&path))
    } else {
        String::new()
    };
    let style = if studio { "Studio" } else { "Stats" };
    let n = list.len();
    let total = themes.len();
    format!(
        r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>GitHub Stats · {label}</title><link rel="icon" href="/s.png"><link rel="stylesheet" href="/style.css?v=3"><link rel="stylesheet" href="/ios.css?v=4"></head>
<body><main><header><a class="brand" href="/"><img src="/s.png" width="38" height="38" alt="">GitHub Stats</a><a href="/studio?u={user}">Live editor</a><a href="{other}?u={user}">{switch}</a><a href="https://github.com/Badmunda05/Github-Stats" aria-label="GitHub repository">★</a><label class="mode" title="Toggle appearance"><input form="settings" type="checkbox" name="mode" value="dark" {dark} aria-label="Dark mode">◐</label></header>
<section class="hero"><h1>GitHub <em>{style}</em></h1><p>Create animated cards for your profile README.</p>
<form class="user" action="{route}"><span>@</span><input name="u" aria-label="GitHub username" value="{user}" maxlength="39" required pattern="[a-zA-Z0-9\-]+"><input type="hidden" name="card" value="{kind}"><input type="hidden" name="theme" value="{theme}"><button>Generate →</button></form></section>
<section class="console"><div class="bar"><b>{n} cards</b><button popovertarget="themes">Themes <span>{total}</span></button></div><div id="themes" popover><div class="bar"><b>Choose a theme</b><button popovertarget="themes" popovertargetaction="hide" aria-label="Close themes">×</button></div><div class="palettes">{palette}</div></div><div class="eps">{tiles}</div></section>
<section id="editor"><form class="panel" id="settings" action="{route}#editor" method="{post}"><h2>{label}</h2><label>GitHub username<input name="u" value="{user}" maxlength="39" required></label><input type="hidden" name="card" value="{kind}">{fields}<button>Generate preview →</button></form>
<div class="panel stage"><h2>Preview</h2><p>{info}</p><div class="art"><img src="{}" alt="{label} preview"></div><nav><a href="{}">Open SVG ↗</a><a href="{}" download="github-{kind}.svg">Save SVG</a>{json_link}</nav><p>Select the code and copy it into your README.</p>{code}<details><summary>README bundle</summary><textarea aria-label="README bundle" rows="10" readonly>{}</textarea></details></div></section></main></body></html>"##,
        esc(&preview),
        esc(&preview),
        esc(&preview),
        esc(&bundle)
    )
}

