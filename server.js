import { createServer } from 'node:http'
import { readFileSync } from 'node:fs'
import card from './api/card.js'

const page = readFileSync(new URL('./public/index.html', import.meta.url))
const palette=readFileSync(new URL('./public/themes.js',import.meta.url))
createServer((req, res) => {
  if (req.url.split('?')[0] === '/api/card') return card(req, res)
  if (req.url.split('?')[0] === '/themes.js') return res.writeHead(200,{'Content-Type':'text/javascript'}).end(palette)
  if (req.url.split('?')[0] !== '/') return res.writeHead(404).end()
  res.writeHead(200, {'Content-Type':'text/html; charset=utf-8'}).end(page)
}).listen(Number(process.env.PORT || 3000), '0.0.0.0')
