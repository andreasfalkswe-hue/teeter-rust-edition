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
 assert.deepEqual(errors,[]);console.log('PASS actual Bevy WebGL2 scene load and nonuniform framebuffer; not visual parity');
}finally{await b.close();}
