// Pbx Studio • Public GitHub data only. Cache the data independently of the artwork.
const cache = new Map()
const pending = new Map()
import {themes} from '../public/themes.js'
import {failure, publicData, portrait} from '../lib/public.js'
import {special, avatar, awards} from '../lib/art.js'
const kinds = ['profile','stats','languages','projects','repo','activity','banner','pinned','streak','contributions','trophies','typing']
export function options(url) {
  const q = new URL(url, 'http://localhost').searchParams
  const username = q.get('username') ?? 'Badmunda05'
  const type = q.get('type') ?? 'profile'
  const theme = q.get('theme') ?? 'jamun'
  const format = q.get('format') ?? 'svg'
  const repo = q.get('repo') ?? ''
  if (!/^[a-z0-9](?:[a-z0-9-]{0,37}[a-z0-9])?$/i.test(username) || username.includes('--'))
    throw failure(400,'Enter a valid GitHub username.')
  if (!kinds.includes(type) || !Object.hasOwn(themes,theme) || !['svg','json'].includes(format))
    throw failure(400,'Unknown card type, theme or format.')
  if (type === 'repo' && (!/^[\w.-]{1,100}$/.test(repo) || /^\.+$/.test(repo)))
    throw failure(400,'Enter a repository name without the owner.')
  const message=(q.get('text')??('Hello, I’m @'+username)).trim()
  if (type==='typing' && (!message || Array.from(message).length>52))
    throw failure(400,'Type a message of 1 to 52 characters.')
  return {username, type, theme, repo, format, message, showAvatar:q.get('avatar')!=='false', animate:q.get('animate') !== 'false'}
}

async function github(path) {
  const headers = {'User-Agent':'Pbx-Studio-Github-Stats', Accept:'application/vnd.github+json'}
  if (process.env.GH_STATS_TOKEN) headers.Authorization = 'Bearer ' + process.env.GH_STATS_TOKEN
  const r = await fetch('https://api.github.com' + path, {
    headers, redirect:'error', signal:AbortSignal.timeout(7000)
  })
  if (r.status === 404) throw failure(404,'Public profile or repository not found.')
  if ([403,429].includes(r.status)) throw failure(429,'GitHub request limit reached. Try again later.')
  if (!r.ok) throw failure(502,'GitHub could not return this profile.')
  return r.json()
}

function project(r) {
  if (r.private !== false || (r.visibility && r.visibility !== 'public'))
    throw failure(404,'Public repository not found.')
  return {name:r.name, stars:r.stargazers_count, forks:r.forks_count,
    language:r.language, pushed:r.pushed_at?.slice(0,10), description:r.description}
}

export async function collect({username, type, repo}) {
  if (['pinned','streak','contributions'].includes(type)) return publicData(username,type)
  if (type === 'repo') {
    const r = await github(`/repos/${username}/${repo}`)
    return {login:r.owner.login, project:project(r)}
  }
  const u = await github('/users/' + username)
  const list = []
  // Bound the number of upstream requests per cold lookup.
  for (let page=1; page<=5 && list.length<u.public_repos; page++) {
    const rows = await github(`/users/${username}/repos?type=owner&sort=pushed&per_page=100&page=${page}`)
    list.push(...rows)
    if (rows.length<100) break
  }
  const owned = [...new Map(list.filter(r=>!r.fork && r.private===false)
    .map(r=>[r.name, project(r)])).values()]
  const languages = new Map()
  for (const r of owned) if (r.language)
    languages.set(r.language, (languages.get(r.language) || 0) + 1)
  return {id:u.id,login:u.login, since:u.created_at.slice(0,4), bio:u.bio, followers:u.followers,
    following:u.following, publicRepos:u.public_repos, originals:owned.length,
    sampled:list.length, partial:list.length<u.public_repos,
    stars:owned.reduce((n,r)=>n+r.stars,0), forks:owned.reduce((n,r)=>n+r.forks,0),
    languages:[...languages].sort((a,b)=>b[1]-a[1]),
    recent:owned.filter(r=>r.pushed).sort((a,b)=>b.pushed.localeCompare(a.pushed)).slice(0,4),
    top:owned.sort((a,b)=>b.stars-a.stars || b.forks-a.forks).slice(0,4)}
}

