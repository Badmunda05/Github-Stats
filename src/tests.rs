use super::*;
#[test]
fn username_bounds() {
    for u in ["", "a--b", "/repo", "-a", "a-", "x:y", "<script>"] {
        assert!(!valid(u))
    }
    assert!(valid(&"a".repeat(39)));
    assert!(!valid(&"a".repeat(40)));
}
#[test]
fn owner_and_repository() {
    assert_eq!(slug("a", "https://github.com/a/b/").unwrap(), ("a", "b"));
    for r in ["..", "a/../b", "../foo", "x?a=1", "a/."] {
        assert!(slug("a", r).is_err())
    }
}
#[test]
fn all_editors_are_native() {
    for studio in [true, false] {
        assert_eq!(
            THEMES[studio as usize].len(),
            if studio { 200 } else { 125 }
        );
        for k in if studio {
            STUDIO.to_vec()
        } else {
            CARDS.iter().map(|x| x.0).collect()
        } {
            let html = editor::html(
                &HeaderMap::new(),
                &Q::from([("card".into(), k.into())]),
                studio,
            );
            assert!(!html.contains("<script"));
            assert!(!html.contains("onclick"));
            assert!(html.contains(if studio { "/api/card?" } else { "/api/" }));
            assert!(html.contains("Generate preview"));
        }
    }
}
#[test]
fn untrusted_text_is_inert() {
    let value = "</textarea><script>alert(1)</script>";
    let q = Q::from([
        ("text".into(), value.into()),
        ("card".into(), "typing".into()),
    ]);
    let html = editor::html(&HeaderMap::new(), &q, false);
    assert!(!html.contains("<script>"));
    let art = cards::render(
        "typing",
        &json!({"message":value}),
        &q,
        &THEMES[0]["jamun"],
        false,
    );
    assert!(art.contains("&lt;script&gt;"));
    assert!(!art.contains("<script>"));
}
#[test]
fn gallery_counts() {
    let html = editor::html(&HeaderMap::new(), &Q::new(), false);
    assert_eq!(html.matches("class=\"ep\"").count(), CARDS.len());
    assert!(html.contains("popovertarget=\"themes\""));
    assert!(!html.contains("href=\"/api/themes\""));
    assert_eq!(html.matches("aria-current=").count(), THEMES[0].len());
    assert_eq!(CARDS.len(), 23)
}
#[test]
fn calendar_handles_yesterday() {
    let mut body = String::new();
    for (i, n) in ["1,210", "2", "No"].iter().enumerate() {
        body += &format!(
            r#"<td id="a{i}" data-date="2026-12-0{}"></td><tool-tip for="a{i}">{n} contributions</tool-tip>"#,
            i + 1
        )
    }
    let cal = data::calendar(&body).unwrap();
    assert_eq!(cal["longest"], 2);
    assert_eq!(cal["current"], 2);
    assert_eq!(cal["total"], 1212);
    assert!(data::calendar(&body.replace("-03", "-05")).is_err());
    assert!(data::calendar("").is_err())
}
#[test]
fn pins_exclude_popular() {
    let s = r#"<h2>Pinned</h2><div class="pinned-item-list-item-content"><a href="/badmunda05/cppgram">cppgram</a></li>"#;
    assert_eq!(data::pins(s).len(), 1);
    assert!(data::pins(&s.replace("Pinned", "Popular")).is_empty())
}
#[test]
fn ranking_excludes_forks_and_private() {
    let rows:Vec<_>=[("one",1,false,false),("two",50,false,false),("hidden",80,true,false),("copy",82,false,true)].into_iter().map(|(n,s,p,f)|json!({"name":n,"stargazers_count":s,"private":p,"fork":f,"language":"Rust"})).collect();
    let summary = data::summarize(&json!({"login":"test","public_repos":3}), &rows, false);
    assert_eq!(summary["stars"], 51);
    assert_eq!(summary["top"][0]["name"], "two");
    assert_eq!(summary["languages"][0][1], 2)
}
#[test]
fn links_not_sent_to_badges() {
    let q = Q::from([
        ("gmail".into(), "mail@example.com".into()),
        ("telegram".into(), "@dev".into()),
        ("card".into(), "contact".into()),
    ]);
    let html = editor::html(&HeaderMap::new(), &q, false);
    assert!(html.contains("mailto:mail@example.com"));
    assert!(html.contains("https://t.me/dev"));
    assert!(!social::badges(&q).unwrap().contains("example.com"));
    assert!(social::links(&Q::from([(
        "twitter".into(),
        "https://evil.invalid/dev".into()
    )]))
    .is_err());
}
#[test]
fn view_preview_is_read_only() {
    let page = editor::html(
        &HeaderMap::new(),
        &Q::from([("card".into(), "views".into())]),
        false,
    );
    assert!(page.contains("preview=1"));
    assert!(!page
        .split("<textarea")
        .nth(1)
        .unwrap()
        .contains("preview=1"))
}
#[test]
fn palettes_render_static() {
    for (i, set) in THEMES.iter().enumerate() {
        for p in set.values() {
            let art = cards::render(
                "profile",
                &json!({"login":"demo","bio":"<test>"}),
                &Q::from([("animate".into(), "false".into())]),
                p,
                i == 1,
            );
            assert!(art.contains("&lt;test&gt;"));
            assert!(!art.contains("@keyframes"));
        }
    }
}
#[test]
fn social_icons() {
    for [n, _, _] in social::BADGES.iter() {
        let svg = social::badges(&Q::from([("platform".into(), n.clone())])).unwrap();
        assert!(svg.contains("width=\"152\""));
        assert!(svg.contains(&n.to_uppercase()))
    }
}
#[test]
fn grade_card_renders_and_escapes() {
    let p = &THEMES[0]["op_god_mode"];
    let g = grade::profile("a<b", &json!({"commits":900,"stars":50}));
    let art = cards::render(
        "grade",
        &g,
        &Q::from([("title".into(), "<t>".into())]),
        p,
        false,
    );
    assert!(art.starts_with("<svg") && art.ends_with("</svg>"));
    assert!(art.contains("&lt;t&gt;") && art.contains("@a&lt;b"));
    assert!(!art.contains("<t>"));
}
#[test]
fn versus_card_names_the_leader() {
    let p = &THEMES[0]["cyberpunk"];
    let v = json!({
        "a": grade::profile("alpha", &json!({})),
        "b": grade::profile("cntox", &json!({"stars":300})),
        "rows": [{"key":"stars","label":"Stars","a":5,"b":9,"winner":"b"}],
        "wins": {"a":0,"b":1},
        "winner": "b"
    });
    let art = cards::render(
        "vs",
        &v,
        &Q::from([("title".into(), "<x>".into())]),
        p,
        false,
    );
    assert!(art.contains("&lt;x&gt;"));
    assert!(art.contains("@cntox leads 1–0"));
    assert!(art.contains("@alpha"));
}
#[test]
fn every_theme_has_a_border_and_radius() {
    for set in THEMES.iter() {
        for (name, p) in set {
            assert!(p.bg.starts_with('#'), "{name}");
            assert!(p.border.len() >= 4, "{name}");
            assert!(p.radius <= 32, "{name}");
        }
    }
    for name in [
        "hacker_matrix",
        "cute_girl_kawaii",
        "game_level_up",
        "op_legendary_gold",
    ] {
        assert!(THEMES[0].contains_key(name), "{name}");
    }
}


