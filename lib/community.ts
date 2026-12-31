import { escapeXml, sanitizeUsername } from "../utils/sanitize.js";
import type { VercelRequest, VercelResponse } from "../utils/http.js";

const badges = new Map([
  ["telegram", ["#111216", '<circle cx="12" cy="12" r="11" fill="#27afe8"/><path d="M4 12l15-6-3 13-5-4 5-6-7 5z"/>']],
  ["gmail", ["#d6372a", '<path d="M2 20V4l10 8L22 4v16h-4v-8l-6 5-6-5v8z"/>']],
  ["youtube", ["#007fa8", '<rect x="1" y="5" width="22" height="15" rx="4"/><path fill="#007fa8" d="M10 8l7 4-7 4z"/>']],
  ["twitter", ["#111216", '<path d="M3 2h5l13 20h-5zM20 2h2L4 22H2z"/>']],
  ["facebook", ["#0866df", '<path d="M14 23v-9h4l1-4h-5V7q0-2 3-2h2V1h-4q-6 0-6 6v3H6v4h3v9z"/>']],
  ["instagram", ["#c72868", '<g fill="none" stroke="white" stroke-width="2"><rect x="2" y="2" width="20" height="20" rx="6"/><circle cx="12" cy="12" r="5"/></g><circle cx="18" cy="6" r="1.3"/>']]
]);
function svg(w:number,h:number,title:string,body:string) {
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}" role="img" font-family="Arial,sans-serif" fill="white"><title>${escapeXml(title)}</title>${body}</svg>`;
}
function contact(input:string) {
  const keys = input ? [...new Set(input.toLowerCase().split(","))] : [...badges.keys()];
  if(keys.some(k=>!badges.has(k))) return null;
  const body=keys.map((k,i)=>{
    const [color,icon]=badges.get(k)!;
    return `<g transform="translate(${i%3*158} ${Math.floor(i/3)*46})"><rect width="152" height="40" rx="4" fill="${color}"/><g transform="translate(11 9) scale(.9)">${icon}</g><text x="91" y="25" text-anchor="middle" font-weight="bold" letter-spacing="1.6" font-size="13">${k.toUpperCase()}</text></g>`;
  }).join("");
  return svg(Math.min(3,keys.length)*158-6,Math.ceil(keys.length/3)*46-6,keys.join(", "),body);
}

interface Person {login:string; id:number}
async function avatar({id,login}:Person,i:number) {
  const label=escapeXml(login);
  let face=`<text x="24" y="31" font-size="19" text-anchor="middle">${label.slice(0,1).toUpperCase()}</text>`;
  try {
    const res=await fetch(`https://avatars.githubusercontent.com/u/${id}?s=80`,{signal:AbortSignal.timeout(3500),redirect:"error"});
    const mime=res.headers.get("content-type")?.split(";")[0];
    if(res.ok && mime && ["image/png","image/jpeg","image/webp"].includes(mime) && res.body){
      const chunks:Buffer[]=[];
      let size=0;
      const reader=res.body.getReader();
      for (;;) {
        const {done,value}=await reader.read();
        if(done) break;
        size+=value.length;
        if(size>65536){await reader.cancel();return faceGroup();}
        chunks.push(Buffer.from(value));
      }
      if(size) face=`<image width="48" height="48" clip-path="url(#round)" href="data:${mime};base64,${Buffer.concat(chunks).toString("base64")}"/>`;
    }
  } catch { /* Keep initials when an avatar is unavailable. */ }
  function faceGroup(){
    return `<g transform="translate(${i%12*52} ${Math.floor(i/12)*52})"><title>${label}</title><circle cx="24" cy="24" r="24" fill="${["#5353bc","#157579","#a23d60"][i%3]}"/>${face}</g>`;
  }
  return faceGroup();
}

export async function community(req:VercelRequest,res:VercelResponse,name:string,head:boolean) {
  const param=(k:string)=>String(req.query[k]??"").trim();
  res.setHeader("Content-Type","image/svg+xml; charset=utf-8");
  res.setHeader("X-Content-Type-Options","nosniff");
  res.setHeader("Access-Control-Allow-Origin","*");
  const send=(body:string,code=200)=>{
    res.setHeader("Cache-Control",code===200?"public, max-age=600, s-maxage=1800":"no-store");
    res.status(code).end(head?undefined:body);
  };
  const notice=(text:string,code:number)=>send(svg(380,48,text,`<rect width="380" height="48" rx="12" fill="#383849"/><text x="16" y="30" font-size="15">${text}</text>`),code);
  if(name==="contact"){
    const body=contact(param("platform"));
    return body?send(body):notice("Unknown contact platform",400);
  }
  const parts=param("repo").split("/");
  const repo=parts.pop()!;
  let owner;
  try {owner=sanitizeUsername(parts.length?parts[0]:param("username"))} catch {return notice("Enter owner/repository",400)}
  if(parts.length>1 || !/^[\w.-]{1,100}$/.test(repo) || /^\.+$/.test(repo))return notice("Enter owner/repository",400);
  const limit=Math.min(24,Math.max(1,parseInt(param("limit"))||12));
  // Only request public contributor data. Never forward a token to avatar hosts.
  try {
    const response=await fetch(`https://api.github.com/repos/${owner}/${repo}/contributors?per_page=${limit}`,{
      headers:{"User-Agent":"Github-Stats","Accept":"application/vnd.github+json"},redirect:"error",signal:AbortSignal.timeout(6000)
    });
    if(response.status===404)return notice("Public repository not found",404);
    if(response.status===204)return notice("No contributors yet",200);
    if(!response.ok)return notice("GitHub unavailable or rate limited",503);
    const list=(await response.json() as Person[]).slice(0,limit).filter(p=>Number.isSafeInteger(p.id)&&p.id>0&&typeof p.login==="string"&&/^[a-z0-9][a-z0-9-]*(\[bot\])?$/i.test(p.login));
    if(!list.length)return notice("No contributors yet",200);
    const faces=await Promise.all(list.map(avatar));
    return send(svg(Math.min(12,list.length)*52-4,Math.ceil(list.length/12)*52-4,owner+"/"+repo+" contributors",
      '<defs><clipPath id="round"><circle cx="24" cy="24" r="24"/></clipPath></defs>'+faces.join("")));
  } catch {return notice("GitHub unavailable. Try again later.",503)}
}
