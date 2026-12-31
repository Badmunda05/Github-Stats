import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {THEME_NAMES,getTheme} from './dist/themes/index.js'
import typing from './dist/api/typing.js'

const editor=readFileSync('public/index.html','utf8')
test('each Advanced theme appears once and resolves',()=>{
  const {cats,colors}=JSON.parse(editor.match(/const DATA = (.*);/)[1])
  assert.deepEqual(Object.values(cats).flat().sort(),[...THEME_NAMES].sort())
  assert.deepEqual(Object.keys(colors).sort(),[...THEME_NAMES].sort())
  assert.equal(getTheme('jamun').accentColor,'#d39bff')
  assert.equal(getTheme('phantom').accentColor,'#a3ff12')
  assert.deepEqual(getTheme('constructor'),getTheme('dark'))
})
function response(){
  return {setHeader(){},status(code){this.code=code;return this},send(body){this.body=body},end(){}}
}
test('all 18 Advanced handlers handle preflight locally',async()=>{
  const names=[...editor.matchAll(/path: "([a-z-]+)"/g)].map(m=>m[1])
  assert.equal(names.length,18)
  for(const name of names){
    const res=response()
    const handler=widgets.includes(name)?widget:(await import('./dist/api/'+name+'.js')).default
    await handler({url:'/api/'+name,method:'OPTIONS',query:{}},res)
    assert.equal(res.code,204,name)
  }
})
test('typing SVG escapes text',async()=>{
  const res=response()
  await typing({method:'GET',query:{text:'<script>hello</script>'}},res)
  assert.equal(res.code,200)
  assert.match(res.body,/<svg/)
  assert.doesNotMatch(res.body,/<script>/)
})

import widget,{widgets} from './dist/api/[widget].js'
import {mkdtempSync,rmSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
async function renderWidget(name,query={},method='GET'){
  const res=response()
  res.end=body=>{res.body=body}
  await widget({url:'/api/'+name,method,query:{username:'Test-one',...query}},res)
  return res.body
}
test('counter excludes editor and HEAD and persists across case changes',async t=>{
  const dir=mkdtempSync(join(tmpdir(),'badge-'))
  const env=process.env
  process.env={STATS_DATA_DIR:dir}
  t.after(()=>{process.env=env;rmSync(dir,{recursive:true,force:true})})
  assert.match(await renderWidget('views',{preview:'1'}),/>0</)
  await renderWidget('views',{},'HEAD')
  assert.match(await renderWidget('views'),/>1</)
  assert.match(await renderWidget('views',{username:'TEST-ONE'}),/>2</)
  assert.match(await renderWidget('views',{preview:'1'}),/>2</)
  assert.match(await renderWidget('views',{username:'Other',preview:'1'}),/>0</)
  process.env.VERCEL='1'
  assert.match(await renderWidget('views'),/Unavailable/)
  process.env.UPSTASH_REDIS_REST_URL='https://example.invalid'
  process.env.UPSTASH_REDIS_REST_TOKEN='test'
  const calls=[]
  t.mock.method(globalThis,'fetch',async(_,opts)=>{
    calls.push(JSON.parse(opts.body)[0])
    return Response.json({result:17})
  })
  assert.match(await renderWidget('views'),/>17</)
  await renderWidget('views',{preview:'1'})
  assert.deepEqual(calls,['INCR','GET'])
})
test('public original repositories rank by stars or last push, with totals',async t=>{
  const repo={name:'latest',private:false,fork:false,stargazers_count:1,forks_count:2,pushed_at:'2026-11-01'}
  const rows=[repo,{...repo,name:'popular',stargazers_count:9,pushed_at:'2026-01-01'},
    {...repo,name:'hidden',private:true},{...repo,name:'copy',fork:true}]
  t.mock.method(globalThis,'fetch',async url=>Response.json(String(url).includes('/repos?')?rows:{login:'Test-one',followers:30,public_repos:3}))
  const top=await renderWidget('top-repos',{limit:'1'})
  assert.match(top,/popular/)
  assert.doesNotMatch(top,/latest|hidden|copy/)
  assert.match(await renderWidget('activity',{limit:'1'}),/latest/)
  assert.match(await renderWidget('stars'),/>10</)
  assert.match(await renderWidget('forks'),/>4</)
  assert.match(await renderWidget('followers'),/>30</)
  assert.match(await renderWidget('quote'),/DEV NOTE/)
})
