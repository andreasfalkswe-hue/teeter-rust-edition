import {chromium} from 'playwright';import fs from 'node:fs';import assert from 'node:assert/strict';import {PNG} from 'pngjs';
const b=await chromium.launch({args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{
 const p=await b.newPage({viewport:{width:390,height:844}}),messages=[],errors=[];
 p.on('console',m=>{messages.push(m.text());if(m.type()==='error')console.log(m.text());});
 p.on('response',r=>{if(r.status()>=400)console.log('HTTP '+r.status()+' '+r.url());});
 p.on('pageerror',e=>{if(!String(e).includes('Using exceptions for control flow'))errors.push(String(e));});
 await p.goto('http://127.0.0.1:8766/');
 const end=Date.now()+180000;
 while(!messages.some(m=>m.includes('TEETER_RIG_MOVING'))&&Date.now()<end){await p.waitForTimeout(500);if(errors.length)throw Error(errors.join('\n'));}
 assert.ok(messages.some(m=>/TEETER_RIG_PLAYERS [1-9]/.test(m)),'No actual Bevy animation player: '+messages.slice(-40).join('\n'));
 assert.ok(messages.some(m=>m.includes('TEETER_RIG_MOVING')),messages.slice(-20).join('\n'));
 fs.mkdirSync('reports',{recursive:true});
 const images=[];
 for(let i=0;i<4;i++){const buf=await p.locator('#game').screenshot({path:'reports/rig-'+i+'.png'});images.push(PNG.sync.read(buf));await p.waitForTimeout(350);}
 const changes=images.slice(1).map(img=>{let n=0;for(let i=0;i<img.data.length;i+=4){if(Math.abs(img.data[i]-images[0].data[i])+Math.abs(img.data[i+1]-images[0].data[i+1])+Math.abs(img.data[i+2]-images[0].data[i+2])>30)n++;}return n;});
 assert.ok(Math.max(...changes)>100,'No visible motion');assert.deepEqual(errors,[]);
 console.log('PASS actual Bevy animation transforms and visible framebuffer changes '+JSON.stringify(changes)+'; no visual parity or live gameplay claim');
}finally{await b.close();}
