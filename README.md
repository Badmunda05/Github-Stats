# GitHub Stats • Rust

Generate SVG cards for a public GitHub profile or repository. Axum serves both the API and the HTML editor. The browser needs only HTML and CSS.

## Run locally

Install current stable Rust with Cargo. On Ubuntu, install `build-essential pkg-config libssl-dev ca-certificates`. SQLite is bundled.

```sh
cargo run --release --locked --no-default-features --bin github-stats
```

Open [the console](http://localhost:3000/) or [Studio](http://localhost:3000/studio.html). Pick a card and theme, enter a username and press **Generate**. Select and copy the generated Markdown into your README. Use a publicly reachable deployment URL for GitHub embeds.

## API

- `/api/stats?username=Badmunda05` returns a profile stats card.
- `/api/card?username=Badmunda05&type=streak&format=json` returns Studio data. Change `json` to `svg` for an image.
- `/api/themes` lists both palettes. `/health` checks the server.

The console provides 20 card paths under `/api/`.

```text
stats profile views langstack top-repos streak contact contributors
activity contribution-act followers stars forks pinned trophies
banner about repo typing quote
```

Studio supports profile, stats, languages, projects, repo, activity, banner, pinned, streak, contributions, trophies and typing. Use the editor for card-specific inputs. Only include information you want visible in public contact links.

## Deployment

Run `docker build -t github-stats .` then `docker run --rm -p 3000:3000 -v stats-data:/data github-stats`. Render can use `render.yaml`. Vercel routing uses `vercel.json` and the Rust handler in `api/handler.rs`. Keep Cargo default features enabled for Vercel. The standalone server binds to all interfaces on `PORT` (default 3000).

- Set `PUBLIC_BASE_URL` to the external HTTPS origin for embeds. The editor can also use `RENDER_EXTERNAL_URL`.
- Optionally set `GH_STATS_TOKEN` as a server secret for GitHub rate limits. Use a token limited to public read access. Never commit tokens.
- For a persistent server, mount a writable directory at `STATS_DATA_DIR` (default `.stats-data` or Docker `/data`). Back up `views.sqlite` before moving an existing counter.
- For Vercel or ephemeral storage, set both `UPSTASH_REDIS_REST_URL` and `UPSTASH_REDIS_REST_TOKEN` to persist views. A local database on ephemeral storage can reset. Views count image requests, not unique GitHub visitors.

## Scope and verification

The Rust editor uses form submissions and manual copying. Browser-local preferences, instant JS previews, clipboard buttons, random avatar mode and private contributions are omitted. Layouts, animations and some customization options differ from the earlier UI.

GitHub response time and quotas affect cold requests. Repository scans are bounded, language totals may fall back to primary languages, and pins and calendar data depend on GitHub's public markup. Large profiles or throttled requests may show partial data.

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --test http live_cards -- --ignored
```

The last command uses live GitHub data. Local checks cover the Rust server and handler compilation. Docker, hosted deployments and external Redis need separate smoke tests.

See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
