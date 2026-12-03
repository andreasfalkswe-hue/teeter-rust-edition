import {chromium} from 'playwright';import assert from 'node:assert/strict';import fs from 'node:fs';
const mode=process.argv[2]??'career';assert.ok(['career','competition'].includes(mode));
const b=await chromium.launch({args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{
 const p=await b.newPage({viewport:{width:390,height:844},hasTouch:true,isMobile:true}),messages=[],errors=[];
 p.on('console',m=>{messages.push(m.text());console.log(m.text());});p.on('pageerror',e=>{if(!String(e).includes('Using exceptions for control flow'))errors.push(String(e));});
 const wait=async(token,timeout=240000)=>{const end=Date.now()+timeout;while(!messages.some(m=>m.includes(token))&&Date.now()<end){if(errors.length)throw Error(errors.join('\n'));await p.waitForTimeout(100);}assert.ok(messages.some(m=>m.includes(token)),token+' missing '+messages.slice(-20).join('\n'));};
 await p.goto('http://127.0.0.1:8766/');assert.equal(await p.locator('#menu strong').innerText(),'R011 – Rust/Bevy Integration Lab');assert.ok(await p.locator('#menu').isVisible());
 const legacy=JSON.stringify({rustqa:{xp:4321,completed:8,pb:{arena:123}}});
 await p.evaluate(v=>{localStorage.setItem('teeter.careerTest071.players',v);localStorage.removeItem('teeter.rustLab.v1.profile.rustqa');},legacy);
 await p.locator('#nickname').fill('RustQA');await p.locator('select[name=mode]').selectOption(mode);await p.locator('select[name=camera]').selectOption('dynamic');await p.locator('button[type=submit]').click();
 await wait('TEETER_LIVE_READY');await wait('TEETER_POSE_REFERENCE');
 assert.equal(await p.locator('#modeName').innerText(),mode);assert.equal(await p.locator('#playerName').innerText(),'RustQA');
 const cdp=await p.context().newCDPSession(p);
 await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:290,y:510,id:1}]});
 await cdp.send('Input.dispatchTouchEvent',{type:'touchMove',touchPoints:[{x:290,y:620,id:1}]});
 await wait('TEETER_LIVE_AIR');await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
 await wait('TEETER_SCORE_LIVE');await wait('TEETER_ROUND_COMPLETE mode='+mode);
 if(mode==='career')await wait('TEETER_CAREER_COMMIT');
 assert.ok(await p.locator('#resultPanel').isVisible());
 const saved=await p.evaluate(()=>({legacy:localStorage.getItem('teeter.careerTest071.players'),profile:localStorage.getItem('teeter.rustLab.v1.profile.rustqa'),nickname:localStorage.getItem('teeter.rustLab.v1.nickname')}));
 assert.equal(saved.legacy,legacy);assert.equal(saved.nickname,'RustQA');
 if(mode==='career'){const r=JSON.parse(saved.profile);assert.equal(r.career.completed,1);assert.equal(r.recorded_ids.length,1);}else assert.equal(saved.profile,null);
 fs.mkdirSync('reports',{recursive:true});await p.screenshot({path:'reports/'+mode+'-result.png'});
 await p.locator('#resultPanel a').click();assert.ok(await p.locator('#menu').isVisible());assert.equal(await p.locator('#nickname').inputValue(),'RustQA');assert.equal(await p.locator('select[name=mode]').inputValue(),'career');assert.equal(await p.locator('select[name=scene]').inputValue(),'arena');assert.equal(await p.locator('select[name=camera]').inputValue(),'dynamic');assert.equal(await p.locator('input[name=quality]').inputValue(),'25');assert.equal(await p.locator('select[name=music]').inputValue(),'on');
 if(mode==='career'){await p.locator('select[name=scene]').selectOption('shibuya');await p.locator('button[type=submit]').click();await p.waitForFunction(()=>document.querySelector('#status')?.textContent.includes('Environment locked'),null,{timeout:180000});}
 assert.deepEqual(errors,[]);console.log('PASS actual timed '+mode+' round, score events, isolated records, menu defaults and nickname; legacy storage unchanged');
}finally{await b.close();}
