import { sanitizeUsername } from "../utils/sanitize.js";

export async function countViews(user: string, increment: boolean): Promise<number> {
  const key = "profile-views:" + sanitizeUsername(user).toLowerCase();
  const url = process.env.UPSTASH_REDIS_REST_URL;
  const token = process.env.UPSTASH_REDIS_REST_TOKEN;
  if (url || token || process.env.VERCEL) {
    if (!url || !token || new URL(url).protocol !== "https:") throw Error("Storage unavailable");
    const response = await fetch(url, {
      method: "POST", redirect: "error", signal: AbortSignal.timeout(4000),
      headers: {Authorization: "Bearer " + token, "Content-Type": "application/json"},
      body: JSON.stringify([increment ? "INCR" : "GET", key])
    });
    if (!response.ok) throw Error("Counter unavailable");
    const { result, error } = await response.json() as {result: unknown, error?: string};
    if (!increment && result === null && !error) return 0;
    if (error || !/^\d+$/.test(String(result)) || !Number.isSafeInteger(Number(result))) throw Error("Invalid count");
    return Number(result);
  }
  const { DatabaseSync } = await import("node:sqlite");
  const { mkdirSync } = await import("node:fs");
  const dir = process.env.STATS_DATA_DIR || ".stats-data";
  mkdirSync(dir, { recursive:true });
  const db = new DatabaseSync(dir + "/views.sqlite");
  try {
    db.exec("PRAGMA busy_timeout=2000; CREATE TABLE IF NOT EXISTS views (id TEXT PRIMARY KEY, hits INTEGER NOT NULL)");
    const sql = increment
      ? "INSERT INTO views VALUES (?,1) ON CONFLICT(id) DO UPDATE SET hits=hits+1 RETURNING hits"
      : "SELECT hits FROM views WHERE id=?";
    return Number(db.prepare(sql).get(key)?.hits ?? 0);
  } finally { db.close(); }
}
