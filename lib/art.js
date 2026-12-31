export function awards(data){
  const levels=[1,5,10,25,50,100,250,500,1000,2500,5000,10000]
  return [['Originals',data.originals],['Stars',data.stars],['Forks',data.forks],['Followers',data.followers]]
    .map(([title,value])=>({title,value,earned:levels.filter(v=>v<=value).at(-1)||0,next:levels.find(v=>v>value)||null}))
}

export function special(d,opts,{bg,fg,muted,a,b,text,box,cut,ruler}){
  const {type,animate}=opts
  const header=(title,side)=>text(36,39,'PBX   /   '+title,15,a,700)+text(764,39,side,16,muted,500,'end')
  const owner=cut('@'+d.login,30)
  if(type==='typing'){
    const count=Array.from(d.message).length
    const size=Math.min(46,1110/Math.max(count,1))
    const width=Math.min(693,count*size*.61+6)
    const style=animate?`<style>@media(prefers-reduced-motion:no-preference){
      .reveal{animation:write 5s steps(${count},end) infinite}
      .caret{animation:move 5s steps(${count},end) infinite,blink .8s steps(1) infinite}
      @keyframes write{0%{width:0}65%,100%{width:${width}px}}
      @keyframes move{0%{transform:translateX(-${width}px)}65%,100%{transform:translateX(0)}}
      @keyframes blink{50%{opacity:0}}
    }</style>`:''
    return header('TYPE',owner)+style+ruler(66)+
      `<clipPath id="line"><rect class="reveal" x="69" y="78" width="${width}" height="105"/></clipPath>
      <path d="M36 115l14 14-14 14" stroke="${a}" stroke-width="5" fill="none"/>
      <g clip-path="url(#line)" font-family="monospace">${text(70,129+size*.33,d.message,size,fg,700)
        .replace('<text ',`<text lengthAdjust="spacingAndGlyphs" textLength="${width-6}" `)}</g>
      <rect class="caret" x="${70+width}" y="${129-size*.54}" width="4" height="${size*1.12}" fill="${a}"/>`
  }
  if(type==='pinned'){
    let art=header('PINNED REPOSITORIES',owner)+ruler(60)
    if(!d.pinned.length) return art+text(36,171,'No public repositories pinned yet.',24,muted)
    d.pinned.forEach(({fullName,language},i)=>{
      const x=36+(i%2)*380,y=100+Math.floor(i/2)*79
      const [user,repo]=fullName.split('/')
      art+=`<path d="M${x} ${y-15}h16v19l-8-5-8 5Z" fill="${i%2?b:a}"/>`+
        text(x+29,y,cut(repo,21),20,fg,700)+text(x+29,y+24,cut(user,17)+'  ·  '+cut(language||'Repository',15),15,muted)
    })
    return art
  }
  if(type==='trophies'){
    let art=header('PROJECT MILESTONES',owner)+ruler(60)
    d.awards.forEach(({title,value,earned,next},i)=>{
      const x=127+i*182,c=earned?(i%2?b:a):muted
      art+=`<g transform="translate(${x} 125)">
        <path d="M-24 18l-12 44 29-12 7-21 7 21 29 12-12-44" fill="${c}" opacity=".42"/>
        <circle r="43" stroke="${c}" fill="${bg}" stroke-width="2"/>
        <circle r="36" stroke="${c}" fill="none" stroke-dasharray="2 4"/>
        <path d="M-17-17h34v10Q17 9 0 13Q-17 9-17-7ZM-3 10h6v9h9v4h-24v-4h9Z" fill="${c}"/>
        <path d="M-17-11h-9q0 16 15 16 M17-11h9q0 16-15 16" fill="none" stroke="${c}" stroke-width="3"/>
        </g>`+text(x,214,title,18,muted,500,'middle')+text(x,248,value,28,fg,700,'middle')+
        box(x-57,265,114,5,fg,.16)+box(x-57,265,114*(next?value/next:1),5,c)+
        text(x,292,next?'Next · '+next:'Top tier',14,c,600,'middle')
    })
    return art
  }
  if(type==='contributions'){
    let art=header('CONTRIBUTIONS',owner)+text(36,97,d.total.toLocaleString('en-US'),40,fg,700)+
      text(764,95,d.active+' active days  /  '+d.days.length+' days',19,muted,500,'end')
    const start=new Date(d.days[0].date).getUTCDay()
    let last=-5
    d.days.forEach(({date,count,level},i)=>{
      const col=Math.floor((i+start)/7),x=36+col*13.8,y=143+((i+start)%7)*14
      if(date.endsWith('-01') && col-last>=4 && col<51){
        art+=text(x,130,new Date(date).toLocaleString('en-US',{month:'short',timeZone:'UTC'}),14,muted)
        last=col
      }
      art+=`<rect x="${x.toFixed(1)}" y="${y}" width="11" height="11" rx="2.5" fill="${count?a:fg}" opacity="${[.09,.3,.52,.76,1][level]}"><title>${date} · ${count}</title></rect>`
    })
    art+=text(36,283,'Through '+d.through,16,muted)+text(548,283,'Less',15,muted)+text(764,283,'More',15,muted,500,'end')
    return art+[.09,.3,.52,.76,1].map((o,i)=>box(598+i*23,271,14,14,i?a:fg,o)).join('')
  }
  if(type==='streak'){
    const ratio=d.current/Math.max(d.longest,1)
    return header('STREAK',owner)+ruler(60)+
      `<circle cx="157" cy="187" r="88" fill="none" stroke="${fg}" opacity=".1" stroke-width="12"/>
      <circle cx="157" cy="187" r="88" fill="none" stroke="${a}" stroke-width="12" pathLength="100"
      stroke-dasharray="${ratio*100} 100" transform="rotate(-90 157 187)"/>`+
      text(157,197,d.current,52,fg,700,'middle')+text(157,225,'Current days',16,muted,500,'middle')+
      text(310,116,'Longest streak',20,muted)+text(763,116,d.longest+' days',25,b,700,'end')+
      text(310,171,'Active days',20,muted)+text(763,171,d.active,25,fg,700,'end')+
      text(310,226,'Contributions',20,muted)+text(763,226,d.total.toLocaleString('en-US'),25,fg,700,'end')+
      text(310,275,d.days.length+' days through '+d.through,16,muted)
  }
}

export function avatar(d,{text,a,b,fg,bg},animate){
  const image=d.photo?`<image x="46" y="77" width="92" height="92" clip-path="url(#face)" href="${d.photo}"/>`:
    text(92,135,d.login.slice(0,2).toUpperCase(),32,fg,700,'middle')
  return `<clipPath id="face"><circle cx="92" cy="123" r="46"/></clipPath>
    <circle cx="92" cy="123" r="53" stroke="${b}" stroke-width="3" opacity=".35" fill="${bg}"/>
    <circle class="halo" cx="92" cy="123" r="53" stroke="${a}" stroke-width="4" stroke-linecap="round"
      stroke-dasharray="106 18 23 19.5" fill="none"/>${image}`+
    (animate?'<style>@media(prefers-reduced-motion:no-preference){.halo{animation:spin 5s linear infinite}@keyframes spin{to{stroke-dashoffset:-333}}}</style>':'')
}
