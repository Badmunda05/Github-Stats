
try { const mode=localStorage.getItem("appearance"); if(["light","dark"].includes(mode)) document.documentElement.dataset.mode=mode } catch {}


const root=document.documentElement
const system=matchMedia('(prefers-color-scheme: light)')
function paint(){
 const light=(root.dataset.mode || 'light')==='light'
 root.classList.toggle('lavender',light)
 document.querySelector('#appearance').setAttribute('aria-label',light?'Switch to dark mode':'Switch to light mode')
}
paint()
system.addEventListener('change',paint)
document.querySelector('#appearance').onclick=()=>{
 root.dataset.mode=root.classList.contains('lavender')?'dark':'light'
 try {localStorage.setItem('appearance',root.dataset.mode)}catch{}
 paint()
}


import {themes} from '/themes.js'
const hints={
  views:'Counts image requests, not unique visitors. Previews never increment the counter.',
  contributors:'Public contributors to the selected repository, not private collaborators or permissions.',
  contact:'Platform badges only. Use Advanced to add your public destination links.',
  showcase:'One card for profile, public stats, language mix, streak and public pins.',
  streak:'The current run can end yesterday. Longest run is measured within the calendar shown.',
  pinned:'Only public repositories pinned by the profile owner appear here.',
  contributions:'Daily contributions in the public GitHub calendar. Brighter cells show more activity.',
  trophies:'Pbx Studio milestones based on public counts. These are independent of GitHub achievements.',
  typing:'Use up to 52 characters. Text is visible in the image URL. Keep it public.',
  languages:'Counts original repositories by primary language.',
  activity:'Latest push dates for original repositories.',
  projects:'Original repositories ranked by stars.',
  repo:'Use the owner’s handle and the repository name separately.'
}
const el=id=>document.getElementById(id)
const incoming=new URLSearchParams(location.search).get('u')
if(incoming && /^[a-z0-9-]{1,39}$/i.test(incoming)) el('username').value=incoming
el('mode').onclick=()=>{el('mode').href='/?u='+encodeURIComponent(el('username').value.trim())}
let theme='aurora', timer, current, imageUrl, selectedFamily
const tell=s=>el('status').textContent=s
function reset(){
  clearTimeout(timer)
  current?.abort()
  el('project').hidden=!['repo','contributors'].includes(el('kind').value)
  el('contactbox').hidden=el('kind').value!=='contact'
  el('rivalbox').hidden=el('kind').value!=='vs'
  const kind=el('kind').value
  el('motion').hidden=false
  el('portrait').hidden=!['profile','showcase','banner','about'].includes(kind)
  el('words').hidden=kind!=='typing'
  el('message').placeholder='Hello, I’m @'+el('username').value.trim()
  el('help').textContent=hints[kind]||'Stars and forks count original public repositories.'
  el('copy').disabled=el('save').disabled=true
  el('json').removeAttribute('href')
  el('code').value=''
  el('preview').hidden=true
  tell('Loading public data…')
}
async function render(){
  reset()
  const username=el('username').value.trim(), type=el('kind').value
  const q=new URLSearchParams({username,theme,palette:'studio'})
  if(type==='vs')q.set('vs',el('rival').value.trim())
  if(['repo','contributors'].includes(type))q.set('repo',el('repo').value.trim())
  if(type==='contact'){q.set('style','glass');q.set('platform',el('platform').value)}
  if(type==='typing' && el('message').value.trim())q.set('text',el('message').value.trim())
  if(['profile','showcase','banner','about'].includes(type) && !el('avatar').checked)q.set('avatar','false')
  if(!el('animate').checked)q.set('animate','false')
  const api={projects:'top-repos',languages:'langstack',contributions:'contribution-act'}[type]||type
  const url=location.origin+'/api/'+api+'?'+q
  const request=current=new AbortController()
  try{
    const response=await fetch(url+(type==='views'?'&preview=1':''),{signal:request.signal})
    if(!response.ok){
      const body=await response.text()
      const parsed=new DOMParser().parseFromString(body,'image/svg+xml')
      throw Error(parsed.querySelector('text')?.textContent || 'Preview unavailable ('+response.status+')')
    }
    const blob=await response.blob()
    if(request.signal.aborted)return
    const image=el('preview')
    if(imageUrl)URL.revokeObjectURL(imageUrl)
    imageUrl=URL.createObjectURL(blob)
    image.src=imageUrl
    image.hidden=false
    el('code').value='![GitHub '+type+' for '+username+']('+url.replaceAll('(','%28').replaceAll(')','%29')+')'
    if(type!=='contact')el('json').href=url+'&format=json'+(type==='views'?'&preview=1':'')
    el('copy').disabled=el('save').disabled=false
    tell('Ready · @'+username+' / '+type)
  }catch(err){if(!request.signal.aborted)tell(err.message)}
}
function swatches(){
  const family=el('family').value
  el('colors').replaceChildren()
  const grouped=/^(hacker|cute_girl|game|op|glass)_/
  const signature=['aurora','galaxy','sakura','night_sakura','neon_dreams','neon_blue','neon_pink','neon_green','hacker_glass_matrix','hacker_glass_ice','hacker_glass_crimson','hacker_glass_violet','glass_moonlight','glass_rosewater','glass_ocean','glass_graphite']
  const entries=family==='signature'
    ?signature.filter(key=>themes[key]).map(key=>[key,themes[key]])
    :Object.entries(themes).filter(([key])=>family==='classic'?!key.includes('-')&&!grouped.test(key):key.startsWith(family.endsWith('_')?family:family+'-'))
  if(!entries.length){tell('No themes in this family');return}
  if(selectedFamily!==family || !entries.some(([key])=>key===theme))theme=entries[0][0]
  selectedFamily=family
  el('palette').textContent=theme.replaceAll('_',' ')
  for(const [key,[base,fg,,accent,second]] of entries){
    const b=document.createElement('button')
    b.type='button'; b.className='swatch'; b.title=key
    b.setAttribute('aria-label',key); b.setAttribute('aria-pressed',key===theme)
    const tile=document.createElement('span')
    tile.className='theme-tile';tile.style.cssText='--tile-bg:'+base+';--tile-fg:'+fg+';--tile-a:'+accent+';--tile-b:'+second
    const dot=document.createElement('i'), lines=document.createElement('i')
    tile.append(dot,lines)
    const name=document.createElement('span');name.className='theme-name';name.textContent=key.replaceAll('_',' ').replaceAll('-',' ')
    b.append(tile,name)
    b.onclick=()=>{
      document.querySelectorAll('.swatch').forEach(x=>x.setAttribute('aria-pressed',x===b))
      theme=key;el('palette').textContent=key.replaceAll('_',' ');render()
    }
    el('colors').append(b)
  }
}
swatches()
el('settings').oninput=e=>{
  if(e.target.id==='family')swatches()
  reset()
  timer=setTimeout(render,e.target.tagName==='SELECT'||e.target.type==='checkbox'?10:520)
}
el('settings').onsubmit=e=>{e.preventDefault();render()}
el('copy').onclick=async()=>{
  try{await navigator.clipboard.writeText(el('code').value);tell('Markdown copied.')}
  catch{el('code').select();tell('Copy the selected Markdown.')}
}
el('save').onclick=()=>{
  const a=document.createElement('a')
  a.href=el('preview').src;a.download='github-'+el('kind').value+'.svg';a.click()
}
render()

