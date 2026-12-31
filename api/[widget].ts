import {community} from "../lib/community.js";
import type { VercelRequest, VercelResponse } from "../utils/http.js";
import { beginCard } from "../utils/endpoint.js";
import { countViews } from "../lib/views.js";
import { fetchRepos, fetchUser } from "../lib/profile.js";
import { escapeXml, formatNumber } from "../utils/sanitize.js";

export const widgets = ["views","top-repos","activity","followers","stars","forks","quote","contact","contributors"];
const notes = [
  "Build the smallest thing you can test.",
  "Write the test you wish you had yesterday.",
  "Leave the next reader a shorter path.",
  "A clear name saves a comment.",
  "Start with one working example."
];
export default async function widget(req: VercelRequest, res: VercelResponse) {
  const name = new URL(req.url || "/", "http://localhost").pathname.split("/").pop()!;
  if (!widgets.includes(name)) return res.status(404).end();
  const head = req.method === "HEAD";
  if (head) req.method = "GET";
  if ((name==="contact" || name==="contributors") && req.method==="GET") return community(req,res,name,head);
  const ctx = beginCard(req,res);
  if (!ctx) return;
  const { theme:t, username, q, br } = ctx;
  const send = (width:number,height:number,body:string) => {
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${width} ${height}" role="img">
      <defs><linearGradient id="bg"><stop stop-color="${t.background}"/><stop offset="1" stop-color="${t.backgroundGradient?.[1] || t.background}"/></linearGradient></defs>
      <rect x=".5" y=".5" width="${width-1}" height="${height-1}" rx="${br}" fill="url(#bg)" stroke="${t.border}"/>
      <g font-family="system-ui,sans-serif">${body}</g></svg>`;
    res.status(200).end(head ? undefined : svg);
  };
  const text = (x:number,y:number,value:string,size=16,color=t.textColor,anchor="start") =>
    `<text x="${x}" y="${y}" font-size="${size}" font-weight="600" fill="${color}" text-anchor="${anchor}">${escapeXml(value)}</text>`;
  const badge = (label:string,value:string) => send(254,44,
    text(16,28,label,15)+text(238,28,value,16,t.accentColor,"end"));
  if (name==="views") {
    for(const h of ["Cache-Control","CDN-Cache-Control","Vercel-CDN-Cache-Control"]) res.setHeader(h,"no-store, max-age=0");
    try {
      const hits = await countViews(username,!head && q("preview")!=="1");
      return badge("Profile views",hits.toLocaleString("en-US"));
    } catch { return badge("Profile views","Unavailable"); }
  }
  if (name==="quote") {
    const index = Math.floor(Date.now()/86400000) % notes.length;
    return send(620,104,text(24,32,"DEV NOTE  /  "+(index+1),13,t.accentColor)+text(24,73,notes[index],21));
  }
  try {
    const user = await fetchUser(username);
    if (name==="followers") return badge("Followers",formatNumber(user.followers));
    const all = await fetchRepos(username);
    if (all.length < Math.min(user.public_repos,500)) return ctx.fail("Incomplete repository data. Try again later.");
    const repos = all.filter(r=>r.private===false && !r.fork);
    if (name==="stars" || name==="forks") {
      const total = repos.reduce((n,r)=>n+(name==="stars"?r.stargazers_count:r.forks_count),0);
      return badge((name==="stars"?"Stars":"Forks")+(user.public_repos>500?" (sample)":""),formatNumber(total));
    }
    const recent = name==="activity";
    const limit = Math.min(10, Math.max(1,parseInt(q("limit"),10)||5));
    const rows = repos.filter(r=>!recent || r.pushed_at).sort((a,b)=>recent
      ? b.pushed_at!.localeCompare(a.pushed_at!)
      : b.stargazers_count-a.stargazers_count || b.forks_count-a.forks_count || a.name.localeCompare(b.name)).slice(0,limit);
    let body = text(24,35,recent?"Recent activity":"Top repositories",22,t.titleColor)
      + text(656,35,"@"+username+(user.public_repos>500?" · sample":""),14,t.subTextColor,"end");
    const short = (str:string,n:number)=>str.length>n?str.slice(0,n-1)+"…":str;
    rows.forEach((r,i)=>{
      const y=78+i*44;
      body+=`<path d="M24 ${y-26}H656" stroke="${t.border}" opacity=".5"/>`
        +text(24,y,String(i+1).padStart(2,"0"),14,t.accentColor)
        +text(60,y,short(r.name,25),16)
        +text(409,y,short(r.language||"—",13),13,t.subTextColor)
        +text(656,y,recent?r.pushed_at!.slice(0,10):formatNumber(r.stargazers_count)+" ★   "+formatNumber(r.forks_count)+" forks",15,t.accentColor,"end");
    });
    if(!rows.length) body+=text(24,78,"No matching public repositories",16,t.subTextColor);
    send(680,60+44*Math.max(1,rows.length),body);
  } catch(error) { ctx.handleError(error); }
}
