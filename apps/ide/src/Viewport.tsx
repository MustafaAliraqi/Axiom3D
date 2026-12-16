import { useEffect, useRef } from "react";
import * as THREE from "three";

export type SceneNode = { id:string; name:string; kind:"cube"|"sphere"|"plane"; transform:{translation:[number,number,number];scale:[number,number,number]} };
type Props = { nodes:SceneNode[]; selected:string|null; onSelect:(id:string|null)=>void };

export default function Viewport({nodes,selected,onSelect}:Props) {
  const host=useRef<HTMLDivElement>(null);
  const runtime=useRef<{renderer:THREE.WebGLRenderer;scene:THREE.Scene;camera:THREE.PerspectiveCamera;objects:Map<string,THREE.Mesh>;raycaster:THREE.Raycaster;pointer:THREE.Vector2}|null>(null);

  useEffect(()=>{
    const el=host.current;if(!el)return;
    const scene=new THREE.Scene();scene.background=new THREE.Color("#171a20");
    const camera=new THREE.PerspectiveCamera(48,1,0.1,1000);camera.position.set(7,6,8);camera.lookAt(0,0,0);
    const renderer=new THREE.WebGLRenderer({antialias:true,alpha:false});renderer.setPixelRatio(Math.min(window.devicePixelRatio,2));el.appendChild(renderer.domElement);
    scene.add(new THREE.HemisphereLight(0xffffff,0x303644,2));
    const light=new THREE.DirectionalLight(0xffffff,2);light.position.set(5,8,4);scene.add(light);
    const grid=new THREE.GridHelper(20,20,0x505968,0x303641);scene.add(grid);
    const axes=new THREE.AxesHelper(2);scene.add(axes);
    const raycaster=new THREE.Raycaster(),pointer=new THREE.Vector2();
    const objects=new Map<string,THREE.Mesh>();
    runtime.current={renderer,scene,camera,objects,raycaster,pointer};
    const resize=()=>{const w=Math.max(1,el.clientWidth),h=Math.max(1,el.clientHeight);renderer.setSize(w,h,false);camera.aspect=w/h;camera.updateProjectionMatrix();renderer.render(scene,camera);};
    const observer=new ResizeObserver(resize);observer.observe(el);resize();
    let downX=0,downY=0;
    const onDown=(e:PointerEvent)=>{downX=e.clientX;downY=e.clientY;};
    const onClick=(e:PointerEvent)=>{if(Math.abs(e.clientX-downX)+Math.abs(e.clientY-downY)>5)return;const rect=renderer.domElement.getBoundingClientRect();pointer.x=((e.clientX-rect.left)/rect.width)*2-1;pointer.y=-((e.clientY-rect.top)/rect.height)*2+1;raycaster.setFromCamera(pointer,camera);const hits=raycaster.intersectObjects([...objects.values()],false);onSelect(hits.length?(hits[0].object.userData.nodeId as string):null);};
    renderer.domElement.addEventListener("pointerdown",onDown);renderer.domElement.addEventListener("click",onClick);
    let frame=0;const animate=()=>{frame=requestAnimationFrame(animate);renderer.render(scene,camera);};animate();
    return()=>{cancelAnimationFrame(frame);observer.disconnect();renderer.domElement.removeEventListener("pointerdown",onDown);renderer.domElement.removeEventListener("click",onClick);for(const mesh of objects.values()){mesh.geometry.dispose();(mesh.material as THREE.Material).dispose();}renderer.dispose();el.removeChild(renderer.domElement);runtime.current=null;};
  },[onSelect]);

  useEffect(()=>{
    const r=runtime.current;if(!r)return;
    for(const mesh of r.objects.values()){r.scene.remove(mesh);mesh.geometry.dispose();(mesh.material as THREE.Material).dispose();}
    r.objects.clear();
    for(const node of nodes){
      const geometry=node.kind==="sphere"?new THREE.SphereGeometry(.65,32,20):node.kind==="plane"?new THREE.PlaneGeometry(1.8,1.8):new THREE.BoxGeometry(1.2,1.2,1.2);
      const material=new THREE.MeshStandardMaterial({color:node.id===selected?"#e2a85b":"#8ca5c2",roughness:.72,metalness:.08});
      const mesh=new THREE.Mesh(geometry,material);mesh.position.set(...node.transform.translation);mesh.scale.set(...node.transform.scale);mesh.userData.nodeId=node.id;r.scene.add(mesh);r.objects.set(node.id,mesh);
    }
  },[nodes,selected]);

  return <div className="viewport" ref={host}><div className="viewport-label">PERSPECTIVE · WORLD SPACE</div><div className="viewport-hint">Select an object in the viewport or Scene Explorer</div></div>;
}
