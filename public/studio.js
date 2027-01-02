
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
let theme='jamun', timer, current
const tell=s=>el('status').textContent=s
function reset(){
  clearTimeout(timer)
  current?.abort()
  el('project').hidden=el('kind').value!=='repo'
  el('rivalbox').hidden=el('kind').value!=='vs'
  const kind=el('kind').value
  el('motion').hidden=!['profile','banner','stats','repo','typing'].includes(kind)
  el('portrait').hidden=kind!=='profile'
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
  const q=new URLSearchParams({username,theme})
  if(type==='vs')q.set('vs',el('rival').value.trim())
  if(type==='repo')q.set('repo',el('repo').value.trim())
  if(type==='typing' && el('message').value.trim())q.set('text',el('message').value.trim())
  if(type==='profile' && !el('avatar').checked)q.set('avatar','false')
  if(!el('animate').checked)q.set('animate','false')
  const api={projects:'top-repos',languages:'langstack',contributions:'contribution-act'}[type]||type
  const url=location.origin+'/api/'+api+'?'+q
  const request=current=new AbortController()
  try{
    const response=await fetch(url,{signal:request.signal})
    if(!response.ok)throw Error((await response.json()).error)
    const blob=await response.blob()
    if(request.signal.aborted)return
    const image=el('preview')
    URL.revokeObjectURL(image.src)
    image.src=URL.createObjectURL(blob)
    image.hidden=false
    el('code').value='![GitHub '+type+' for '+username+']('+url.replaceAll('(','%28').replaceAll(')','%29')+')'
    el('json').href=url+'&format=json'
    el('copy').disabled=el('save').disabled=false
    tell('Ready · @'+username+' / '+type)
  }catch(err){if(!request.signal.aborted)tell(err.message)}
}
function swatches(){
  const family=el('family').value
  el('colors').replaceChildren()
  const grouped=/^(hacker|cute_girl|game|op)_/
  const entries=Object.entries(themes).filter(([key])=>family==='classic'?!key.includes('-')&&!grouped.test(key):key.startsWith(family.endsWith('_')?family:family+'-'))
  theme=entries[0][0]
  el('palette').textContent=theme
  for(const [key,[base,,,accent,second]] of entries){
    const b=document.createElement('button')
    b.type='button'; b.className='swatch'; b.title=key
    b.setAttribute('aria-label',key); b.setAttribute('aria-pressed',key===theme)
    b.style.background='linear-gradient(135deg,'+base+' 48%,'+accent+' 48% 76%,'+second+' 76%)'
    b.onclick=()=>{
      document.querySelectorAll('.swatch').forEach(x=>x.setAttribute('aria-pressed',x===b))
      el('palette').textContent=theme=key; render()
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
