import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import {chromium} from 'playwright';
const source=fs.readFileSync('reference/arena-play-071d-replay.html','utf8');
assert.ok(/<\/script><\/html>\s*$/.test(source));
fs.writeFileSync('reference/arena-rust-live-capture.html',source.replace(/<\/script><\/html>\s*$/,`window.__portLive=()=>({T,bodies,hairStates,board,plank,pads,scene,camera,pose,cogCenter071,neutralBoard:()=>{bend.fill(0);flexRing.fill(0);updateBoard(0);}});</script></html>`));
fs.mkdirSync('reports',{recursive:true});fs.mkdirSync('assets',{recursive:true});
const browser=await chromium.launch({args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{
 const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true,isMobile:true,acceptDownloads:true});const errors=[];page.on('pageerror',e=>errors.push(String(e)));
 await page.route('https://cdn.jsdelivr.net/npm/three@0.180.0/**',route=>{const relative=new URL(route.request().url()).pathname.split('/three@0.180.0/')[1];const p=path.resolve('node_modules/three',relative);if(!p.startsWith(path.resolve('node_modules/three')+'/')||!fs.existsSync(p))return route.abort();return route.fulfill({path:p,contentType:'text/javascript'});});
 await page.goto('http://127.0.0.1:8765/arena-rust-live-capture.html');const wait=fn=>page.waitForFunction(fn,null,{timeout:120000});
 await wait(()=>window.teeterBooted&&window.arena49?.ready?.());
 assert.equal(await page.evaluate(()=>window.integratedGame.start({mode:'free',quality:25,gameplayCamera:'dynamic',environment:{lighting:2},artists:[{body:50,height:60,face:0,style:0,level:0,id:0},{body:50,height:45,face:0,style:0,level:0,id:0}],sfx:false,replay:true})),true);
 await wait(()=>window.arena49.state().playing&&!window.arena49.state().intro);await page.screenshot({path:'reports/live-reference-idle.png'});
 const dl=page.waitForEvent('download',{timeout:120000});
 const meta=await page.evaluate(async()=>{
  window.replay68.suspend(true);
  const {T,bodies,hairStates,board,plank,pads,scene,camera,pose,cogCenter071,neutralBoard}=window.__portLive();const {GLTFExporter}=await import('three/addons/exporters/GLTFExporter.js');
  const save=async(o,name,visible)=>{const bytes=await new GLTFExporter().parseAsync(o,{binary:true,trs:true,onlyVisible:visible});const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([bytes],{type:'model/gltf-binary'}));a.download=name;a.click();};
  const rig=new T.Scene();rig.name='TEETER_original_live_artists';
  const cases=[
   {arm:0,knee:0.07,spread:0.075,elbow:0.10,tuck:0,ground:true,point:0,wide:false,natural:false,twistGrip:0},
   {arm:2.9,knee:0.035,spread:0.14,elbow:0.025,tuck:0,ground:false,point:1,wide:false,natural:true,twistGrip:0},
   {arm:1.8,knee:0.035,spread:0.14,elbow:0.675,tuck:0.85,ground:false,point:1,wide:false,natural:true,twistGrip:0},
   {arm:0.7,knee:0.035,spread:0.04,elbow:0.4,tuck:0.35,ground:false,point:1,wide:true,natural:false,twistGrip:0.8},
   {arm:0.3,knee:0.55,spread:0.25,elbow:0.3,tuck:0,ground:true,point:0,wide:false,natural:false,twistGrip:0}
  ];
  const info=bodies.map((b,i)=>{const root=b.pivot.parent;const role=new Map();
   for(const [j,l] of b.limbs.entries())for(const k of ['arm','fore','hand','thigh','shin','foot'])role.set(l[k],(j?'r_':'l_')+k);
   b.spine.forEach((v,j)=>role.set(v,'spine_'+j));
   const norm=n=>n.toLowerCase().replace(/[^a-z0-9]/g,'').replace(/^mixamorig[0-9]*/,'');
   const head=b.rest.find(([v])=>norm(v.name)==='head')?.[0],hips=b.rest.find(([v])=>/^(hips|pelvis)$/.test(norm(v.name)))?.[0];if(!head||!hips)throw Error('Missing CoG mapping');role.set(head,'head');role.set(hips,'hips');
   const samples=cases.map(c=>{pose(b,c.arm,c.knee,c.spread,c.elbow,c.tuck,c.ground,c.point,c.wide,false,0,0,c.natural,c.twistGrip);b.model.updateWorldMatrix(true,true);return{quats:[...role].map(([v,k])=>[k,...v.quaternion.toArray()]),model:b.model.position.toArray(),center:cogCenter071(b).toArray()};});
   for(const [j,[bone,q]] of b.rest.entries()){bone.quaternion.copy(q);bone.name='teeter_bone_'+i+'_'+(role.get(bone)??'other_'+j);}
   b.model.name='teeter_model_'+i;b.model.position.y=b.baseY;b.model.position.z=b.baseZ;
   root.name='teeter_artist_'+i;b.pivot.name='teeter_pivot_'+i;root.updateWorldMatrix(true,true);const p=b.pivot.position.toArray();rig.attach(root);
   const hair=hairStates.get(b);if(hair){hair.anchor.name='teeter_bone_'+i+'_hair_anchor';hair.segments.forEach((seg,j)=>{seg.name='teeter_hair_'+i+'_'+j;b.pivot.attach(seg);});}
   return {side:i,sex:b.profile.sex,pivot:p,samples};});
  const boardY=board.position.y;const cam=[...camera.position.toArray(),...camera.quaternion.toArray(),camera.fov];
  await save(rig,'live-artists.glb',false);
  window.__liveExportBoard=async()=>{neutralBoard();plank.name='teeter_plank';pads.forEach((p,i)=>p.name='teeter_pad_'+i);const copy=board.clone(true);copy.position.set(0,0,0);copy.quaternion.identity();copy.updateMatrixWorld(true);await save(copy,'live-board.glb',true);};
  window.__liveExportStage=async()=>{scene.updateMatrixWorld(true);const out=new T.Scene(),combined=new T.Matrix4(),m=new T.Matrix4(),c=new T.Color();let meshes=0,skipped=0;
   function add(o,matrix,mat){const g=o.geometry.clone();g.applyMatrix4(matrix);out.add(new T.Mesh(g,mat));meshes++;}
   scene.traverseVisible(o=>{if(!o.isMesh)return;for(let p=o;p;p=p.parent)if(p===board)return;const mats=Array.isArray(o.material)?o.material:[o.material];if(o.isSkinnedMesh||mats.some(m=>m.isShaderMaterial||m.isRawShaderMaterial)){skipped++;return;}if(mats.every(m=>m.visible===false))return;if(o.isInstancedMesh){for(let i=0;i<o.count;i++){o.getMatrixAt(i,m);combined.multiplyMatrices(o.matrixWorld,m);let mat=o.material;if(o.instanceColor&&!Array.isArray(mat)){o.getColorAt(i,c);mat=mat.clone();if(mat.color)mat.color.multiply(c);}add(o,combined,mat);}}else add(o,o.matrixWorld,o.material);});
   await save(out,'live-stage.glb',true);return{meshes,skipped};};
  return {artists:info,boardY,camera:cam,cases};
 });
 await(await dl).saveAs('assets/live-artists.glb');
 const bdl=page.waitForEvent('download',{timeout:120000});await page.evaluate(()=>window.__liveExportBoard());await(await bdl).saveAs('assets/live-board.glb');
 const sdl=page.waitForEvent('download',{timeout:120000});const stage=await page.evaluate(()=>window.__liveExportStage());await(await sdl).saveAs('assets/live-stage.glb');
 function glb(name){const b=fs.readFileSync('assets/'+name);assert.equal(b.readUInt32LE(0),0x46546c67);return JSON.parse(b.subarray(20,20+b.readUInt32LE(12)).toString());}
 const a=glb('live-artists.glb'),b=glb('live-board.glb');assert.ok(a.skins?.length>=2);assert.ok(!a.animations?.length,'Live asset must not contain recorded animation');
 for(let i=0;i<2;i++)for(const prefix of ['teeter_artist_','teeter_pivot_'])assert.equal(a.nodes.filter(n=>n.name===prefix+i).length,1);
 for(const n of ['teeter_plank','teeter_pad_0','teeter_pad_1'])assert.equal(b.nodes.filter(v=>v.name===n).length,1);assert.ok(b.meshes.length>=3&&stage.meshes>20);assert.deepEqual(errors,[]);
 for(const n of ['teeter_bone_1_hair_anchor',...Array.from({length:6},(_,j)=>'teeter_hair_1_'+j)])assert.equal(a.nodes.filter(v=>v.name===n).length,1,'Missing hair node '+n);const report={...meta,stage,skins:a.skins.length,boardMeshes:b.meshes.length,hairSegments:6}; for(let i=0;i<2;i++){for(const k of ['l_arm','l_fore','l_hand','l_thigh','l_shin','l_foot','r_arm','r_fore','r_hand','r_thigh','r_shin','r_foot','head','hips'])assert.equal(a.nodes.filter(n=>n.name==='teeter_bone_'+i+'_'+k).length,1);}fs.writeFileSync('reports/live-assets.json',JSON.stringify(report,null,2));console.log('LIVE_ASSETS '+JSON.stringify(report));
}finally{await browser.close();}
