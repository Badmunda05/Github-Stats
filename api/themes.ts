import { THEME_NAMES } from "../themes/index.js";

export default function handler(_req: unknown, res: any) {
  res.setHeader("Content-Type", "application/json; charset=utf-8");
  res.setHeader("Access-Control-Allow-Origin", "*");
  res.setHeader("Cache-Control", "public, max-age=3600");
  res.status(200).send(JSON.stringify({ count: THEME_NAMES.length, themes: THEME_NAMES }));
}
