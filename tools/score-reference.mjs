import fs from 'node:fs';import vm from 'node:vm';import assert from 'node:assert/strict';
const html=fs.readFileSync(process.argv[2],'utf8');
const start=html.indexOf('/* Performance 0.62, isolated from protected 0.61.');
const end=html.indexOf('window.teeterScoring={score,points,parts,label,defaults};',start);
assert.ok(start>=0&&end>start);const finish=html.indexOf('})();',end)+5;
const sandbox={window:{}};vm.runInNewContext(html.slice(start,finish),sandbox,{timeout:1000});
const score=sandbox.window.teeterScoring.score;assert.equal(typeof score,'function');
let seed=0x071d0005;const rand=()=>{seed=(Math.imul(seed,1664525)+1013904223)>>>0;return seed/4294967296;};
const keys=['total','raw','earned','loss','bonus','penalty','pending','lights','level','factor','maxLevel','hops','tricks','crashes','lightCount','unique','variation','richness','evenness','activity','variationFactor','variationBonus','preVariation','changes'];
const fixtures=[];const snake=k=>k.replace(/[A-Z]/g,m=>'_'+m.toLowerCase());
for(let i=0;i<1000;i++){let t=0;const events=[];for(let j=0;j<i%61;j++){t+=0.7+rand()*1.8;const f=Math.floor(rand()*7)-2;events.push({t,f,p:f?['straight','pike','tuck'][Math.floor(rand()*3)]:'straight',w:Math.floor(rand()*7)/2,transfer:rand()<0.12,crash:rand()<0.12,q:rand()});}const time=i%3===0?60:i%3===1?59.999999:rand()*60;const expected=score(events,time);fixtures.push({events,time,expected:Object.fromEntries(keys.map(k=>[snake(k),expected[k]]))});}
fs.mkdirSync('reports',{recursive:true});fs.writeFileSync('reports/score-reference.json',JSON.stringify(fixtures));console.log('Generated 1000 independent original scoring traces from protected wrapper');
