import test from 'node:test'
import assert from 'node:assert/strict'
import card, {options, collect, draw} from './api/card.js'

const user={login:'octo-demo',created_at:'2021-01-01',followers:83,following:12,
  public_repos:3,bio:'Tools for <artists> & builders'}
const repo={name:'brush',owner:user,private:false,language:'Rust',fork:false,
  stargazers_count:12,forks_count:5,pushed_at:'2026-09-05'}
const repos=[repo,{...repo,name:'paper',language:'Swift',stargazers_count:3},
  {...repo,name:'upstream',fork:true,stargazers_count:999}]
let calls=0
global.fetch=async url=>{
  calls++
  if (url.includes('missing')) return new Response(null,{status:404})
  if (url.includes('limited')) return new Response(null,{status:403})
  if (url.includes('hidden')) return Response.json({...repo,private:true})
  return Response.json(url.includes('/repos?')?repos:url.includes('/repos/')?repo:user)
}
const request=async url=>{
  const res={setHeader(k,v){this[k]=v},writeHead(status){this.status=status},end(body){this.body=body}}
  await card({method:'GET',url},res)
  return res
}

test('default and unsafe input',()=>{
  assert.equal(options('/').username,'Badmunda05')
  for(const q of ['username=../x','username=a--b','theme=constructor','type=repo&repo=..','type=repo&repo=A/B','format=html'])
    assert.throws(()=>options('/?'+q),{status:400})
})
test('exclude forks from totals and primary language counts',async()=>{
  const data=await collect(options('/'))
  assert.deepEqual([data.originals,data.stars,data.forks],[2,15,10])
  assert.deepEqual(data.languages,[['Rust',1],['Swift',1]])
})
test('all themes and layouts, no XML injection',async()=>{
  for(const type of ['profile','stats','projects','languages','activity','banner','repo']){
    for(const theme of ['tide','ember','iris','paper','ink']){
      const opts=options(`/?type=${type}&theme=${theme}&repo=brush&animate=false`)
      const svg=draw(await collect(opts),opts)
      assert.match(svg,/^<svg/)
      assert.doesNotMatch(svg,/undefined|NaN|<artists>|@keyframes/)
    }
  }
})
test('JSON and SVG share a single cached profile',async()=>{
  calls=0
  const [svg,json]=await Promise.all([request('/'),request('/?format=json')])
  assert.equal(calls,2)
  assert.match(svg.body,/&lt;artists&gt; &amp;/)
  assert.equal(JSON.parse(json.body).stars,15)
})
test('private repositories and upstream failures',async()=>{
  assert.equal((await request('/?type=repo&repo=hidden')).status,404)
  assert.equal((await request('/?username=missing')).status,404)
  assert.equal((await request('/?username=limited')).status,429)
})
test('empty profile renders and longer lists are labelled',async()=>{
  const opts=options('/?type=languages')
  const real=global.fetch
  try {
    global.fetch=async()=>Response.json({...user,public_repos:0})
    assert.match(draw(await collect(opts),opts),/No matching/)
    const page=Array.from({length:100},(_,i)=>({...repo,name:'r'+i}))
    global.fetch=async url=>Response.json(url.includes('repos?')?page:{...user,public_repos:600})
    assert.equal((await collect(opts)).partial,true)
  } finally { global.fetch=real }
})

import {themes} from './public/themes.js'
import {calendar, pins, portrait} from './lib/public.js'
import {awards} from './lib/art.js'

function sample(counts){
  return counts.map((n,i)=>`<td id="d${i}" data-date="2026-01-0${i+1}" data-level="${n?2:0}"></td>
    <tool-tip for="d${i}">${n||'No'} contribution${n===1?'':'s'} on Jan.</tool-tip>`).reverse().join('')
}
test('calendar order, count separators, grace for today and broken data',()=>{
  const d=calendar(sample([2,'1,000',1,0,1,0]))
  assert.deepEqual([d.total,d.current,d.longest,d.active,d.through],[1004,1,3,4,'2026-01-06'])
  assert.equal(calendar(sample([1,1,0,0])).current,0)
  assert.equal(calendar(sample([0])).longest,0)
  assert.throws(()=>calendar(sample([1,0]).replace('01-02','01-03')))
  assert.throws(()=>calendar('<html></html>'))
})
test('popular repositories never substitute for pins',()=>{
  const body='<div class="pinned-item-list-item-content"><a href="/some-user/test.app"><span class="repo">test.app</span></a></li>'
  assert.deepEqual(pins('<h2>Popular repositories</h2>'+body),[])
  assert.equal(pins('<h2>Pinned</h2>'+body)[0].fullName,'some-user/test.app')
  assert.throws(()=>pins('sign in'))
})
test('milestones include the reached tier and the next target',()=>{
  assert.deepEqual(awards({originals:10})[0],{title:'Originals',value:10,earned:10,next:25})
  assert.equal(awards({stars:0})[1].earned,0)
})
test('typing handles markup and cannot leak a cached phrase',async()=>{
  const a=await request('/?type=typing&text=%3Cscript%3E%26')
  assert.match(a.body,/&lt;script&gt;&amp;/)
  assert.match(a.body,/@keyframes write/)
  assert.doesNotMatch((await request('/?type=typing&text=second&animate=false')).body,/script|@keyframes/)
  assert.throws(()=>options('/?type=typing&text='+'a'.repeat(53)))
})
test('avatar accepts only numeric IDs and rejects active content',async()=>{
  const real=global.fetch
  try{
    global.fetch=async url=>{
      assert.equal(url,'https://avatars.githubusercontent.com/u/42?s=192&v=4')
      return new Response('abc',{headers:{'Content-Type':'image/svg+xml'}})
    }
    assert.equal(await portrait('https://example.org'),null)
    assert.equal(await portrait(42),null)
    global.fetch=async()=>new Response('abc',{headers:{'Content-Type':'image/png'}})
    assert.equal(await portrait(42),'data:image/png;base64,YWJj')
    global.fetch=real
    const data=await collect(options('/'))
    assert.match(draw(data,options('/')),/class="halo"/)
    assert.doesNotMatch(draw(data,options('/?avatar=false')),/class="halo"/)
  }finally{global.fetch=real}
})
test('79 palettes across 12 card types',async()=>{
  assert.equal(Object.keys(themes).length,79)
  const base=await collect(options('/'))
  const data={...base,...calendar(sample([0,2,1])),pinned:[{fullName:'me/project'}],message:'hello'}
  const types='profile stats languages projects activity repo banner typing trophies pinned contributions streak'.split(' ')
  for(const theme of Object.keys(themes)) for(const type of types){
    const opts=options(`/?theme=${theme}&type=${type}&repo=brush&animate=false`)
    const svg=draw(type==='repo'?{login:'demo',project:base.top[0]}:data,opts)
    assert.match(svg,/<\/svg>$/)
    assert.doesNotMatch(svg,/undefined|NaN|@keyframes|<script/)
  }
})
