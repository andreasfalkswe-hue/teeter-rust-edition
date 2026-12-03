import fs from 'node:fs';import path from 'node:path';import assert from 'node:assert/strict';import {chromium} from 'playwright';
const env=process.argv[2];assert.ok(['shibuya','castaway'].includes(env));const stem=env==='shibuya'?'shibuya':'island';
const file='environment-lab/'+stem+'-play-071d-replay.html';const source=fs.readFileSync('reference/'+file,'utf8');
assert.ok(/<\/script><\/html>\s*$/.test(source));
const dest='environment-lab/'+stem+'-rust-capture.html';
fs.writeFileSync('reference/'+dest,source.replace(/<\/script><\/html>\s*$/,`window.__environmentCapture=()=>({T,scene,camera,board,bodies,hairStates});</script></html>`));
fs.mkdirSync('reports',{recursive:true});fs.mkdirSync('assets',{recursive:true});
const browser=await chromium.launch({args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{
 const page=await browser.newPage({viewport:{width:390,height:844},hasTouch:true,isMobile:true,acceptDownloads:true});const errors=[];page.on('pageerror',e=>errors.push(String(e)));
 await page.route('https://cdn.jsdelivr.net/npm/three@0.180.0/**',route=>{const relative=new URL(route.request().url()).pathname.split('/three@0.180.0/')[1];const p=path.resolve('node_modules/three',relative);if(!p.startsWith(path.resolve('node_modules/three')+'/')||!fs.existsSync(p))return route.abort();return route.fulfill({path:p,contentType:'text/javascript'});});
 await page.goto('http://127.0.0.1:8765/'+dest);const wait=fn=>page.waitForFunction(fn,null,{timeout:120000});
 await wait(()=>window.teeterBooted&&window.arena49?.ready?.());
 assert.equal(await page.evaluate(()=>window.integratedGame.start({mode:'free',quality:25,gameplayCamera:'dynamic',environment:{lighting:2,weather:0},artists:[{body:50,height:60,face:0,style:0,level:0,id:0},{body:50,height:45,face:0,style:0,level:0,id:0}],sfx:false,replay:true})),true);
 await wait(()=>window.arena49.state().playing&&!window.arena49.state().intro);await page.screenshot({path:'reports/'+env+'-reference.png'});
 const dl=page.waitForEvent('download',{timeout:240000});
 const report=await page.evaluate(async(env)=>{
  window.replay68.suspend(true);
  const {T,scene,camera,board,bodies,hairStates}=window.__environmentCapture();
  const {GLTFExporter}=await import('three/addons/exporters/GLTFExporter.js');
  const excluded=new Set([board,...bodies.map(b=>b.pivot.parent),...bodies.flatMap(b=>hairStates.get(b)?.segments??[])]);
  const out=new T.Scene();out.name='TEETER_original_'+env;scene.updateMatrixWorld(true);
  let count=0,skipped=0,vertices=0;const batches=new Map(),tmp=new T.Matrix4(),matrix=new T.Matrix4(),color=new T.Color();
  // Bake transforms, but merge compatible material/attribute batches to keep draw calls bounded.
  const {mergeGeometries}=await import('three/addons/utils/BufferGeometryUtils.js');
  function add(mesh,mat,world,instanceColor){
   const g=mesh.geometry.clone();g.applyMatrix4(world);
   if(instanceColor){const p=g.attributes.position;const a=new Float32Array(p.count*3);for(let i=0;i<p.count;i++){a[i*3]=instanceColor.r;a[i*3+1]=instanceColor.g;a[i*3+2]=instanceColor.b;}g.setAttribute('color',new T.BufferAttribute(a,3));}
   // Preserve only standard attributes understood by GLTFExporter/Bevy.
   for(const k of Object.keys(g.attributes))if(!['position','normal','uv','uv1','color','tangent'].includes(k))g.deleteAttribute(k);
   if(!g.attributes.normal)g.computeVertexNormals();
   const key=mat.uuid+'|'+(g.index?'i':'n')+'|'+Object.keys(g.attributes).sort().map(k=>k+':'+g.attributes[k].itemSize+':'+g.attributes[k].array.constructor.name).join(',');
   if(!batches.has(key)){let material=mat;if(instanceColor){material=mat.clone();material.vertexColors=true;}batches.set(key,{material,geos:[]});}
   batches.get(key).geos.push(g);vertices+=g.attributes.position.count;count++;
  }
  scene.traverseVisible(o=>{if(!o.isMesh)return;for(let p=o;p;p=p.parent)if(excluded.has(p))return;
   const mats=Array.isArray(o.material)?o.material:[o.material];
   if(o.isSkinnedMesh||mats.some(m=>m.isShaderMaterial||m.isRawShaderMaterial)){skipped++;return;}
   if(mats.every(m=>m.visible===false))return;
   if(mats.length>1){const g=o.geometry.clone();g.applyMatrix4(o.matrixWorld);out.add(new T.Mesh(g,o.material));vertices+=g.attributes.position.count;count++;return;}
   const m=mats[0];
   if(o.isInstancedMesh){for(let i=0;i<o.count;i++){o.getMatrixAt(i,tmp);matrix.multiplyMatrices(o.matrixWorld,tmp);if(o.instanceColor)o.getColorAt(i,color);add(o,m,matrix,o.instanceColor?color:null);}}
   else add(o,m,o.matrixWorld,null);
  });
  for(const {material,geos} of batches.values()){const g=mergeGeometries(geos,false);if(g){out.add(new T.Mesh(g,material));geos.forEach(v=>v.dispose());}else for(const v of geos)out.add(new T.Mesh(v,material));}
  if(count<20||vertices<1000)throw Error('Missing original environment geometry');
  const buffer=await new GLTFExporter().parseAsync(out,{binary:true,trs:true,onlyVisible:true});
  const a=document.createElement('a');a.href=URL.createObjectURL(new Blob([buffer],{type:'model/gltf-binary'}));a.download='stage-'+env+'.glb';a.click();
  return {env,sourceMeshes:count,skippedShaderMeshes:skipped,vertices,drawMeshes:out.children.length,camera:[...camera.position.toArray(),...camera.quaternion.toArray(),camera.fov],far:camera.far,background:scene.background?.isColor?scene.background.toArray():[0.06,0.07,0.10],fog:scene.fog?.density??0};
 },env);
 await(await dl).saveAs('assets/stage-'+env+'.glb');const b=fs.readFileSync('assets/stage-'+env+'.glb');assert.equal(b.readUInt32LE(0),0x46546c67);assert.deepEqual(errors,[]);
 report.bytes=b.length;fs.writeFileSync('reports/'+env+'-environment.json',JSON.stringify(report,null,2));console.log('TEETER_ENV_CAPTURE '+JSON.stringify(report));
}finally{await browser.close();}
