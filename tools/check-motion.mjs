import fs from 'node:fs';import assert from 'node:assert/strict';import {execFileSync} from 'node:child_process';
const src=fs.readFileSync('reference/arena-play-071d-replay.html','utf8');
const line=s=>src.split('\n').find(l=>l.includes(s));
const part=(s,a,b)=>{const i=s.indexOf(a),j=s.indexOf(b,i);assert.ok(i>=0&&j>i,a+' / '+b);return s.slice(i,j);};
const clamp=(v,a=0,b=1)=>Math.max(a,Math.min(b,v));const smooth=u=>{u=clamp(u);return u*u*(3-2*u);};const T={MathUtils:{clamp,lerp:(a,b,u)=>a+(b-a)*u}};
const flip=part(line('const flightInput=landingInput'),'const flightInput=','perf62Pose(g,dt);');
const twist=part(line('if(!g.spin&&u<.40'),'if(!g.spin','perf62Assist(g,u,dt);');
const flex=part(line('function flexShape(u)'),'function stepFlex(dt)','let boardFlex63');
const landing=part(line('const err=Math.abs(Math.atan2'),'const err=Math.abs','perf62Land(g,j,deg);');
const assist=src.match(/function perf62Assist\(g,u,dt\)\{[\s\S]*?\n\}/)?.[0];assert.ok(assist);
const fflip=new Function('g','h','u','dt','landingInput','T','clamp','smooth',flip);
const ftwist=new Function('g','h','u','dt','j','innerWidth','innerHeight',twist);
const fflex=new Function('dt','bend','flexRing','flexVelocity','flexPrevious','T',flex+';stepFlex(dt);');
const fquality=new Function('g','clamp',landing+';return [g.quality,deg,(!g.finalAssist&&deg>45+1e-8)?1:0];');
const fassist=new Function('g','u','dt','T','smooth',assist+';perf62Assist(g,u,dt);return [g.rot,g.tw,g.flipVel,g.twVel];');
const rows=execFileSync('cargo',['run','--quiet','--no-default-features','--example','motion_corpus'],{encoding:'utf8'}).trim().split('\n');
let max=0,cs=-1,g,w,ring,vel,prev;
for(const row of rows){const [c,i,...actual]=row.split(',').map(Number);const d=1.251+c*.12,u=i/120,dt=d/120,held=i<105,spin=c%2===0,v=c%3===0?-.4:.8,dx=i<20?0:i<75?(c%2===0?.9:-.8):-.6,cx=150+dx*45,bend=i%40<20?[.17,.02]:[.02,.17];
 if(c!==cs){cs=c;g={tuck:0,spin:false,flipVel:0,rot:0,momentum:1.65+2.05*(.3+c*.1)};w={tw:0,twVel:0,twDir:0,twOrigin:0,straightLock:false,nextSide:c===7?0:null};ring=[0,0];vel=[0,0];prev=[0,0];}
 fflip(g,{value:v},u,dt,d*(1-u)<=Math.min(.48,d*.38),T,clamp,smooth);w.spin=spin;ftwist(w,{id:held?1:null,value:v,dx,cx,x:cx},u,dt,0,c%2===0?844:390,c%2===0?390:844);
 fflex(dt,bend,ring,vel,prev,T);const q=fquality({...g,tw:w.tw,twVel:w.twVel,finalAssist:false},clamp);
 const a={finalAssist:true,duration:d,t:d/2,rot:3.2,tw:-2.4,flipVel:6.5,twVel:-4};fassist(a,.5,0,T,smooth);const av=fassist(a,Math.max(.5,u),dt,T,smooth);
 const expected=[g.tuck,g.flipVel,g.rot,w.tw,w.twVel,w.twDir,+w.straightLock,...ring,...vel,...q,...av];assert.equal(actual.length,expected.length);
 actual.forEach((v,j)=>{assert.ok(Number.isFinite(v));const e=Math.abs(v-expected[j]);max=Math.max(max,e);assert.ok(e<1e-9,'case '+c+' step '+i+' channel '+j+': '+v+' vs '+expected[j]);});}
assert.equal(rows.length,968);console.log('PASS 968 sequential samples x 18 channels; max error',max);
