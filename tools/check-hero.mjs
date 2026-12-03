import {chromium,webkit} from 'playwright';import assert from 'node:assert/strict';import fs from 'node:fs';import {PNG} from 'pngjs';
const engine=process.argv[2]??'chromium';const orientation=process.argv[3]??'portrait';const landscape=orientation==='landscape';const viewport=landscape?{width:844,height:390}:{width:390,height:844};const launch=engine==='webkit'?webkit:chromium;
const b=await launch.launch(engine==='webkit'?{}:{args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{
 const p=await b.newPage({viewport,deviceScaleFactor:3,hasTouch:true,isMobile:true}),messages=[],errors=[];
 p.on('console',m=>{messages.push(m.text());console.log(m.text());});p.on('pageerror',e=>{if(!String(e).includes('Using exceptions for control flow'))errors.push(String(e));});
 const wait=async(token,timeout=240000)=>{const end=Date.now()+timeout;while(!messages.some(m=>m.includes(token))&&Date.now()<end){if(errors.length)throw Error(errors.join('\n'));await p.waitForTimeout(100);}assert.ok(messages.some(m=>m.includes(token)),token+' missing '+messages.slice(-20).join('\n'));};
 await p.goto('http://127.0.0.1:8766/');await wait('TEETER_HERO_STAGE');await wait('TEETER_LIVE_READY');await wait('TEETER_POSE_REFERENCE');await p.locator('#startHero').waitFor({state:'visible'});
 assert.equal(await p.locator('#timer').innerText(),'60');assert.ok(!messages.some(m=>m.includes('TEETER_LIVE_AIR')));
 async function layout(){const r=await p.evaluate(()=>{const c=document.querySelector('#game'),s=document.querySelector('#stage'),a=c.getBoundingClientRect(),b=s.getBoundingClientRect();return {cw:a.width,ch:a.height,x:a.x,y:a.y,sw:b.width,sh:b.height,ww:innerWidth,wh:innerHeight,pw:c.width,ph:c.height,scroll:document.documentElement.scrollWidth};});
  assert.ok(Math.abs(r.cw-r.sw)<2&&Math.abs(r.ch-r.sh)<2&&Math.abs(r.sw-r.ww)<2&&Math.abs(r.sh-r.wh)<3&&Math.abs(r.x)<2&&Math.abs(r.y)<2,'CSS viewport mismatch '+JSON.stringify(r));assert.ok(Math.abs(r.pw/r.ph-r.cw/r.ch)<0.035,'physical canvas aspect mismatch '+JSON.stringify(r));assert.ok(r.scroll<=r.ww+1);assert.ok(Math.abs(r.pw/r.cw-1.0125)<0.12&&Math.abs(r.ph/r.ch-1.0125)<0.12,'default render resolution not capped '+JSON.stringify(r));console.log('TEETER_HERO_LAYOUT '+JSON.stringify(r));return r;}
 await p.waitForFunction(()=>{const c=document.querySelector('#game');return Math.abs(c.width/c.height-c.clientWidth/c.clientHeight)<0.035&&Math.abs(c.width/c.clientWidth-1.0125)<0.12&&Math.abs(c.height/c.clientHeight-1.0125)<0.12},null,{timeout:120000});
 await layout();fs.mkdirSync('reports',{recursive:true});const prefix='reports/h002-'+engine+'-'+orientation;
 await p.screenshot({path:prefix+'-intro.png'});await p.locator('#startHero').click();await wait('TEETER_HERO_START');await wait('TEETER_HERO_CAMERA viewport=');
 const idle=PNG.sync.read(await p.locator('#game').screenshot({path:prefix+'-idle.png'}));
 const count=idle.width*idle.height;let lit=0,distinct=new Set();for(let i=0;i<idle.data.length;i+=4){const [r,g,b]=idle.data.subarray(i,i+3);if(r+g+b>105)lit++;if(i%28===0)distinct.add((r>>3)*1024+(g>>3)*32+(b>>3));}
 assert.ok(lit/count>0.20&&distinct.size>100,'dim/blank hero screenshot '+JSON.stringify({lit:lit/count,colors:distinct.size}));console.log('TEETER_HERO_PIXELS '+JSON.stringify({litFraction:lit/count,quantizedColors:distinct.size,width:idle.width,height:idle.height}));
 if(engine==='chromium'){
  const cdp=await p.context().newCDPSession(p);const x=Math.round(viewport.width*0.75),y=Math.round(viewport.height*0.57);
  await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x,y,id:1}]});await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x,y:y+Math.round(viewport.height*0.14),id:1}]});
  await wait('TEETER_LIVE_BOARD');await wait('TEETER_BOARD_FLEX');await wait('TEETER_LIVE_AIR');await wait('TEETER_POSE_LIVE');await wait('TEETER_POSE_COG');
  await p.locator('#game').screenshot({path:prefix+'-flight.png'});await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});await wait('TEETER_LIVE_LANDING');await wait('TEETER_SCORE_LIVE');
  assert.ok(Number(await p.locator('#jumps').innerText())>=1);
  await p.locator('#musicToggle').click();await wait('TEETER_MUSIC_TOGGLE enabled=false');
 }
 await wait('TEETER_FRAME_TIMING');assert.match(await p.locator('#fps').innerText(),/\d+\.\d+ FPS/);await layout();assert.deepEqual(errors,[]);console.log('PASS H002 '+engine+' '+orientation+' real DPR3 viewport, visual sanity, start gate and '+(engine==='chromium'?'touch hop/landing':'WebKit render'));
}finally{await b.close();}