#[test]
fn showcase_theme_effects_and_motion_opt_out() {
    let model = json!({
        "login":"demo", "name":"Demo <name>", "bio":"Test & verify",
        "publicRepos":9, "stars":30, "forks":7, "followers":4,
        "following":1, "originals":8,
        "languages":[["Rust",3],["Python",1]],
        "streak":{"current":2,"longest":5,"total":12,"through":"2027-01-02"},
        "pinned":[{"fullName":"demo/project"}]
    });
    for (theme, effect) in [("sakura", "petal"), ("galaxy", "spark"), ("aurora", "veil"), ("neon_dreams", "trace")] {
        let mut q = Q::from([("theme".into(),theme.into())]);
        let art = cards::render("showcase", &model, &q, &THEMES[0][theme], false);
        assert!(art.starts_with("<svg") && art.ends_with("</svg>"));
        assert!(art.contains(&format!("class=\"{effect}\"")));
        for text in ["@demo", "Demo &lt;name&gt;", "Test &amp; verify", "75.0%", "2 days", "demo/project"] {
            assert!(art.contains(text), "{theme}: {text}");
        }
        assert!(art.contains("@keyframes grow"));
        q.insert("animate".into(),"false".into());
        let static_art = cards::render("showcase", &model, &q, &THEMES[0][theme], false);
        assert!(!static_art.contains("@keyframes"));
    }
}

#[test]
fn showcase_unavailable_sections_not_zero() {
    let art = cards::render("showcase", &json!({"login":"demo"}), &Q::new(), &THEMES[0]["sakura"], false);
    assert!(art.contains("Unavailable"));
    assert!(art.contains("Pinned repositories unavailable"));
}

#[test]
fn hacker_and_individual_glass_cards() {
    for (theme,marker) in [
        ("hacker_glass_matrix","codefall"),
        ("hacker_glass_ice","trace"),
        ("hacker_glass_crimson","glitchbit"),
        ("hacker_glass_violet","scan"),
        ("glass_moonlight","prism")
    ] {
        let p=&THEMES[0][theme];
        assert!(THEMES[1].contains_key(theme));
        let mut q=Q::from([("theme".into(),theme.into())]);
        let art=cards::render("views",&json!({"login":"demo","views":42}),&q,p,false);
        assert!(art.contains(&format!("class=\"{marker}\"")));
        assert!(art.contains("Profile Views")&&art.contains(">42<")&&art.contains("url(#glass)"));
        q.insert("animate".into(),"false".into());
        assert!(!cards::render("views",&json!({"login":"demo","views":42}),&q,p,false).contains("@keyframes"));
        q.insert("style".into(),"compact".into());
        assert!(cards::render("views",&json!({"login":"demo","views":42}),&q,p,false).contains("width=\"288\""));
    }
}
#[test]
fn contributor_and_contact_cards_escape_and_preserve_legacy() {
    let p=&THEMES[0]["hacker_glass_matrix"];
    let q=Q::from([("theme".into(),"hacker_glass_matrix".into()),("platform".into(),"telegram".into())]);
    let data=json!({"repository":"demo/project","contributors":[{"login":"<demo>","contributions":17}]});
    let card=cards::render("contributors",&data,&q,p,false);
    assert!(card.contains("&lt;demo&gt;")&&card.contains("17 contributions"));
    assert!(card.contains("Public contribution history"));
    assert!(social::glass_badges(&q,p).unwrap().contains("url(#glass)"));
    assert!(social::badges(&q).unwrap().contains("width=\"152\""));
    assert_eq!(canonical("collab"),"contributors");
}
