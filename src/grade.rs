use super::*;

// Public profile metrics that feed the grade. Each metric saturates toward 100 at its own scale,
// so one huge number cannot carry a profile on its own.
pub const GRADE_METRICS: [(&str, &str, f64, f64); 7] = [
    ("commits", "Commits", 2.0, 500.0),
    ("prs", "Pull requests", 3.0, 60.0),
    ("issues", "Issues", 1.0, 30.0),
    ("reviews", "Reviews", 2.0, 20.0),
    ("stars", "Stars", 4.0, 120.0),
    ("followers", "Followers", 1.0, 80.0),
    ("originals", "Repositories", 1.0, 40.0),
];
const LETTERS: [(f64, &str); 12] = [
    (95.0, "S+"),
    (90.0, "S"),
    (85.0, "A+"),
    (78.0, "A"),
    (72.0, "A-"),
    (66.0, "B+"),
    (60.0, "B"),
    (54.0, "B-"),
    (48.0, "C+"),
    (40.0, "C"),
    (32.0, "C-"),
    (0.0, "D"),
];
const VERSUS_ROWS: [(&str, &str); 8] = [
    ("commits", "Commits"),
    ("prs", "Pull requests"),
    ("issues", "Issues"),
    ("reviews", "Reviews"),
    ("stars", "Stars"),
    ("forks", "Forks"),
    ("followers", "Followers"),
    ("originals", "Repositories"),
];

fn share(x: f64, scale: f64) -> f64 {
    100.0 * (1.0 - (-x.max(0.0) / scale).exp())
}
fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}
pub fn letter(score: f64) -> &'static str {
    LETTERS
        .iter()
        .find(|(min, _)| score >= *min)
        .map_or("D", |g| g.1)
}

// Grade card JSON from a stats summary (data::load with k = "stats").
pub fn profile(u: &str, stats: &V) -> V {
    let mut weighted = 0.0;
    let mut metrics = vec![];
    for &(key, label, weight, scale) in GRADE_METRICS.iter() {
        let value = stats[key].as_u64().unwrap_or(0);
        let pct = share(value as f64, scale);
        weighted += weight * pct;
        metrics.push(json!({"key":key,"label":label,"value":value,"share":round1(pct)}));
    }
    let total: f64 = GRADE_METRICS.iter().map(|m| m.2).sum();
    let score = weighted / total;
    json!({"login":u,"grade":letter(score),"score":round1(score),"metrics":metrics})
}

// Versus JSON: both grades, every compared metric with its winner, and the overall winner.
pub async fn versus(app: &data::App, a: &str, b: &str, q: &Q, read: bool) -> Result<V> {
    let (sa, sb) = tokio::try_join!(
        data::load(app, a, "stats", q, false, read),
        data::load(app, b, "stats", q, false, read),
    )?;
    let (mut wa, mut wb) = (0u64, 0u64);
    let mut rows = vec![];
    for (key, label) in VERSUS_ROWS {
        let (x, y) = (sa[key].as_u64().unwrap_or(0), sb[key].as_u64().unwrap_or(0));
        let winner = if x > y {
            wa += 1;
            "a"
        } else if y > x {
            wb += 1;
            "b"
        } else {
            "tie"
        };
        rows.push(json!({"key":key,"label":label,"a":x,"b":y,"winner":winner}));
    }
    let winner = if wa > wb {
        "a"
    } else if wb > wa {
        "b"
    } else {
        "tie"
    };
    Ok(json!({
        "a": profile(a, &sa),
        "b": profile(b, &sb),
        "rows": rows,
        "wins": {"a": wa, "b": wb},
        "winner": winner,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letters_cover_the_range() {
        assert_eq!(letter(100.0), "S+");
        assert_eq!(letter(49.0), "C+");
        assert_eq!(letter(0.0), "D");
        assert_eq!(letter(-3.0), "D");
    }
    #[test]
    fn empty_profile_is_d() {
        let g = profile("x", &json!({}));
        assert_eq!(g["grade"], "D");
        assert_eq!(g["score"], 0.0);
        assert_eq!(g["metrics"].as_array().unwrap().len(), GRADE_METRICS.len());
    }
    #[test]
    fn busy_profile_grades_higher() {
        let big = profile(
            "x",
            &json!({"commits":2000,"prs":200,"issues":80,"reviews":60,"stars":900,"followers":500,"originals":120}),
        );
        assert!(big["score"].as_f64().unwrap() > 90.0);
        assert!(big["grade"].as_str().unwrap().starts_with('S'));
    }
}
