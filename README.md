# GitHub Stats • Rust

Generate SVG cards for a public GitHub profile or repository. Axum serves both the API and the HTML editor. The advanced editor works with HTML and CSS; the live Studio uses a small JavaScript module.

## Run locally

Install current stable Rust with Cargo. On Ubuntu, install `build-essential pkg-config libssl-dev ca-certificates`. SQLite is bundled.

```sh
cargo run --release --locked --no-default-features --bin github-stats
```

Open [the console](http://localhost:3000/) or [Studio](http://localhost:3000/studio.html). Pick a card and theme, enter a username and press **Generate**. Select and copy the generated Markdown into your README. Use a publicly reachable deployment URL for GitHub embeds.

## API

- `/api/stats?username=Badmunda05` returns a profile stats card.
- `/api/card?username=Badmunda05&type=streak&format=json` returns Studio data. Change `json` to `svg` for an image.
- `/api/grade?username=Badmunda05` returns a letter grade (S+ to D) from public activity, stars, followers and repositories.
- `/api/vs?username=Badmunda05&vs=cntox` compares two public profiles metric by metric and names the leader.
- `/api/themes` lists both palettes. `/health` checks the server. `/ios.css` is the console stylesheet.

The console provides 23 card paths under `/api/`. Themes: 125 for cards and 200 for Studio, including the hacker, cute girl, game and op sets.

```text
stats profile showcase views langstack top-repos streak contact contributors
activity contribution-act followers stars forks pinned trophies
banner about repo typing quote grade vs
```

Studio supports all 23 card types, including views, public repository contributors, contacts, followers, stars, forks, about and quote. Use the editor for card-specific inputs. Only include information you want visible in public contact links.

## Animated complete profile

Use `/api/showcase?username=Badmunda05&theme=aurora` for a single card with a profile photo, public stats, language mix, streak and pinned repositories.

Signature effects: `sakura`, `galaxy`, `aurora`, `neon_dreams` (plus other neon and Sakura variants). Glass panels, orbital portrait borders and animated language bars are also available on the existing relevant cards. Add `animate=false` for a static card; reduced-motion preferences are respected.

Live Studio uses `palette=studio` on direct API requests to select all 200 palettes, while the default direct API retains the 125 card palettes. Missing GitHub streak data or pins are shown as unavailable rather than as fabricated counts. Language percentages on Showcase are based on original public repository primary languages, not bytes. Hosted previews depend on GitHub quotas and service availability.

### Individual glass cards and cyber themes

- `/api/views?username=Badmunda05&theme=hacker_glass_matrix&preview=1`: request-count preview (not unique visitors). Remove `preview=1` only for a real embed. Hosted counts require the configured Redis service.
- `/api/contributors?username=Badmunda05&repo=Github-Stats&theme=hacker_glass_ice`: public contributors, avatars and contribution counts. `/api/collab` is an alias; it does not disclose private collaborators. Add `style=compact` for the legacy avatar strip.
- Followers, stars, and forks offer the larger glass card by default; `style=compact` preserves the original badge dimensions.
- `/api/contact?platform=telegram&style=glass&theme=glass_ocean`: styled platform badges. Default contact badges remain compatible with existing links.
- Six new hacker glass palettes feature Matrix code rain, circuit paths, scanlines and glitch traces. Four premium glass palettes offer prismatic highlights. All animation respects `animate=false` and reduced-motion settings.

## Deployment

Run `docker build -t github-stats .` then `docker run --rm -p 3000:3000 -v stats-data:/data github-stats`. Render can use `render.yaml`. Vercel routing uses `vercel.json` and the Rust handler in `api/handler.rs`. Keep Cargo default features enabled for Vercel. The standalone server binds to all interfaces on `PORT` (default 3000).

- Set `PUBLIC_BASE_URL` to the external HTTPS origin for embeds. The editor can also use `RENDER_EXTERNAL_URL`.
- Optionally set `GH_STATS_TOKEN` as a server secret for GitHub rate limits. Use a token limited to public read access. Never commit tokens.
- For a persistent server, mount a writable directory at `STATS_DATA_DIR` (default `.stats-data` or Docker `/data`). Back up `views.sqlite` before moving an existing counter.
- For Vercel or ephemeral storage, set both `UPSTASH_REDIS_REST_URL` and `UPSTASH_REDIS_REST_TOKEN` to persist views. A local database on ephemeral storage can reset. Views count image requests, not unique GitHub visitors.

## Scope and verification

The advanced Rust editor uses form submissions and manual copying. Live Studio supports instant previews, clipboard export and a local appearance preference. Random avatar mode and private contributions are omitted. Layouts and some customization options differ from the earlier UI.

GitHub response time and quotas affect cold requests. Repository scans are bounded, language totals may fall back to primary languages, and pins and calendar data depend on GitHub's public markup. Large profiles or throttled requests may show partial data.

```sh
cargo fmt --check
cargo test --locked
cargo test --locked --test http live_cards -- --ignored
```

The last command uses live GitHub data. Local checks cover the Rust server and handler compilation. Docker, hosted deployments and external Redis need separate smoke tests.

See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).

## Examples

Live, animated cards generated by this project's Rust API from public GitHub data. Open the [live Studio](https://github-stats-eosin-one.vercel.app/studio) to customize any card.

### Galaxy · complete profile

[![Galaxy complete profile](https://github-stats-eosin-one.vercel.app/api/showcase?username=Badmunda05&theme=galaxy)](https://github-stats-eosin-one.vercel.app/studio)

### Hacker Matrix · profile

![Hacker Matrix profile](https://github-stats-eosin-one.vercel.app/api/profile?username=Badmunda05&theme=hacker_glass_matrix)

### Sakura · repository

![Sakura repository](https://github-stats-eosin-one.vercel.app/api/repo?username=Badmunda05&repo=Github-Stats&theme=sakura)

### Neon · languages

![Neon languages](https://github-stats-eosin-one.vercel.app/api/langstack?username=Badmunda05&theme=neon_dreams)

### Aurora · contributors

![Aurora contributors](https://github-stats-eosin-one.vercel.app/api/contributors?username=Badmunda05&repo=Github-Stats&theme=aurora)

<details>
<summary>Offline sample cards (fixture data)</summary>

These original examples use sample data rather than a live account.

![Stats](examples/stats.svg)
![Pinned](examples/pinned.svg)
![Trophies](examples/trophies.svg)
![Typing](examples/typing.svg)
![Grade](examples/grade.svg)
![Versus](examples/vs.svg)

</details>

The live studio is at `/studio`. It previews all 23 Studio card types and all 200 Studio themes, and it exports Markdown, SVG or JSON.

