<div align="center">

# ≋ GitHub Stats

**Turn a public GitHub username into a README card.**

<img src="public/phantom.svg" width="184" alt="GitHub Stats app icon">

[![Deploy on Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https%3A%2F%2Fgithub.com%2FBadmunda05%2FGithub-Stats)
[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy?repo=https://github.com/Badmunda05/Github-Stats)

</div>

## Choose an editor

Open **Advanced** at / for 20 SVG endpoints, 79 themes and per-card controls. Try /?u=Badmunda05&card=profile&theme=jamun. **Studio** at /studio.html keeps the original /api/card links, JSON output and SVG downloads. Switch editors using the header. Both open with Jamun and keep the username when switching.

Code Quote rotates through short developer notes served by this project. Random About portraits are opt-in. Text entered into cards appears in public URLs, so keep secrets out of the editor.

The examples are saved snapshots of [@Badmunda05](https://github.com/Badmunda05). Each handle gets its own contour pattern. Pick a palette, switch off motion if you prefer, and copy the Markdown or save an SVG. The same endpoint also returns JSON.

## Studio · 12 cards · 91 palettes

| Contribution calendar · Pine Jade | Current streak · Plum Rose |
| --- | --- |
| ![Daily GitHub contributions](public/contributions.svg) | ![Current and longest streak](public/streak.svg) |
| **Milestones · Abyss Marigold** | **Pinned projects · Fog Violet** |
| ![Project milestones](public/trophies.svg) | ![Pinned public repositories](public/pinned.svg) |

![Animated greeting](public/typing.svg)

## Start locally

Use Node.js 22 or newer. Run npm ci for the compiler and Node types. No API key is required to start.

~~~sh
git clone https://github.com/Badmunda05/Github-Stats.git
cd Github-Stats
npm ci
npm test
npm start
~~~

Open [localhost:3000](http://localhost:3000). For a live README image, deploy the repository to Vercel or use the [Render blueprint](render.yaml). Open the deployed editor and select **Markdown** and **Copy**. A localhost URL only works on your machine.

## Embed a card

Replace `YOUR-HOST` with your deployed domain.

~~~markdown
![Profile](https://YOUR-HOST/api/card?username=Badmunda05&type=profile&theme=jamun)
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

**GET** `/api/card` defaults to `username=Badmunda05`, `type=profile`, `theme=jamun` and SVG output. Set `avatar=false` to hide the photo and ring. Set `animate=false` for a static image. Animations respect reduced motion where supported.

### Color guide

Choose an original palette (`jamun`, `phantom`, `tide`, `ember`, `iris`, `paper`, `ink`) or combine one family and one accent with a hyphen, for example `linen-sky`. The editor previews every option.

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


## Profile README

Enter your username and tap a Console tile. Choose Markdown and copy the embed. Replace YOUR-HOST with your deployment in these examples.

~~~md
![Profile views](https://YOUR-HOST/api/views?username=Badmunda05)
![Most used languages](https://YOUR-HOST/api/langstack?username=Badmunda05&limit=6)
![Top repositories](https://YOUR-HOST/api/top-repos?username=Badmunda05&limit=5)
![Streak](https://YOUR-HOST/api/streak?username=Badmunda05)
~~~

### Counting profile views

The badge counts GET requests that reach this deployment for a username, starting when you embed it. GitHub image caching, bots, direct requests and reloads affect totals. It cannot recover historical traffic or identify unique visitors. The counter stores lowercase usernames and totals only. The editor uses `preview=1` to read without counting. HEAD requests also leave totals unchanged.

- Local Node (22.13+ or 24) saves counts in `.stats-data/views.sqlite`. Set `STATS_DATA_DIR` to a writable persistent directory if needed. An ephemeral disk loses the data when replaced.
- On Vercel set both `UPSTASH_REDIS_REST_URL` and `UPSTASH_REDIS_REST_TOKEN` in server environment variables and redeploy. Use an HTTPS REST endpoint with GET and INCR access. Never put the token in an embed. Shared Redis also works on Node. If storage is missing on Vercel or unreachable, the badge reads Unavailable.
- For public deployments rate-limit the counter at your host to reduce artificial hits and storage usage.

Top Repos ranks public non-forks by stars then forks. Recent Activity sorts by the last push. These cards and the star and fork badges sample up to 500 recently updated repositories per account. Top Languages uses the language breakdown of up to 100 repositories, subject to API limits. Studio's language card counts primary languages by repository.

### Contact and contributors

Choose **Contact** in the Console. Enter a Telegram, YouTube, Twitter/X, Facebook or Instagram handle or profile URL, and an optional public email address. Only filled fields appear in copied Markdown and HTML. The image URL alone displays the badges without clickable destinations. Contact details stay in the editor until you publish the snippet.

Choose **Contributors** and enter a public GitHub repository as owner/repo. A bare repo name uses the selected GitHub username. The image links to GitHub’s contributors page. Up to 12 avatars appear per row, with initials when an image cannot be loaded. GitHub rate limits and caching apply.

~~~md
[![Telegram](https://YOUR-HOST/api/contact?platform=telegram)](https://t.me/YOUR_HANDLE)
[![Contributors](https://YOUR-HOST/api/contributors?repo=Badmunda05/Github-Stats&limit=12)](https://github.com/Badmunda05/Github-Stats/graphs/contributors)
~~~

## Advanced SVG routes

| Card | Endpoint | Extra parameters |
|------|----------|------------------|
| Stats | `/api/stats` | `show_icons`, `compact`, `include_private`, `hide_avatar_ring`, `section_spacing`, `hide` |
| Profile | `/api/profile` | none |
| Contact | `/api/contact` | `platform` accepts one or more comma-separated platform names |
| Contributors | `/api/contributors` | `repo=owner/name`, `limit` (1–24) |
| Profile views | `/api/views` | `preview=1` for read only |
| Top repos | `/api/top-repos` | `limit` (1–10) |
| Recent activity | `/api/activity` | `limit` (1–10) |
| Followers | `/api/followers` | Public followers |
| Total stars | `/api/stars` | Public originals |
| Total forks | `/api/forks` | Public originals |
| Code quote | `/api/quote` | Rotates daily in UTC |
| Top languages | `/api/langstack` | `limit` (3-15), `include_forks`, `hide`, `hide_title` |
| Pinned | `/api/pinned` | `hide_title` |
| Contributions | `/api/contribution-act` | `year`, `include_private`, `hide_title` |
| Streak | `/api/streak` | `include_private`, `hide_title` |
| Trophies | `/api/trophies` | `columns` (2-4), `include_private`, `hide_title` |
| Banner | `/api/banner` | `hide_stats` |
| About | `/api/about` | `query`, `username`, `randompfp`, `avatar`, `font`, `size`, `loop`, `theme` |
| Repo | `/api/repo` | `repo` (owner/name or URL), `hide`, `title`, `description`, `font`, `columns`, `width`, `max_topics`, `max_langs`, `show_owner` |
| Typing | `/api/typing` | `text` (`;` = next line), `font`, `color`, `size`, `speed`, `pause`, `width`, `height`, `center`, `cursor`, `erase`, `weight`, `bg` |

Try /api/profile?username=Badmunda05&theme=jamun or /api/typing?text=Hello&color=d39bff. For themed cards add theme, border_radius and animate. Typing has its own color controls. Only configure GH_STATS_TOKEN with public read access.

## License and provenance

See [source notices](NOTICE.md) and [GPL-3.0](LICENSE) for the Advanced integration.
