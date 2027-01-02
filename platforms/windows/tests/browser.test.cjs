// Node is only needed for these developer tests, not for the installed app.
const {test}=require("node:test");
const assert=require("node:assert/strict");
const vm=require("node:vm");
const fs=require("node:fs");
const worker=fs.readFileSync(require("node:path").join(__dirname,"../extension/worker.js"),"utf8");
function mock(){
 const event={addListener(){}};
 let tabs=[{id:1,windowId:7,index:0,title:"Docs",url:"https://github.com/x",active:true},{id:2,windowId:7,index:1,title:"Videos",url:"https://www.youtube.com/",active:false}];
 let operations=[];
 const chrome={
  runtime:{connectNative(){return{onDisconnect:event,onMessage:event}},onInstalled:event,onStartup:event,onMessage:event},
  alarms:{onAlarm:event,create(){}},
  windows:{getLastFocused:async()=>({id:7,type:"normal"}),update:async(...a)=>operations.push(["window",...a]),create:async(a)=>operations.push(["newWindow",a])},
  tabs:{query:async()=>tabs,update:async(id,options)=>operations.push(["update",id,options]),create:async(o)=>operations.push(["create",o]),remove:async(id)=>operations.push(["remove",id]),getZoom:async()=>1,setZoom:async(...args)=>operations.push(["zoom",...args]),reload:async(id)=>operations.push(["reload",id]),goBack:async(id)=>operations.push(["back",id]),goForward:async(id)=>operations.push(["forward",id])},
  sessions:{getRecentlyClosed:async()=>[{tab:{sessionId:"x"}}],restore:async(id)=>operations.push(["restore",id])},
  scripting:{executeScript:async(spec)=>{operations.push(["page",spec.args]);return [{result:{ok:true,value:"done"}}]}}
 };
 const context=vm.createContext({chrome,URL,console});
 vm.runInContext(worker,context);
 return {execute:context.execute,operations,tabs};
}
test("tab listing and unique selection",async()=>{
 const m=mock();
 assert.equal((await m.execute({op:"list_tabs"})).length,2);
 await m.execute({op:"tab_title",value:"videos"});
 assert.equal(m.operations.at(-1)[1],2);
 await assert.rejects(m.execute({op:"tab_title",value:"missing"}),/ambiguous/);
 await assert.rejects(m.execute({op:"select_tab",value:3}),/does not exist/);
});
test("safe URL handling and site search",async()=>{
 const m=mock();
 await assert.rejects(m.execute({op:"navigate",value:"javascript:alert(1)"}),/HTTP/);
 await assert.rejects(m.execute({op:"navigate",value:"https://user@example.com/"}),/credentials/);
 await m.execute({op:"site_search",value:"rust & windows"});
 const url=new URL(m.operations.at(-1)[2].url);
 assert.equal(url.searchParams.get("q"),"site:github.com rust & windows");
});
test("page operation uses data not evaluated script",async()=>{
 const m=mock();
 const text='hello"; throw Error("not code")';
 assert.equal(await m.execute({op:"type",value:text}),"done");
 assert.equal(m.operations.at(-1)[1][1],text);
 await assert.rejects(m.execute({op:"eval",value:"x"}),/Unsupported/);
});
test("restores and closes tabs",async()=>{
 const m=mock(); await m.execute({op:"restore_tab"});
 assert.equal(m.operations.at(-1)[0],"restore");
 await m.execute({op:"close_tab"});assert.equal(m.operations.at(-1)[0],"remove");
});

test("bridge status is read-only and has no tab dependency",async()=>{
 const m=mock();
 m.tabs.length=0;
 const health=await m.execute({op:"bridge_status"});
 assert.equal(health.protocol,1);
 assert.equal(health.ready,true);
 assert.equal(m.operations.length,0);
});
