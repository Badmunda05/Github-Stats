export const themes = {
  jamun: ['#180d29','#faf4ff','#cbb8e6','#d39bff','#9385ff'],
  phantom: ['#070c09','#f6fff7','#a1baab','#a3ff12','#37fda0'],
  tide: ['#091e24','#e6fff6','#a4c3c6','#58f1bd','#77adff'],
  ember: ['#28191c','#fff3da','#d7bbae','#ffaf56','#ff6379'],
  iris: ['#191735','#f6f4ff','#b3afd4','#c8a0ff','#62dcec'],
  paper: ['#fffaf0','#182940','#4f6378','#007665','#ba4a27'],
  ink: ['#111317','#fafafa','#abb2bc','#e9fa70','#93a4ff'],
  strawberry_milk: ['#fff0f4','#8f1d4a','#562636','#c02f68','#9b4fc0'],
  boba_tea: ['#f7eadb','#4e2e1c','#46301f','#8a5530','#a8446a'],
  mochi: ['#f6fbef','#28522f','#2c4531','#3d7d4a','#b0486b'],
  blueberry_soda: ['#171a3d','#c7d2ff','#eef0ff','#8fa6ff','#ff9ed2'],
  peach_soda: ['#fff1e8','#8a3215','#54301f','#bd4a22','#b83268'],
  kiwi_pop: ['#18261a','#cbf27a','#f1fadf','#a9df4b','#5fe0b0'],
  moon_milk: ['#1d1b33','#fff0c2','#f3efff','#ffd978','#b7a2ff'],
  grape_jelly: ['#2a1141','#f0c8ff','#fbefff','#d989ff','#ff83bd'],
  cocoa_bunny: ['#2b1d1b','#ffd9c7','#fff1ea','#ffab8e','#ff8fb1'],
  night_sakura: ['#24111f','#ffc2da','#fff0f6','#ff8cba','#c59bff'],
  mint_choco: ['#14241f','#b9f5d8','#eefcf5','#6fe3b0','#d9a57c'],
  lemon_tart: ['#fffbe3','#5c4700','#4a3d10','#8a6a00','#a84a2a']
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
