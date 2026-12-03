import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {chromium} from 'playwright';
const source=fs.readFileSync('reference/arena-play-071d-replay.html','utf8');
assert.ok(/<\/script><\/html>\s*$/.test(source));
const injected=source.replace(/<\/script><\/html>\s*$/,`window.__portRig=()=>({T,bodies,nodes:r68Nodes(),hairStates,board,scene,camera});</script></html>`);
fs.writeFileSync('reference/arena-rust-rig-capture.html',injected);
fs.mkdirSync('reports',{recursive:true});fs.mkdirSync('assets',{recursive:true});
const browser=await chromium.launch({args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
const errors=[];
try {
 const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true,isMobile:true,acceptDownloads:true});
 page.on('pageerror',e=>errors.push(String(e)));
 await page.route('https://cdn.jsdelivr.net/npm/three@0.180.0/**',route=>{
   const relative=new URL(route.request().url()).pathname.split('/three@0.180.0/')[1];
   const p=path.resolve('node_modules/three',relative);
   if(!p.startsWith(path.resolve('node_modules/three')+'/')||!fs.existsSync(p))return route.abort();
   return route.fulfill({path:p,contentType:'text/javascript'});
 });
 await page.goto('http://127.0.0.1:8765/arena-rust-rig-capture.html');
 const wait=(fn,arg)=>page.waitForFunction(fn,arg,{timeout:120000});
 await wait(()=>window.teeterBooted&&window.arena49?.ready?.());
 const config={mode:'free',quality:25,gameplayCamera:'dynamic',environment:{lighting:2},artists:[{body:50,height:60,face:0,style:0,level:0,id:0},{body:50,height:45,face:0,style:0,level:0,id:0}],sfx:false,replay:true};
 assert.equal(await page.evaluate(c=>window.integratedGame.start(c),config),true);
 await wait(()=>window.arena49.state().playing&&!window.arena49.state().intro);
 const cdp=await page.context().newCDPSession(page);
 const touch=(type,touchPoints)=>cdp.send('Input.dispatchTouchEvent',{type,touchPoints});
 // Actual touch gestures, same first launch as the original integration test.
 await touch('touchStart',[{x:290,y:510,id:1}]);
 await touch('touchMove',[{x:290,y:620,id:1}]);
 await wait(()=>window.arena49.state().phase==='air');
 await wait(()=>{const c=window.integratedGame.cog();return c&&c.gate>.999;});
 const cog=await page.evaluate(()=>window.integratedGame.cog());
 assert.ok(cog.rawCm>0&&cog.residualCm<.1);
 await page.screenshot({path:'reports/original-live-hop.png'});
 // The screenshot and software-rendered browser can advance past a short flight phase.
 // Wait for a durable landing counter, not a transient phase. Preserve the captured hop.
 await touch('touchEnd',[]);
 await wait(()=>window.arena49.state().count>=1);
 const landing=await page.evaluate(()=>window.arena49.state());
 console.log('FIRST_HOP '+JSON.stringify(landing));
 const second=false; // This capture certifies only the first actual hop.
 const dl=page.waitForEvent('download',{timeout:120000});
 const report=await page.evaluate(async({cog,second,landing})=>{
   const {T,bodies,nodes,hairStates,scene}=window.__portRig();
   window.replay68.suspend(true);
   const clip=window.replay68.take(true);
   if(!clip||clip.count<8||clip.stride!==11+nodes.length*11)throw Error('Missing or incompatible original replay');
   const {GLTFExporter}=await import('three/addons/exporters/GLTFExporter.js');
   const roots=bodies.map(b=>b.pivot.parent);
   const hair=bodies.flatMap(b=>hairStates.get(b)?.segments??[]);
   const samples=clip.data, times=Array.from({length:clip.count},(_,i)=>samples[i*clip.stride]);
   if(!times.every((t,i)=>Number.isFinite(t)&&(i===0||t>times[i-1])))throw Error('Invalid timestamps');
   const tracks=[],originalNames=nodes.map(o=>o.name);
   let visibilityChanges=0;
   nodes.forEach((o,j)=>{
      o.name='port_'+j+'_'+(o.name||o.type);
      const positions=[],rotations=[],scales=[];
      for(let i=0;i<clip.count;i++){
        const k=i*clip.stride+11+j*11;
        positions.push(...samples.slice(k,k+3));
        const q=Array.from(samples.slice(k+3,k+7));
        const len=Math.hypot(...q);if(!Number.isFinite(len)||len<.001)throw Error('Invalid rotation');
        for(let l=0;l<4;l++)q[l]/=len;
        if(i&&q.reduce((s,v,l)=>s+v*rotations[(i-1)*4+l],0)<0)for(let l=0;l<4;l++)q[l]*=-1;
        rotations.push(...q);scales.push(...samples.slice(k+7,k+10));
        if(i&&samples[k+10]!==samples[k+10-clip.stride])visibilityChanges++;
      }
      o.position.fromArray(positions);o.quaternion.fromArray(rotations);o.scale.fromArray(scales);
      tracks.push(new T.VectorKeyframeTrack(o.uuid+'.position',times,positions),new T.QuaternionKeyframeTrack(o.uuid+'.quaternion',times,rotations),new T.VectorKeyframeTrack(o.uuid+'.scale',times,scales));
   });
   roots.forEach(o=>o.updateMatrixWorld(true));
   const animation=new T.AnimationClip('071D captured live input',times.at(-1),tracks);
   // GLTFExporter r180 resolves every track against input[0], not all input roots.
   // Put both artists and detached hair under one export scene; preserve world transforms.
   const exportScene=new T.Scene();exportScene.name='TEETER_071D_artists';
   const common=new T.Group();common.name='teeter_rig_root';exportScene.add(common);
   for(const o of [...roots,...hair])common.attach(o);
   exportScene.updateMatrixWorld(true);
   const data=await new GLTFExporter().parseAsync(exportScene,{binary:true,trs:true,onlyVisible:false,animations:[animation]});
   const url=URL.createObjectURL(new Blob([data],{type:'model/gltf-binary'}));const a=document.createElement('a');a.href=url;a.download='artists-rig.glb';a.click();
   return {artists:bodies.map(b=>b.profile.sex),frames:clip.count,duration:clip.duration,nodes:nodes.length,tracks:tracks.length,visibilityChanges,originalNames,cog,secondArtistJump:second,firstLanding:landing,boardCameraFrames:times.map((t,i)=>Array.from(samples.slice(i*clip.stride,i*clip.stride+11))),cameraRotation:Array.from(clip.camRotation)};
 },{cog,second,landing});
 await (await dl).saveAs('assets/artists-rig.glb');
 const stageDownload=page.waitForEvent('download',{timeout:120000});
 const staticReport=await page.evaluate(async()=>{
   const {T,scene}=window.__portRig();
   const {GLTFExporter}=await import('three/addons/exporters/GLTFExporter.js');
   scene.updateMatrixWorld(true);
   const out=new T.Scene(),m=new T.Matrix4(),combined=new T.Matrix4(),c=new T.Color();
   let meshes=0,skipped=0;
   function add(o,matrix,mat){const g=o.geometry.clone();g.applyMatrix4(matrix);out.add(new T.Mesh(g,mat));meshes++;}
   scene.traverseVisible(o=>{
     if(!o.isMesh)return;
     const mats=Array.isArray(o.material)?o.material:[o.material];
     if(o.isSkinnedMesh||mats.some(m=>m.isShaderMaterial||m.isRawShaderMaterial)){skipped++;return;}
     if(mats.every(m=>m.visible===false))return;
     if(o.isInstancedMesh){for(let i=0;i<o.count;i++){o.getMatrixAt(i,m);combined.multiplyMatrices(o.matrixWorld,m);let mat=o.material;if(o.instanceColor&&!Array.isArray(mat)){o.getColorAt(i,c);mat=mat.clone();if(mat.color)mat.color.multiply(c);}add(o,combined,mat);}}
     else add(o,o.matrixWorld,o.material);
   });
   const data=await new GLTFExporter().parseAsync(out,{binary:true,onlyVisible:true});
   const url=URL.createObjectURL(new Blob([data]));const a=document.createElement('a');a.href=url;a.download='arena-static.glb';a.click();return {meshes,skipped};
 });
 await (await stageDownload).saveAs('assets/arena-static.glb');
 assert.ok(staticReport.meshes>20);
 report.staticArena=staticReport;
 assert.deepEqual(errors,[]);
 const glb=fs.readFileSync('assets/artists-rig.glb');
 assert.equal(glb.readUInt32LE(0),0x46546c67);
 const json=JSON.parse(glb.subarray(20,20+glb.readUInt32LE(12)).toString());
 const channels=json.animations?.[0]?.channels??[];
 assert.ok(json.skins?.length>=2,'Expected actual skin joints');
 assert.equal(channels.length,report.tracks,'Exporter dropped animation channels');
 assert.ok(channels.every(c=>Number.isInteger(c.target.node)&&json.nodes[c.target.node]),'Animation target missing');
 assert.ok(json.skins.every(s=>s.joints.every(j=>Number.isInteger(j)&&json.nodes[j])),'Skin joint missing');
 assert.equal(report.artists.length,2);
 fs.writeFileSync('reports/rig-capture.json',JSON.stringify({...report,glb:{skins:json.skins.length,channels:channels.length,meshes:json.meshes.length,bytes:glb.length}},null,2));
 console.log('RIG_CAPTURE '+JSON.stringify({frames:report.frames,seconds:report.duration,nodes:report.nodes,tracks:report.tracks,skins:json.skins.length,channels:channels.length,secondArtistJump:second,visibilityChanges:report.visibilityChanges}));
}finally{await browser.close();}
