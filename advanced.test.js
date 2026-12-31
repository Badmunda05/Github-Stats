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
test('all 11 Advanced handlers handle preflight locally',async()=>{
  const names=[...editor.matchAll(/path: "([a-z-]+)"/g)].map(m=>m[1])
  assert.equal(names.length,11)
  for(const name of names){
    const res=response()
    await (await import('./dist/api/'+name+'.js')).default({method:'OPTIONS',query:{}},res)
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
