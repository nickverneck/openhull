import {startXR} from "./pkg/xr/runtime.js";
const $=s=>document.querySelector(s);
const params=new URLSearchParams(location.search);
window.xrOptions=Object.fromEntries(params);
const report={options:xrOptions,embedded:params.has("iwer")};
for(const [key,value] of [["preset","0"],["cells","144"]]){
  const menu=$("#"+key);
  const grid={minimal:"80",vr:"144",balanced:"208",desktop:"256",high:"384",research:"512"};
  const selected=params.get(key)??(key==="cells"?grid[params.get("quality")]:null)??value;
  if(key==="cells" && !Array.from(menu.options).some(o=>o.value===selected))menu.add(new Option(selected,selected));
  menu.value=selected;
  menu.onchange=()=>{params.set(key,menu.value);location.search=params};
}
const status=text=>$("#status").textContent=text;
const fail=error=>{console.error(error);status(String(error))};
$("#save").onclick=()=>{
  const a=document.createElement("a");
  a.href=URL.createObjectURL(new Blob([JSON.stringify(report,null,2)],{type:"application/json"}));
  a.download="naval-xr.json";a.click();setTimeout(()=>URL.revokeObjectURL(a.href),2000);
};
const samples=[];
let last,count=0;
function record(ms){
  samples[count++%720]=ms;
  if(count%30)return;
  const sorted=[...samples].sort((a,b)=>a-b);
  const [median,p95,p99]=[.5,.95,.99].map(q=>+sorted[Math.ceil(sorted.length*q)-1].toFixed(2));
  report[report.running?"xrIntervalsMs":"desktopIntervalsMs"]={count,median,p95,p99};
  $("output").value=`${report.running?"XR":"Desktop"} · ${median} ms median · ${p95} ms p95`;
}
async function boot(){
  if(report.embedded)await import("./emulate.js");
  const wasm=await import("./pkg/naval-xr.js");
  await startXR({enter:$("#enter"),leave:$("#exit"),report,status,onError:fail,
    scale:params.get("scale"),space:params.get("space")||"local-floor",debug:params.has("debug"),
    init:async()=>{
      await wasm.default();
      const tick=window.xrTick;
      return (frame,space,layer,t)=>{
        if(last?.xr===!!frame && t>last.t)record(t-last.t);
        else {samples.length=0;count=0;if(frame)report.xrIntervalsMs=null;}
        last={xr:!!frame,t};
        tick(frame,space,layer,t);
      };
    }});
  setInterval(()=>{if($("details").open)$("pre").textContent=JSON.stringify(report,null,2)},500);
}
boot().catch(fail);
window.helmInput={};
for(const name of ["sheet","helm"])$("#"+name).oninput=e=>helmInput[name]=Number(e.target.value);
for(const name of ["view","reset"])$("#"+name).onclick=()=>helmInput[name]=true;
setInterval(()=>{
  const a=window.boat;
  if(!a)return;
  report.vessel=a;
  const selected="ABC".indexOf(a[0]);if(selected>=0 && document.activeElement!==$("#preset"))$("#preset").value=String(selected);
  $("#telemetry").textContent=a;
},200);
