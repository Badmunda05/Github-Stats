// Only anonymous public HTML is requested here. Never forward API credentials.
export const failure = (status,message)=>Object.assign(new Error(message),{status})
async function page(path) {
  const r=await fetch('https://github.com/'+path,{
    headers:{'User-Agent':'Pbx-Studio-Github-Stats','Accept-Language':'en-US'},
    redirect:'error',signal:AbortSignal.timeout(9500)
  })
  if(r.status===404) throw failure(404,'GitHub profile not found.')
  if(r.status===429) throw failure(429,'GitHub is busy. Try again later.')
  if(!r.ok) throw failure(502,'Public profile unavailable.')
  return r.text()
}

export function calendar(html) {
  const tips=new Map()
  for(const [,attrs,num] of html.matchAll(/<tool-tip\b([^>]*)>\s*(No|[\d,]+) contributions?\b/gi)){
    const id=attrs.match(/\bfor="([^"]+)"/)?.[1]
    if(id) tips.set(id,num.toLowerCase()==='no'?0:Number(num.replaceAll(',','')))
  }
  const dates=new Map()
  for(const [tag] of html.matchAll(/<td\b[^>]*data-date="[^"]+"[^>]*>/g)){
    const date=tag.match(/data-date="(\d{4}-\d\d-\d\d)"/)?.[1]
    const count=tips.get(tag.match(/\bid="([^"]+)"/)?.[1])
    if(!date || !Number.isSafeInteger(count)) throw failure(502,'Unreadable GitHub calendar.')
    dates.set(date,{date,count,level:Number(tag.match(/data-level="([0-4])"/)?.[1]??(count?1:0))})
  }
  const days=[...dates.values()].sort((a,b)=>a.date.localeCompare(b.date)).slice(-365)
  if(!days.length) throw failure(502,'No public contribution calendar available.')
  let longest=0,run=0,total=0,active=0,yesterday=0
  for(const [i,day] of days.entries()){
    if(i && Date.parse(day.date)-Date.parse(days[i-1].date)!==86400000)
      throw failure(502,'Incomplete contribution calendar.')
    yesterday=run
    run=day.count?run+1:0
    longest=Math.max(longest,run)
    total+=day.count
    if(day.count) active++
  }
  return {days,total,active,longest,current:run||yesterday,through:days.at(-1).date}
}

export function pins(html){
  if(/<h2\b[^>]*>\s*Popular repositories\b/i.test(html)) return []
  if(!/<h2\b[^>]*>\s*Pinned\b/i.test(html)) throw failure(502,'Pinned section unavailable.')
  const items=[]
  for(const block of html.split('pinned-item-list-item-content').slice(1,7)){
    const body=block.split('</li>')[0]
    const fullName=body.match(/<a\b[^>]*href="\/([\w-]+\/[\w.-]+)"[^>]*>[^<]*(?:<span[^>]*>[^<]*<\/span>\s*\/?\s*)*<span class="repo"/)?.[1]
    if(fullName) items.push({fullName,language:body.match(/itemprop="programmingLanguage">([^<]+)/)?.[1]||null})
  }
  if(!items.length && html.includes('class="repo"')) throw failure(502,'Unreadable pinned repositories.')
  return items
}

export async function publicData(login,source) {
  if(source==='pinned') return {login,pinned:pins(await page(login))}
  return {login,...calendar(await page('users/'+login+'/contributions'))}
}

// The URL is derived from GitHub's numeric user id. Never fetch a supplied URL.
export async function portrait(id) {
  if(!Number.isSafeInteger(id)||id<1) return null
  try {
    const r=await fetch('https://avatars.githubusercontent.com/u/'+id+'?s=192&v=4',
      {redirect:'error',signal:AbortSignal.timeout(5000)})
    const mime=r.headers.get('content-type')?.split(';')[0]
    if(!r.ok||!['image/png','image/jpeg','image/webp'].includes(mime)) return null
    const chunks=[]
    let size=0
    for await(const chunk of r.body){
      size+=chunk.length
      if(size>262144) return null
      chunks.push(chunk)
    }
    return 'data:'+mime+';base64,'+Buffer.concat(chunks).toString('base64')
  } catch { return null }
}
