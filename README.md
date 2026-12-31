<div align="center">

# ≋ GitHub Stats

**Turn a public GitHub username into a README card.**

![Example profile for Badmunda05](public/example.svg)

[![Deploy on Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https%3A%2F%2Fgithub.com%2FBadmunda05%2FGithub-Stats)
[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy?repo=https://github.com/Badmunda05/Github-Stats)

</div>

The examples are saved snapshots of [@Badmunda05](https://github.com/Badmunda05). Each handle gets its own contour pattern. Pick a palette, switch off motion if you prefer, and copy the Markdown or save an SVG. The same endpoint also returns JSON.

## 12 cards · 77 palettes

| Contribution calendar · Pine Jade | Current streak · Plum Rose |
| --- | --- |
| ![Daily GitHub contributions](public/contributions.svg) | ![Current and longest streak](public/streak.svg) |
| **Milestones · Abyss Marigold** | **Pinned projects · Fog Violet** |
| ![Project milestones](public/trophies.svg) | ![Pinned public repositories](public/pinned.svg) |

![Animated greeting](public/typing.svg)

## Start locally

Use Node.js 22 or newer. No npm packages or API key are required.

~~~sh
git clone https://github.com/Badmunda05/Github-Stats.git
cd Github-Stats
npm test
npm start
~~~

Open [localhost:3000](http://localhost:3000). For a live README image, deploy the repository to Vercel or use the [Render blueprint](render.yaml). Open the deployed editor and click **Copy Markdown**. A localhost URL only works on your machine.

## Embed a card

Replace `YOUR-HOST` with your deployed domain.

~~~markdown
![Profile](https://YOUR-HOST/api/card?username=Badmunda05&type=profile&theme=tide)
![Contributions](https://YOUR-HOST/api/card?username=Badmunda05&type=contributions&theme=pine-jade)
![Streak](https://YOUR-HOST/api/card?username=Badmunda05&type=streak&theme=plum-rose)
![Pins](https://YOUR-HOST/api/card?username=Badmunda05&type=pinned&theme=fog-violet)
![Milestones](https://YOUR-HOST/api/card?username=Badmunda05&type=trophies&theme=abyss-marigold)
![Greeting](https://YOUR-HOST/api/card?username=Badmunda05&type=typing&text=Hello%20GitHub&theme=basalt-lemon)
![Project](https://YOUR-HOST/api/card?username=Badmunda05&type=repo&repo=cppgram&theme=iris)
~~~

| Card type | What it shows |
| --- | --- |
| `profile` | GitHub avatar with animated ring, bio, public repo count, followers, stars and forks |
| `stats` | Original repo count, stars, forks and distinct primary languages |
| `projects` | Up to four original repositories ranked by stars |
| `activity` | Latest push date for up to four recently pushed original repositories |
| `languages` | Top four primary languages by repository count |
| `repo` | One public repository. Supply its name in `repo` and its owner in `username` |
| `banner` | A compact signature with the handle and bio |
| `streak` | Current and longest run of consecutive contribution days, active days and contribution total |
| `contributions` | Daily contribution heatmap for up to 365 days |
| `pinned` | Up to six public repositories in profile pin order |
| `trophies` | Pbx Studio milestones for originals, stars, forks and followers, with progress to each next tier |
| `typing` | A looping greeting. Set `text` to a URL-encoded message of 1–52 characters. Keep sensitive data out of URLs. |

**GET** `/api/card` defaults to `username=Badmunda05`, `type=profile`, `theme=tide` and SVG output. Set `avatar=false` to hide the photo and ring. Set `animate=false` for a static image. Animations respect reduced motion where supported.

### Color guide

Choose an original palette (`tide`, `ember`, `iris`, `paper`, `ink`) or combine one family and one accent with a hyphen, for example `linen-sky`. The editor previews every option.

- **Dark** · `abyss`, `plum`, `pine`, `basalt`
- **Light** · `linen`, `fog`
- **Accents** · `jade`, `sky`, `marigold`, `rose`, `violet`, `lemon`, `coral`, `frost`, `lilac`, `peach`, `pool`, `pearl`

### JSON

~~~sh
curl 'http://localhost:3000/api/card?username=Badmunda05&format=json'
~~~

JSON returns the profile summary, selected repository, public pins, calendar data or typing message. The trophies response includes an `awards` array. Avatar bytes are embedded only in profile SVGs. Errors are JSON with an HTTP status such as 400 for invalid input, 404 for a missing public resource, or 429 for an upstream limit.

## How the numbers work

- The contribution calendar and pins come from anonymous, English-language GitHub pages. They can become unavailable if GitHub changes its markup or blocks requests. No credentials are sent to these pages or to the avatar host.
- Calendar counts reflect what the user displays publicly, including anonymized activity if enabled. Streaks use the last 365 displayed dates at most. A run ending yesterday stays current until today finishes. The longest run covers this window only.
- Pinned cards exclude the automatic popular repository list. Trophies are local progress markers independent of official GitHub achievements.
- Photos come from GitHub’s avatar host. If unavailable or over 256 KiB, initials appear inside the ring.

- Public repo counts include forks. Aggregate stars, forks, languages and rankings exclude forked repositories. Languages count projects, not bytes.
- At most five pages of 100 public repositories are requested, sorted by latest push. For larger accounts, check `partial` and `sampled` before using totals.
- Profile data is cached in memory for ten minutes per instance. Concurrent lookups share one request sequence. Hosts and GitHub image proxies can cache rendered output longer.
- For higher GitHub limits, optionally set `GH_STATS_TOKEN` on the server with public read access only. Never put it in a URL or commit it. For high traffic, configure rate limits on your host.
- To update the saved preview with the local server running, use `curl -fsS http://localhost:3000/api/card -o public/example.svg`.

Built by [Badmunda05](https://github.com/Badmunda05) · Pbx Studio
