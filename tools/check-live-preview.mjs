import {chromium} from 'playwright';import fs from 'node:fs';import assert from 'node:assert/strict';import {PNG} from 'pngjs';
const env=process.argv[2]??'arena';assert.ok(['arena','shibuya','castaway'].includes(env));const b=await chromium.launch({args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{
 const p=await b.newPage({viewport:{width:390,height:844},hasTouch:true,isMobile:true}),messages=[],errors=[];
 p.on('console',m=>{messages.push(m.text());console.log(m.text());});p.on('pageerror',e=>{if(!String(e).includes('Using exceptions for control flow'))errors.push(String(e));});
 p.on('response',r=>{if(r.status()>=400)console.log('HTTP '+r.status()+' '+r.url());});
 const wait=async(token,timeout=180000)=>{const end=Date.now()+timeout;while(!messages.some(m=>m.includes(token))&&Date.now()<end){if(errors.length)throw Error(errors.join('\n'));await p.waitForTimeout(100);}assert.ok(messages.some(m=>m.includes(token)),token+' missing '+messages.slice(-20).join('\n'));};
 await p.goto('http://127.0.0.1:8766/?scene='+env);await wait('TEETER_ENV_SELECTED '+env);await wait('TEETER_LIVE_READY');await wait('TEETER_POSE_REFERENCE');assert.equal(await p.locator('header strong').innerText(),'R007 – Rust/Bevy Environment Lab');assert.ok(await p.locator('header strong').evaluate(e=>parseFloat(getComputedStyle(e).fontSize)>=18));await p.waitForTimeout(600);
 fs.mkdirSync('reports',{recursive:true});const before=PNG.sync.read(await p.locator('#game').screenshot({path:'reports/'+env+'-idle.png'}));
 assert.ok(!messages.some(m=>m.includes('TEETER_LIVE_AIR')),'Unexpected automatic playback');
 const cdp=await p.context().newCDPSession(p);
 await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:290,y:510,id:1}]});
 await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:290,y:620,id:1}]});
 await wait('TEETER_LIVE_BOARD');await wait('TEETER_BOARD_FLEX');await wait('TEETER_LIVE_AIR');await wait('TEETER_POSE_LIVE');await wait('TEETER_POSE_COG');
 const images=[];for(let i=0;i<3;i++){images.push(PNG.sync.read(await p.locator('#game').screenshot({path:'reports/'+env+'-flight-'+i+'.png'})));await p.waitForTimeout(100);}
 await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await wait('TEETER_LIVE_LANDING');for(const channel of ['AIR','BALANCE','HEAD','HAIR','HANDOFF','LANDING'])await wait('TEETER_SECONDARY_'+channel);
 const changes=images.map(img=>{let n=0;for(let i=0;i<img.data.length;i+=4){if(Math.abs(img.data[i]-before.data[i])+Math.abs(img.data[i+1]-before.data[i+1])+Math.abs(img.data[i+2]-before.data[i+2])>30)n++;}return n;});assert.ok(Math.max(...changes)>100,'No visible changes');assert.deepEqual(errors,[]);
 console.log('PASS touch -> Rust simulation -> original Bevy rig root and board -> landing, framebuffer changes '+JSON.stringify(changes)+'; original base joint pose samples, runtime CoG and six live secondary layer signals and original board mesh flex tested; complete gameplay parity not asserted');
}finally{await b.close();}
