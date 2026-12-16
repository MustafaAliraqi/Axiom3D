import { useCallback, useMemo, useState } from "react";
import Viewport, { type SceneNode } from "./Viewport";

type Snapshot={label:string;nodes:SceneNode[];at:string};
const initial:SceneNode[]=[
 {id:"node-cube",name:"Cube",kind:"cube",transform:{translation:[0,0.6,0],scale:[1,1,1]}},
 {id:"node-sphere",name:"Sphere",kind:"sphere",transform:{translation:[2,0.65,0],scale:[1,1,1]}}
];
const clone=(v:SceneNode[])=>JSON.parse(JSON.stringify(v)) as SceneNode[];

export default function App(){
 const [nodes,setNodes]=useState<SceneNode[]>(initial);const [selected,setSelected]=useState<string|null>("node-cube");
 const [history,setHistory]=useState<Snapshot[]>([{label:"Initial scene",nodes:clone(initial),at:new Date().toLocaleTimeString()}]);
 const [chat,setChat]=useState<{role:"system"|"user";text:string}[]>([{role:"system",text:"Local scene commands are enabled. No model provider is connected yet."}]);
 const [prompt,setPrompt]=useState("");const [code,setCode]=useState(JSON.stringify({schema_version:1,nodes:initial},null,2));const [codeError,setCodeError]=useState("");const [scriptCode,setScriptCode]=useState("# Axiom3D project script\n# Scripts are editable/exportable but not executed by the UI.\n\n# Use the Blender or Godot adapter SDK from a trusted host.\n");
 const [tab,setTab]=useState<"inspector"|"code"|"script"|"history">("inspector");
 const active=nodes.find(n=>n.id===selected)??null;
 const pushHistory=useCallback((label:string,next:SceneNode[])=>setHistory(h=>[...h,{label,nodes:clone(next),at:new Date().toLocaleTimeString()}]),[]);
 const commit=(next:SceneNode[],label:string)=>{setNodes(next);setCode(JSON.stringify({schema_version:1,nodes:next},null,2));pushHistory(label,next);};
 const updateAxis=(axis:0|1|2,value:number)=>{if(!active||!Number.isFinite(value))return;const next=clone(nodes);const n=next.find(x=>x.id===active.id)!;n.transform.translation[axis]=value;commit(next,"Move "+n.name);};
 const runCommand=()=>{
  const raw=prompt.trim();if(!raw)return;setChat(c=>[...c,{role:"user",text:raw}]);const parts=raw.split(/\s+/);const verb=parts[0]?.toLowerCase();let reply="Command not recognized. Try: add cube NAME, add sphere NAME, move NAME X Y Z, or delete NAME.";
  if(verb==="add"&&(parts[1]==="cube"||parts[1]==="sphere"||parts[1]==="plane")){
   const name=parts.slice(2).join(" ")||parts[1];const id="node-"+crypto.randomUUID();const next=[...clone(nodes),{id,name,kind:parts[1] as SceneNode["kind"],transform:{translation:[0,0.6,0] as [number,number,number],scale:[1,1,1] as [number,number,number]}}];commit(next,"Add "+name);setSelected(id);reply="Created "+name+".";
  }else if(verb==="move"&&parts.length===5){
   const target=nodes.find(n=>n.name.toLowerCase()===parts[1].toLowerCase());const xyz=parts.slice(2).map(Number);
   if(target&&xyz.every(Number.isFinite)){const next=clone(nodes);const n=next.find(x=>x.id===target.id)!;n.transform.translation=xyz as [number,number,number];commit(next,"Move "+n.name);setSelected(n.id);reply="Moved "+n.name+" to "+xyz.join(", ")+".";
   }else reply="Move failed: object name or numeric coordinates are invalid.";
  }else if(verb==="delete"&&parts.length>=2){
   const target=nodes.find(n=>n.name.toLowerCase()===parts.slice(1).join(" ").toLowerCase());if(target){const next=nodes.filter(n=>n.id!==target.id);commit(next,"Delete "+target.name);setSelected(null);reply="Deleted "+target.name+".";}else reply="No object with that name.";
  }
  setChat(c=>[...c,{role:"system",text:reply}]);setPrompt("");
 };
 const applyCode=()=>{try{const parsed=JSON.parse(code);if(!Array.isArray(parsed.nodes)||parsed.nodes.some((n:SceneNode)=>!n.id||!n.name||!n.transform))throw new Error("Expected { nodes: [...] } with id, name and transform.");commit(parsed.nodes,"Apply scene JSON");setCodeError("");}catch(e){setCodeError(e instanceof Error?e.message:"Invalid JSON");}};
 const restore=(snapshot:Snapshot)=>{commit(clone(snapshot.nodes),"Restore: "+snapshot.label);setTab("inspector");};
 const diff=useMemo(()=>{if(history.length<2)return "No previous revision.";const prev=history[history.length-2].nodes;const changes:string[]=[];for(const n of nodes){const p=prev.find(x=>x.id===n.id);if(!p)changes.push("Added "+n.name);else if(JSON.stringify(p.transform)!==JSON.stringify(n.transform))changes.push("Transform changed: "+n.name);}for(const p of prev)if(!nodes.some(n=>n.id===p.id))changes.push("Removed "+p.name);return changes.length?changes.join("\n"):"No geometric or structural changes.";},[history,nodes]);
 return <main className="app-shell">
  <header className="topbar"><div className="brand-mark">A</div><div className="brand">Axiom<span>3D</span></div><div className="project-name">Untitled Project <small>LOCAL SESSION</small></div><div className="top-spacer"/><span className="status-dot"/> <span className="status-text">Local engine</span><button className="top-button" onClick={()=>{const blob=new Blob([JSON.stringify({schema_version:1,nodes},null,2)],{type:"application/json"});const url=URL.createObjectURL(blob);const a=document.createElement("a");a.href=url;a.download="axiom-scene.json";a.click();URL.revokeObjectURL(url);}}>Export Scene</button></header>
  <section className="workspace">
   <aside className="panel explorer"><div className="panel-heading">SCENE EXPLORER <span>{nodes.length}</span></div><div className="tree-root">▾ Scene</div>{nodes.map(n=><button key={n.id} className={"tree-item "+(selected===n.id?"selected":"")} onClick={()=>setSelected(n.id)}><span className="tree-icon">{n.kind==="sphere"?"◉":n.kind==="plane"?"▱":"◇"}</span>{n.name}<span className="tree-kind">{n.kind}</span></button>)}<div className="explorer-footer">Hybrid scene · local preview</div></aside>
   <section className="center-column"><div className="tabbar"><span className="tab active">Viewport</span><span className="tab">Scene view</span><span className="tab muted">No render job</span></div><Viewport nodes={nodes} selected={selected} onSelect={setSelected}/><section className="chat-panel"><div className="chat-head"><strong>Agent Console</strong><span>DETERMINISTIC LOCAL COMMANDS · NO PROVIDER</span></div><div className="chat-log">{chat.map((m,i)=><div className={"chat-line "+m.role} key={i}><span>{m.role==="user"?"YOU":"AXIOM"}</span><p>{m.text}</p></div>)}</div><div className="chat-input"><input value={prompt} onChange={e=>setPrompt(e.target.value)} onKeyDown={e=>{if(e.key==="Enter")runCommand();}} placeholder="Try: add cube Gear, move Cube 1 2 0"/><button onClick={runCommand}>Run</button></div></section></section>
   <aside className="panel inspector"><div className="panel-heading">INSPECTOR</div><div className="side-tabs"><button className={tab==="inspector"?"on":""} onClick={()=>setTab("inspector")}>Properties</button><button className={tab==="code"?"on":""} onClick={()=>setTab("code")}>Scene</button><button className={tab==="script"?"on":""} onClick={()=>setTab("script")}>Code</button><button className={tab==="history"?"on":""} onClick={()=>setTab("history")}>History</button></div>
    {tab==="inspector"&&<>{active?<><div className="object-title"><span className="object-glyph">◇</span><div><strong>{active.name}</strong><small>{active.kind.toUpperCase()} · {active.id}</small></div></div><div className="section-label">TRANSFORM · WORLD SPACE</div><div className="field-label">Position</div><div className="axis-fields">{(["X","Y","Z"] as const).map((axis,i)=><label key={axis}><span>{axis}</span><input type="number" step="0.1" value={active.transform.translation[i]} onChange={e=>updateAxis(i as 0|1|2,Number(e.target.value))}/></label>)}</div><div className="section-label">REPRESENTATION</div><div className="info-row"><span>Primary</span><strong>Procedural {active.kind}</strong></div><div className="info-row"><span>Geometry kernel</span><strong>Viewport primitive</strong></div><p className="notice">This preview primitive is not yet an Axiom geometry asset.</p></>:<p className="empty">Select an object to inspect its properties.</p>}</>}
    {tab==="code"&&<div className="code-panel"><textarea spellCheck={false} value={code} onChange={e=>setCode(e.target.value)}/>{codeError&&<p className="error">{codeError}</p>}<button className="wide-button" onClick={applyCode}>Apply Scene JSON</button></div>}
    {tab==="script"&&<div className="code-panel"><textarea spellCheck={false} value={scriptCode} onChange={e=>setScriptCode(e.target.value)}/><p className="notice">Script execution is disabled. Export source for review or run it only through a trusted, permission-scoped adapter host.</p><button className="wide-button" onClick={()=>{const blob=new Blob([scriptCode],{type:"text/plain"});const url=URL.createObjectURL(blob);const a=document.createElement("a");a.href=url;a.download="axiom-project.py";a.click();URL.revokeObjectURL(url);}}>Export Script</button></div>}{tab==="history"&&<div className="history-panel"><div className="section-label">CURRENT DIFF</div><pre className="diff">{diff}</pre><div className="section-label">REVISIONS</div>{history.slice().reverse().map((h,i)=><button className="history-item" key={i} onClick={()=>restore(h)}><strong>{h.label}</strong><small>{h.at} · {h.nodes.length} objects</small></button>)}</div>}
   </aside>
  </section>
  <footer className="statusbar"><span>SCENE REVISION {history.length-1}</span><span>{nodes.length} OBJECTS</span><span>WORLD: RIGHT-HANDED · Z-UP CONTRACT PENDING HOST MAPPING</span><span className="status-right">PHASE 6 UI FOUNDATION</span></footer>
 </main>;
}
