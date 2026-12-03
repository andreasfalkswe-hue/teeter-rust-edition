import fs from 'node:fs';
import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
const src=fs.readFileSync('reference/arena-play-071d-replay.html','utf8');
const anchor=src.match(/const G=9\.81,L=2\.2,H=\.72,surface=\.0745;[\s\S]*?const foot=\(x,angle,flex=0\)=>new T\.Vector3\([^;]+\);/);
assert.ok(anchor,'Reference constants changed');
const duration=src.match(/g\.duration=(.*?);g\.momentum=(.*?);/);
assert.ok(duration,'Reference launch equations changed');
const T={MathUtils:{clamp:(v,a,b)=>Math.max(a,Math.min(b,v)),lerp:(a,b,u)=>a+(b-a)*u},Vector3:class{constructor(x,y,z){Object.assign(this,{x,y,z});}}};
const fn=new Function('T',anchor[0]+';return {G,L,limit,smooth,foot};');
const ref=fn(T);
const launch=new Function('T','g','return ['+duration[1]+','+duration[2]+'];');
const text=execFileSync('cargo',['run','--quiet','--no-default-features','--example','corpus'],{encoding:'utf8'});
let max=0;for(const line of text.trim().split('\n')){
 const [u,...got]=line.split(',').map(Number);const [d,m]=launch(T,{energy:u,forward:false});
 const a=ref.foot(-ref.L,ref.limit),b=ref.foot(ref.L,-ref.limit);
 const expected=[d,m,ref.smooth(u),ref.smooth(u/.15)*(1-ref.smooth((u-.85)/.15)),T.MathUtils.lerp(a.x,b.x,u),T.MathUtils.lerp(a.y,b.y,u)+.5*ref.G*d*d*u*(1-u)];
 expected.forEach((v,i)=>{assert.ok(Number.isFinite(got[i]));max=Math.max(max,Math.abs(v-got[i]));});
}assert.ok(max<1e-10,'Numerical divergence '+max);console.log('PASS 101 reference inputs × 6 channels; max difference',max);
