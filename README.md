<div align="center">

# ≋ GitHub Stats

**Turn a public GitHub username into a README card.**

![Example profile for Badmunda05](public/example.svg)

[![Deploy on Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https%3A%2F%2Fgithub.com%2FBadmunda05%2FGithub-Stats)
[![Deploy to Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy?repo=https://github.com/Badmunda05/Github-Stats)

</div>

The preview above is a saved snapshot. Each handle gets its own contour pattern. Pick a palette, switch off motion if you prefer, and copy the Markdown or save an SVG. The same endpoint also returns JSON.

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
![Project](https://YOUR-HOST/api/card?username=Badmunda05&type=repo&repo=cppgram&theme=iris)
~~~

| Card type | What it shows |
| --- | --- |
| `profile` | Bio, public repo count, followers, stars and forks |
| `stats` | Original repo count, stars, forks and distinct primary languages |
| `projects` | Up to four original repositories ranked by stars |
| `activity` | Latest push date for up to four recently pushed original repositories |
| `languages` | Top four primary languages by repository count |
| `repo` | One public repository. Supply its name in `repo` and its owner in `username` |
| `banner` | A compact signature with the handle and bio |

**GET** `/api/card` defaults to `username=Badmunda05`, `type=profile`, `theme=tide` and SVG output. Choose `tide`, `ember`, `iris`, `paper` or `ink`. Set `animate=false` to disable wave motion. Reduced motion preferences are respected.

~~~sh
curl 'http://localhost:3000/api/card?username=Badmunda05&format=json'
~~~

JSON returns the profile summary or the requested repository. Errors are JSON with an HTTP status such as 400 for invalid input, 404 for a missing public resource, or 429 for an upstream limit.

## How the numbers work

- Public repo counts include forks. Aggregate stars, forks, languages and rankings exclude forked repositories. Languages count projects, not bytes.
- At most five pages of 100 public repositories are requested, sorted by latest push. For larger accounts, check `partial` and `sampled` before using totals.
- Profile data is cached in memory for ten minutes per instance. Concurrent lookups share one request sequence. Hosts and GitHub image proxies can cache rendered output longer.
- For higher GitHub limits, optionally set `GH_STATS_TOKEN` on the server with public read access only. Never put it in a URL or commit it. For high traffic, configure rate limits on your host.
- To update the saved preview with the local server running, use `curl -fsS http://localhost:3000/api/card -o public/example.svg`.

Built by [Badmunda05](https://github.com/Badmunda05) · Pbx Studio
