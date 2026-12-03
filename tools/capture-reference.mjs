import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';
import {chromium} from 'playwright';
const file='reference/arena-play-071d-replay.html';
const original=fs.readFileSync(file,'utf8');
const anchor='</script></html>';
assert.ok(original.endsWith(anchor)||original.trimEnd().endsWith(anchor),'Unexpected module boundary');
const injected=original.replace(/<\/script><\/html>\s*$/,`window.__rustReference=()=>({T,scene,camera,ready,bodies});</script></html>`);
fs.writeFileSync('reference/arena-rust-capture.html',injected);
fs.mkdirSync('assets',{recursive:true});fs.mkdirSync('reports',{recursive:true});
const browser=await chromium.launch({args:['--enable-webgl','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try {
 const page=await browser.newPage({viewport:{width:844,height:390},acceptDownloads:true});
 const errors=[];page.on('pageerror',e=>errors.push(String(e)));
 await page.route('https://cdn.jsdelivr.net/npm/three@0.180.0/**',route=>{
   const relative=new URL(route.request().url()).pathname.split('/three@0.180.0/')[1];
   const p=path.resolve('node_modules/three',relative);
   if(!p.startsWith(path.resolve('node_modules/three')+'/')||!fs.existsSync(p))return route.abort();
   return route.fulfill({path:p,contentType:'text/javascript'});
 });
 await page.goto('http://127.0.0.1:8765/arena-rust-capture.html');
 await page.waitForFunction(()=>window.teeterBooted&&window.arena49?.ready?.()&&window.__rustReference?.().ready,null,{timeout:120000});
 const cfg={mode:'free',quality:25,gameplayCamera:'dynamic',environment:{lighting:2},artists:[{body:50,height:60,face:0,style:0,level:0,id:0},{body:50,height:45,face:0,style:0,level:0,id:0}],sfx:false,replay:true};
 assert.equal(await page.evaluate(c=>window.integratedGame.start(c),cfg),true);
 await page.waitForFunction(()=>window.arena49.state().playing&&!window.arena49.state().intro,null,{timeout:120000});
 await page.locator('canvas').first().screenshot({path:'reports/original-arena.png'});
 const dl=page.waitForEvent('download',{timeout:120000});
 const meta=await page.evaluate(async()=>{
    const {T,scene,camera,bodies}=window.__rustReference();
    const {GLTFExporter}=await import('three/addons/exporters/GLTFExporter.js');
    scene.updateMatrixWorld(true);camera.updateMatrixWorld(true);
    const out=new T.Scene(),v=new T.Vector3(),m=new T.Matrix4(),combined=new T.Matrix4(),c=new T.Color();
    const report={meshes:0,instances:0,skinned:0,skipped:[],artists:bodies.map(b=>b.profile.sex),camera:[...camera.position.toArray(),...camera.quaternion.toArray(),camera.fov]};
    function add(o,matrix,mat){
      const geo=o.geometry.clone();
      if(o.isSkinnedMesh||o.morphTargetInfluences?.some(x=>x!==0)){
        const p=geo.attributes.position;
        for(let i=0;i<p.count;i++){o.getVertexPosition(i,v);p.setXYZ(i,v.x,v.y,v.z);}
        p.needsUpdate=true;geo.morphAttributes={};geo.deleteAttribute('skinIndex');geo.deleteAttribute('skinWeight');geo.computeVertexNormals();
        if(o.isSkinnedMesh)report.skinned++;
      }
      geo.applyMatrix4(matrix);
      const n=new T.Mesh(geo,mat);n.name=o.name||'captured_mesh';out.add(n);report.meshes++;
    }
    scene.traverseVisible(o=>{
      if(!o.isMesh)return;
      const materials=Array.isArray(o.material)?o.material:[o.material];
      if(materials.every(m=>m.visible===false))return;
      if(materials.some(m=>m.isShaderMaterial||m.isRawShaderMaterial)){report.skipped.push({name:o.name||'unnamed',reason:'custom shader'});return;}
      if(o.isInstancedMesh){
        for(let i=0;i<o.count;i++){o.getMatrixAt(i,m);combined.multiplyMatrices(o.matrixWorld,m);let mat=o.material;
          if(o.instanceColor&&!Array.isArray(mat)){o.getColorAt(i,c);mat=mat.clone();if(mat.color)mat.color.multiply(c);}
          add(o,combined,mat);report.instances++;}
      }else add(o,o.matrixWorld,o.material);
    });
    const data=await new GLTFExporter().parseAsync(out,{binary:true,onlyVisible:true});
    const url=URL.createObjectURL(new Blob([data],{type:'model/gltf-binary'}));const a=document.createElement('a');a.href=url;a.download='arena.glb';a.click();
    return report;
 });
 await (await dl).saveAs('assets/arena.glb');
 assert.equal(meta.artists.length,2);assert.ok(meta.skinned>=2&&meta.meshes>20);
 assert.ok(meta.camera.every(Number.isFinite));assert.deepEqual(errors,[]);
 fs.writeFileSync('reports/reference.json',JSON.stringify(meta,null,2));
 fs.writeFileSync('src/reference_camera.rs','pub const CAMERA:[f32;8]=['+meta.camera.map(x=>Number(x).toFixed(9)).join(',')+'];\n');
 console.log('Captured',JSON.stringify(meta));
}finally{await browser.close();}