async function lookup(opts) {
  if(opts.type==='typing') return {login:opts.username,message:opts.message}
  const source=opts.type==='pinned'?'pins:':['streak','contributions'].includes(opts.type)?'days:':'summary:'

  const key = source+(opts.username + (opts.type==='repo' ? '/'+opts.repo : '')).toLowerCase()
  const hit = cache.get(key)
  if (hit?.until>Date.now()) return hit.data
  if (pending.has(key)) return pending.get(key)
  if (pending.size>=12) throw failure(503,'Too many concurrent lookups. Try again soon.')
  const job = collect(opts).then(data=>{
    if (cache.size>=128) cache.delete(cache.keys().next().value)
    cache.set(key,{data,until:Date.now()+600000})
    return data
  }).finally(()=>pending.delete(key))
  pending.set(key, job)
  return job
}

const xml = s => String(s).replace(/[\u0000-\u001f\ufffe\uffff]/g,' ')
  .replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const cut = (s,n) => Array.from(s||'').length>n ? Array.from(s).slice(0,n-1).join('')+'…' : s
function excerpt(value) {
  const short = cut(value,38)
  if (!short.endsWith('…')) return short
  const words = short.slice(0,-1).replace(/\s+\S*$/, '').replace(/[ •|]+$/, '')
  return words.length >= 22 ? words + '…' : short
}
const number = new Intl.NumberFormat('en',{notation:'compact', maximumFractionDigits:1})
export function draw(d, opts) {
  const {theme,type,animate}=opts
  if(type==='trophies' && !d.awards) d={...d,awards:awards(d)}
  const [bg,fg,muted,a,b] = themes[theme]
  const text = (x,y,s,size=18,color=fg,w=500,align='start') =>
    `<text x="${x}" y="${y}" fill="${color}" font-size="${size}" font-weight="${w}" text-anchor="${align}">${xml(s)}</text>`
  const box = (x,y,width,h,color,opacity=1) =>
    `<rect x="${x}" y="${y}" width="${width}" height="${h}" rx="${h/2}" fill="${color}" opacity="${opacity}"/>`
  const ruler = y => box(36,y,728,1,fg,.16)
  const repo = d.project
  const name = repo ? repo.name : '@'+d.login
  const sub = repo ? '@'+d.login+'   /   '+(repo.language||'Public repository') :
    'MEMBER SINCE '+d.since+(d.partial?'   /   FIRST '+d.sampled+' REPOS':'')
  let art = text(36,39,'PBX   /   '+type.toUpperCase(),15,a,700)+text(764,39,sub,15,muted,600,'end')
  const lanes = ['projects','activity','languages'].includes(type)
  const helpers={bg,fg,muted,a,b,text,box,cut,ruler}
  const extra=special(d,opts,helpers)
  if(extra!==undefined) art=extra
  else if (lanes) {
    art+=text(36,92,cut(name,26),32,fg,700)+ruler(111)
    const rows = type==='languages' ? d.languages.map(([l,n])=>[l,n,n+(n===1?' repo':' repos')]) :
      (type==='projects'?d.top:d.recent).map(r=>[r.name,r.stars,type==='projects'?number.format(r.stars)+' stars':r.pushed])
    art+=text(764,91,({projects:'Most starred',activity:'Latest push',languages:'Primary language'})[type],18,muted,500,'end')
    if (!rows.length) art+=text(36,200,'No matching public repositories yet.',22,muted)
    rows.slice(0,4).forEach(([label,n,value],i)=>{
      const y=149+i*40
      art+=text(36,y,cut(label,23),18,fg,600)+text(764,y,value,18,muted,500,'end')
      if (type==='activity') art+=text(345,y,d.recent[i].language||'—',17,a)
      else art+=box(345,y-12,260,9,fg,.12)+box(345,y-12,260*n/Math.max(1,rows[0][1]),9,i%2?b:a)
    })
  } else {
    // A layered contour print derived from the handle, independent of the statistics.
    const seed = [...name].reduce((v,c)=>(v*31+c.charCodeAt(0))%997,0)
    let waves=''
    for(let i=0;i<25;i++) {
      const y=73+i*4
      const shift=Math.round(17*Math.sin(i/6+seed))
      waves+=`<path d="M458 ${y+18} C525 ${y+shift} 539 ${y+85} 610 ${y+shift} S712 ${y-62+shift} 810 ${y+8}" fill="none" stroke="url(#tone)" stroke-width="1.8" opacity="${.36+i*.025}"/>`
    }
    art+=`<g class="waves">${waves}</g>`
    const face=type==='profile' && opts.showAvatar!==false
    if(face) art+=avatar(d,helpers,animate)
    const x=face?166:36
    const title=cut(name,face?16:19)
    art+=text(x,114,title,Math.min(face?34:42,Math.floor((face?362:535)/title.length)),fg,700)
    const caption=repo ? repo.description : d.bio
    art+=text(x,150,face?cut(caption||sub,26):excerpt(caption||sub),face?16:18,muted)
    const metrics = repo ? [['Stars',repo.stars],['Forks',repo.forks],['Last push',repo.pushed||'—']] :
      type==='stats' ? [['Original repos',d.originals],['Stars',d.stars],['Forks',d.forks],['Languages',d.languages.length]] :
      [['Public repos',d.publicRepos],['Followers',d.followers],['Stars',d.stars],['Forks',d.forks]]
    if(type!=='banner') {
      art+=ruler(211)
      metrics.forEach(([label,v],i)=>{
        const x=36+Math.floor(i*728/metrics.length)
        art+=text(x,257,typeof v==='number'?number.format(v):v,30,i===0?a:fg,700)+text(x,285,label,17,muted)
      })
    }
  }
  const h=['banner','typing'].includes(type)?210:316
  return `<svg xmlns="http://www.w3.org/2000/svg" width="800" height="${h}" viewBox="0 0 800 ${h}" role="img" font-family="Arial, sans-serif">
  <title>${xml(name)} · GitHub ${type}</title>
  <defs><linearGradient id="tone"><stop stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient>
  <clipPath id="edge"><rect width="800" height="${h}" rx="24"/></clipPath></defs>
  ${animate?'<style>@media(prefers-reduced-motion:no-preference){.waves{animation:flow 6s ease-in-out infinite alternate}@keyframes flow{to{transform:translateY(-9px)}}}</style>':''}
  <g clip-path="url(#edge)"><rect width="800" height="${h}" fill="${bg}"/>${art}</g></svg>`
}

