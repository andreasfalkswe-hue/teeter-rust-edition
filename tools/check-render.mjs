import {chromium} from 'playwright';
import fs from 'node:fs';
import {PNG} from 'pngjs';
import assert from 'node:assert/strict';
const b=await chromium.launch({args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{
 const p=await b.newPage({viewport:{width:844,height:390}});const errors=[],messages=[];
 p.on('pageerror',e=>{if(!String(e).includes('Using exceptions for control flow'))errors.push(String(e));});
 p.on('console',m=>{messages.push(m.text());if(m.type()==='error')console.log(m.text());});
 await p.goto('http://127.0.0.1:8766/');
 const end=Date.now()+180000;
 while(!messages.some(m=>m.includes('TEETER_SCENE_READY'))&&Date.now()<end){await p.waitForTimeout(500);if(errors.length)throw Error(errors.join('\n'));}
 assert.ok(messages.some(m=>m.includes('TEETER_SCENE_READY')),messages.slice(-20).join('\n'));
 await p.waitForTimeout(2500);
 fs.mkdirSync('reports',{recursive:true});const bytes=await p.locator('#game').screenshot({path:'reports/rust-arena.png'});
 const image=PNG.sync.read(bytes),colors=new Set();
 for(let i=0;i<image.data.length;i+=16){colors.add(image.data.slice(i,i+3).toString('hex'));}
 assert.ok(colors.size>100,'Rendered canvas unexpectedly uniform: '+colors.size);
 // Sample identical unobstructed regions of the floor and stands, not the HUD.
 const original=PNG.sync.read(fs.readFileSync('reports/original-arena.png'));
 const regions=[[350,285,140,65],[120,80,600,40],[400,200,30,20]];
 function regionMeans(img){return regions.flatMap(([x,y,w,h])=>{let s=[0,0,0];for(let j=y;j<y+h;j++)for(let i=x;i<x+w;i++)for(let c=0;c<3;c++)s[c]+=img.data[(j*img.width+i)*4+c];return s.map(v=>v/(w*h));});}
 const target=regionMeans(original),results=[];
 await p.locator('#game').click({position:{x:420,y:175}});
 for(let k=1;k<=7;k++){
   const ev=(k+.7).toFixed(1),mark=messages.length;
   await p.keyboard.press(String(k));
   const deadline=Date.now()+15000;
   while(!messages.slice(mark).some(m=>m.includes('TEETER_EXPOSURE '+ev))&&Date.now()<deadline)await p.waitForTimeout(100);
   assert.ok(messages.slice(mark).some(m=>m.includes('TEETER_EXPOSURE '+ev)),'Exposure key not received '+ev);
   await p.waitForTimeout(1200);
   const name='reports/exposure-'+ev+'.png',buf=await p.locator('#game').screenshot({path:name});
   const means=regionMeans(PNG.sync.read(buf));
   const mae=means.reduce((s,v,i)=>s+Math.abs(v-target[i]),0)/means.length;
   results.push({ev100:Number(ev),mae,means,name});
 }
 results.sort((a,b)=>a.mae-b.mae);
 fs.writeFileSync('reports/exposure.json',JSON.stringify({target,results},null,2));
 fs.copyFileSync(results[0].name,'reports/rust-best-exposure.png');
 console.log('EXPOSURE_CANDIDATES '+JSON.stringify(results));
 assert.ok(results[0].mae<35,'Exposure still substantially divergent; inspect screenshots');
 assert.deepEqual(errors,[]);console.log('PASS actual Bevy WebGL2 scene load and nonuniform framebuffer; not visual parity');
}finally{await b.close();}
