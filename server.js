import {createServer} from 'node:http'
import {readFileSync} from 'node:fs'
import card from './api/card.js'

const assets = new Map()
for (const [file,mime] of Object.entries({
  'index.html':'text/html', 'studio.html':'text/html', 'themes.js':'text/javascript',
  'terminal.css':'text/css', 'ios.css':'text/css', 'phantom.svg':'image/svg+xml'
})) {
  assets.set('/'+file,[mime,readFileSync(new URL('./public/'+file,import.meta.url))])
}
const handlers = new Map()
const {default:widget,widgets}=await import("./dist/api/[widget].js")
for(const name of widgets) handlers.set("/api/"+name,widget)
for (const name of ['about','banner','contribution-act','langstack','pinned','profile','repo','stats','streak','themes','trophies','typing']) {
  handlers.set('/api/'+name,(await import('./dist/api/'+name+'.js')).default)
}
for (const alias of ['contributions','contrib','contrib-act']) {
  handlers.set('/api/'+alias,handlers.get('/api/contribution-act'))
}
createServer(async (req,res)=>{
  try {
    res.setHeader('X-Content-Type-Options','nosniff')
    res.setHeader('Referrer-Policy','no-referrer')
    const {pathname,searchParams}=new URL(req.url,'http://localhost')
    if (pathname==='/api/card') return await card(req,res)
    if (handlers.has(pathname)) {
      req.query=Object.fromEntries(searchParams)
      res.status=code=>{res.statusCode=code;return res}
      res.send=body=>res.end(body)
      return await handlers.get(pathname)(req,res)
    }
    const asset=assets.get(pathname==='/'?'/index.html':pathname)
    if (!asset) return res.writeHead(404).end()
    res.writeHead(200,{'Content-Type':asset[0]+'; charset=utf-8'}).end(asset[1])
  } catch {
    if (!res.headersSent) res.writeHead(500)
    res.end()
  }
}).listen(Number(process.env.PORT||3000),'0.0.0.0')