export default async function card(req,res) {
  res.setHeader('X-Content-Type-Options','nosniff')
  res.setHeader('Access-Control-Allow-Origin','*')
  try {
    if (!['GET','HEAD'].includes(req.method)) throw failure(405,'Use GET or HEAD.')
    const opts=options(req.url)
    let data=await lookup(opts)
    if(opts.type==='trophies') data={...data,awards:awards(data)}
    if(opts.type==='profile' && opts.showAvatar && opts.format==='svg' && data.id){
      const key='avatar:'+data.id
      let entry=cache.get(key)
      if(!entry || entry.until<=Date.now()){
        const photo=await portrait(data.id)
        entry={data:photo,until:Date.now()+(photo?600000:30000)}
        if(cache.size>=128) cache.delete(cache.keys().next().value)
        cache.set(key,entry)
      }
      data={...data,photo:entry.data}
    }
    const json=opts.format==='json'
    const body=json?JSON.stringify(data):draw(data,opts)
    res.setHeader('Content-Type',json?'application/json; charset=utf-8':'image/svg+xml; charset=utf-8')
    res.setHeader('Cache-Control','public, max-age=300, s-maxage=600')
    res.end(req.method==='HEAD'?undefined:body)
  } catch(e) {
    res.writeHead(e.status||502,{'Content-Type':'application/json','Cache-Control':'no-store'})
    res.end(JSON.stringify({error:e.status?e.message:'GitHub is unavailable. Try again later.'}))
  }
}
