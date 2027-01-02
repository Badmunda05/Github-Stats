use super::*;
pub static BADGES: LazyLock<Vec<[String; 3]>> =
    LazyLock::new(|| serde_json::from_str(include_str!("badges.json")).unwrap());
pub fn badges(q: &Q) -> Result<String> {
    let parts = param(
        q,
        "platform",
        "telegram,gmail,youtube,twitter,facebook,instagram",
    );
    let keys: Vec<_> = parts.split(',').collect();
    if keys.len() > 6 {
        return Err("Invalid platform");
    }
    let mut body = String::new();
    for (i, k) in keys.iter().enumerate() {
        let [_, color, icon] = BADGES
            .iter()
            .find(|b| b[0] == *k)
            .ok_or("Invalid platform")?;
        body += &format!(
            r#"<g transform="translate({} {})"><rect width="152" height="40" rx="4" fill="{color}"/><g transform="translate(11 9) scale(.9)">{icon}</g><text x="91" y="25" text-anchor="middle" font-weight="bold" letter-spacing="1.6" font-size="13">{}</text></g>"#,
            i % 3 * 158,
            i / 3 * 46,
            k.to_uppercase()
        );
    }
    Ok(cards::svg(
        keys.len().min(3) * 158 - 6,
        keys.len().div_ceil(3) * 46 - 6,
        parts,
        &body,
    ))
}
pub fn links(q: &Q) -> Result<Vec<(String, String)>> {
    let mut links = vec![];
    for (i, [name, _, _]) in BADGES.iter().enumerate() {
        let val = param(q, name, "");
        if val.is_empty() {
            continue;
        }
        let host = [
            "t.me",
            "",
            "youtube.com",
            "x.com",
            "facebook.com",
            "instagram.com",
        ][i];
        let href = if host.is_empty() {
            if !Regex::new(r"^[a-zA-Z0-9._+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$")
                .unwrap()
                .is_match(val)
            {
                return Err("Invalid public email");
            }
            format!("mailto:{val}")
        } else {
            let mut id = val.to_string();
            if val.contains("://") {
                let url = url::Url::parse(val).map_err(|_| "Invalid link")?;
                let h = url.host_str().unwrap_or("").trim_start_matches("www.");
                if !matches!(url.scheme(), "https" | "http")
                    || !(h == host || i == 3 && h == "twitter.com")
                {
                    return Err("Check the social platform URL");
                }
                id = url.path().trim_matches('/').into()
            }
            let id = id.trim_start_matches('@');
            if i == 2
                && Regex::new(r"^(channel|user|c)/[A-Za-z0-9_.-]+$")
                    .unwrap()
                    .is_match(id)
            {
                format!("https://{host}/{id}")
            } else {
                if !Regex::new(r"^[A-Za-z0-9_][A-Za-z0-9_.-]{0,99}$")
                    .unwrap()
                    .is_match(id)
                {
                    return Err("Enter handles or profile URLs");
                }
                format!("https://{host}/{}{id}", if i == 2 { "@" } else { "" })
            }
        };
        links.push((name.clone(), href));
    }
    Ok(links)
}
pub async fn people(app: &data::App, u: &str, q: &Q) -> Result<String> {
    let (a, b) = slug(u, param(q, "repo", ""))?;
    let n = num(q, "limit", 12, 1, 24);
    let list = app
        .api(&format!("repos/{a}/{b}/contributors?per_page={n}"), false)
        .await?;
    let users: Vec<_> = list
        .as_array()
        .ok_or("Missing contributors")?
        .iter()
        .take(n)
        .filter_map(|p| Some((p["login"].as_str()?.to_string(), p["id"].as_u64()?)))
        .collect();
    let len = users.len();
    if len == 0 {
        return Ok(cards::svg(
            260,
            40,
            "No contributors",
            r##"<text x="8" y="27" fill="#967dcf">No contributors yet</text>"##,
        ));
    }
    let mut body = String::from(
        r#"<defs><clipPath id="circle"><circle cx="24" cy="24" r="24"/></clipPath></defs>"#,
    );
    let mut pics = stream::iter(users.into_iter().enumerate())
        .map(|(i, (name, id))| async move { (i, name, app.avatar(id).await) })
        .buffered(8);
    while let Some((i, name, photo)) = pics.next().await {
        let item = if photo.is_empty() {
            format!(
                r##"<circle cx="24" cy="24" r="24" fill="#5557bb"/><text x="24" y="30" text-anchor="middle">{}</text>"##,
                esc(&name.chars().take(1).collect::<String>())
            )
        } else {
            format!(r#"<image width="48" height="48" href="{photo}" clip-path="url(#circle)"/>"#)
        };
        body += &format!(
            r#"<g transform="translate({} {})"><title>{}</title>{item}</g>"#,
            i % 12 * 52,
            i / 12 * 52,
            esc(&name)
        )
    }
    Ok(cards::svg(
        len.min(12) * 52 - 4,
        len.div_ceil(12) * 52 - 4,
        "Contributors",
        &body,
    ))
}


// Public repository contributors, not private collaboration or access settings.
pub async fn people_data(app: &data::App, u: &str, q: &Q, photos: bool) -> Result<V> {
    let (a,b) = slug(u,param(q,"repo",""))?;
    let n = num(q,"limit",12,1,24);
    let list=app.api(&format!("repos/{a}/{b}/contributors?per_page={n}"),false).await?;
    let users:Vec<_>=list.as_array().ok_or("Missing contributors")?
        .iter().take(n).filter_map(|p|Some((p["login"].as_str()?.to_owned(),p["id"].as_u64()?,p["contributions"].as_u64()))).collect();
    let mut rows=Vec::new();
    let mut pics=stream::iter(users).map(|(login,id,contributions)|async move {
        let photo=if photos {app.avatar(id).await} else {String::new()};
        json!({"login":login,"contributions":contributions,"photo":photo})
    }).buffered(8);
    while let Some(row)=pics.next().await {rows.push(row);}
    Ok(json!({"login":a,"repository":format!("{a}/{b}"),"contributors":rows,"limit":n}))
}
pub fn glass_badges(q:&Q,p:&Palette)->Result<String> {
    let parts=param(q,"platform","telegram,gmail,youtube,twitter,facebook,instagram");
    let keys:Vec<_>=parts.split(',').collect();
    if keys.len()>6 {return Err("Invalid platform");}
    let mut art=String::new();
    art+=&cards::label(24,42,22,&p.fg,"Contact");
    for (i,k) in keys.iter().enumerate() {
        let [_,color,icon]=BADGES.iter().find(|b|b[0]==*k).ok_or("Invalid platform")?;
        let x=24+(i%2)*356;
        let y=62+(i/2)*73;
        art+=&cards::glass(x,y,344,62);
        art+=&format!(r##"<g transform="translate({} {})"><circle cx="20" cy="20" r="20" fill="{color}"/><g transform="translate(9 9) scale(.9)">{icon}</g></g>"##,x+12,y+11);
        art+=&cards::label(x+66,y+38,17,&p.fg,&k.to_uppercase());
    }
    Ok(cards::animated_frame(760,86+keys.len().div_ceil(2)*73,p,q,num(q,"border_radius",p.radius,0,32),"Contact",&art))
}
