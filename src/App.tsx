import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { FolderOpen, FolderPlus, MoreHorizontal, Pencil, Pin, PinOff, ListMinus, Trash2 } from "lucide-react";
import { version } from "../package.json";
import { projectNameError } from "./projectName";
import "./App.css";

type Project = {path:string; pinned:boolean; available:boolean; lastModifiedAt:number; lastOpenedAt:number};
type Modal = {kind:"create"} | {kind:"error";message:string} | {kind:"delete"|"remove";project:Project};
const title = (path:string) => path.split(/[\\/]/).pop() || path;

export default function App() {
  const [rows,setRows]=useState<Project[]>([]);
  const [opened,setOpened]=useState("");
  const [modal,setModal]=useState<Modal|null>(null);
  const [menu,setMenu]=useState<{project:Project;x:number;y:number}|null>(null);
  const [editing,setEditing]=useState("");
  const [name,setName]=useState("");
  const [busy,setBusy]=useState(false);
  const guard=useRef(false);
  const dialog=useRef<HTMLDialogElement>(null);
  const menuBox=useRef<HTMLDivElement>(null);
  const error=projectNameError(name);
  const refresh=async()=>setRows(await invoke<Project[]>("projects"));
  useEffect(()=>{void refresh().catch(e=>setModal({kind:"error",message:String(e)}))},[]);
  useEffect(()=>{if(modal && !dialog.current?.open)dialog.current?.showModal();if(!modal)dialog.current?.close()},[modal]);
  useEffect(()=>{
    if(!menu)return;
    menuBox.current?.querySelector("button")?.focus();
    function outside(e:PointerEvent){if(!menuBox.current?.contains(e.target as Node))setMenu(null)}
    function escape(e:KeyboardEvent){if(e.key==="Escape")setMenu(null)}
    document.addEventListener("pointerdown",outside);document.addEventListener("keydown",escape);
    return ()=>{document.removeEventListener("pointerdown",outside);document.removeEventListener("keydown",escape)};
  },[menu]);
  async function run(operation:()=>Promise<void>){
    if(guard.current)return;
    guard.current=true;setBusy(true);setMenu(null);
    try {await operation();await refresh()} catch(e){setModal({kind:"error",message:String(e)});try{await refresh()}catch{/* Keep the original error visible. */}}
    finally{guard.current=false;setBusy(false)}
  }
  function select(projectName:string|null){void run(async()=>{
    setModal(null);
    const path=await invoke<string|null>("select_project",{name:projectName});
    if(path)setOpened(path);
  })}
  function act(project:Project,action:string){void run(async()=>{
    setModal(null);await invoke("project_action",{path:project.path,action,name:action==="rename"?name:null});
    if(action==="open")setOpened(project.path);
    if(action==="rename")setEditing("");
  })}
  function section(pinned:boolean){
    const entries=rows.filter(p=>p.pinned===pinned).sort((a,b)=>b.lastOpenedAt-a.lastOpenedAt);
    if(!entries.length)return null;
    return <section><h2>{pinned?"置顶项目":"最近项目"}</h2>{entries.map(p=><article key={p.path}>
      {editing===p.path?<form className="rename" onSubmit={e=>{e.preventDefault();if(!error)act(p,"rename")}}>
        <input aria-label="新项目名称" autoFocus value={name} onChange={e=>setName(e.target.value)} onKeyDown={e=>{if(e.key==="Escape")setEditing("")}}/>
        <button disabled={!!error||busy}>确定</button><button type="button" onClick={()=>setEditing("")}>取消</button>{error&&<span role="status">{error}</span>}</form>:<>
        <button className="entry" disabled={!p.available||busy} title={p.path} onClick={()=>act(p,"open")}><strong>{title(p.path)}</strong><small>{p.available?new Date(p.lastModifiedAt).toLocaleString():"项目不可用"}</small></button>
        <button aria-label={title(p.path)+" 的更多操作"} disabled={busy} onClick={e=>{const r=e.currentTarget.getBoundingClientRect();setMenu({project:p,x:Math.max(4,r.right-210),y:Math.max(4,Math.min(r.bottom,window.innerHeight-220))})}}><MoreHorizontal size={18}/></button></>}
    </article>)}</section>
  }
  return <main>
    {opened?<section className="workspace"><h1>{title(opened)}</h1><p>项目已打开</p><button onClick={()=>{setOpened("");void run(async()=>{})}}>返回项目列表</button></section>:<>
    <header><svg viewBox="0 0 120 100" width="120" height="100" aria-hidden="true" fill="none" stroke="currentColor"><circle cx="60" cy="50" r="34"/><ellipse cx="60" cy="50" rx="53" ry="16" transform="rotate(-28 60 50)"/><ellipse cx="60" cy="50" rx="15" ry="34" transform="rotate(-28 60 50)"/><circle cx="60" cy="50" r="3" fill="currentColor"/></svg><h1>AstroGraphia</h1><small>v{version}</small></header>
    <nav aria-label="项目操作"><button disabled={busy} onClick={()=>{setEditing("");setName("");setModal({kind:"create"})}}><FolderPlus size={17}/>创建项目</button><button disabled={busy} onClick={()=>select(null)}><FolderOpen size={17}/>打开已有项目</button></nav>
    <div className="projects" onScroll={()=>setMenu(null)}>{section(true)}{section(false)}</div></>}
    {menu&&<div className="context" ref={menuBox} style={{left:menu.x,top:menu.y}} onBlur={e=>{if(!e.currentTarget.contains(e.relatedTarget))setMenu(null)}}>
      {menu.project.available&&<><button onClick={()=>act(menu.project,"folder")}><FolderOpen/>打开所在文件夹</button><button onClick={()=>{setEditing(menu.project.path);setName(title(menu.project.path));setMenu(null)}}><Pencil/>重命名</button><button onClick={()=>act(menu.project,"pin")}>{menu.project.pinned?<PinOff/>:<Pin/>}{menu.project.pinned?"取消置顶":"置顶"}</button></>}
      <button onClick={()=>{setModal({kind:"remove",project:menu.project});setMenu(null)}}><ListMinus/>从项目列表中移除</button>
      {menu.project.available&&<button className="danger" onClick={()=>{setModal({kind:"delete",project:menu.project});setMenu(null)}}><Trash2/>删除项目</button>}
    </div>}
    <dialog ref={dialog} aria-labelledby="dialog-title" onCancel={()=>setModal(null)}>
      {modal?.kind==="create"?<form onSubmit={e=>{e.preventDefault();if(!error)select(name)}}><h2 id="dialog-title"><label htmlFor="project-name">请输入项目名称</label></h2><input autoFocus id="project-name" value={name} onChange={e=>setName(e.target.value)} aria-describedby="name-error"/><p id="name-error" aria-live="polite">{error}</p><footer><button disabled={!!error||busy}>确定</button><button type="button" onClick={()=>setModal(null)}>取消</button></footer></form>:
      modal?.kind==="error"?<><h2 id="dialog-title">操作失败</h2><p>{modal.message}</p><button onClick={()=>setModal(null)}>关闭</button></>:
      modal&&<><h2 id="dialog-title">{modal.kind==="delete"?"删除项目":"从项目列表中移除"}「{title(modal.project.path)}」？</h2><p>{modal.kind==="delete"?"此操作会将项目及其本地文件移动至系统回收站。":"此操作不会删除项目的本地文件。"}</p><footer><button autoFocus onClick={()=>setModal(null)}>取消</button><button onClick={()=>act(modal.project,modal.kind)}>确定</button></footer></>}
    </dialog>
  </main>
}

