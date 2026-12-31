export const themes = {
  jamun: ['#180d29','#faf4ff','#cbb8e6','#d39bff','#9385ff'],
  phantom: ['#070c09','#f6fff7','#a1baab','#a3ff12','#37fda0'],
  tide: ['#091e24','#e6fff6','#a4c3c6','#58f1bd','#77adff'],
  ember: ['#28191c','#fff3da','#d7bbae','#ffaf56','#ff6379'],
  iris: ['#191735','#f6f4ff','#b3afd4','#c8a0ff','#62dcec'],
  paper: ['#fffaf0','#182940','#4f6378','#007665','#ba4a27'],
  ink: ['#111317','#fafafa','#abb2bc','#e9fa70','#93a4ff']
}

// Each family pairs a background, text and muted ink with twelve accent duos.
const bases = {
  abyss:['#041b30','#f6fbff','#adcbdf'],
  plum:['#28152f','#fff2fb','#dcbddb'],
  pine:['#0e271e','#fafdeb','#b5cfc1'],
  basalt:['#191925','#f9f9ff','#c1c2da'],
  linen:['#fff7eb','#251811','#725848'],
  fog:['#eff6ff','#101e37','#465b72']
}
const duos = {
  jade:['#46e9ad','#b4ef65','#007258','#456900'],
  sky:['#68ccff','#81f7ee','#04549a','#007875'],
  marigold:['#ffd460','#ff9669','#955000','#a23000'],
  rose:['#ff91b5','#ffe6b3','#a91f56','#944e13'],
  violet:['#c5a2ff','#76c5ff','#6b38b6','#155f9d'],
  lemon:['#e2fa76','#62efb3','#686400','#006c52'],
  coral:['#ff988e','#ffd35a','#b2362f','#7f5202'],
  frost:['#cafaff','#87a9ff','#036679','#35489e'],
  lilac:['#ebadff','#ffa8b3','#8c229f','#aa2f49'],
  peach:['#ffc39b','#ff87ba','#933d0a','#aa2158'],
  pool:['#4eeae6','#be91ff','#006b72','#783fa5'],
  pearl:['#f9ecd4','#9dc9de','#564432','#285379']
}
for (const [base,colors] of Object.entries(bases)){
  const start=['linen','fog'].includes(base)?2:0
  for(const [name,pair] of Object.entries(duos))
    themes[base+'-'+name]=[...colors,...pair.slice(start,start+2)]
}
