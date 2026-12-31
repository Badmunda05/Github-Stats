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
