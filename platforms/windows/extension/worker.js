"use strict";
importScripts("host-config.js");
const HOST = FULL_DIVE_HOST.name;
let port = null, status = "Not connected", connecting = false;
// Reject a copy loaded in the wrong browser instead of opening the wrong host.
async function detectedBrowser() {
  if (/\bEdg\//.test(navigator.userAgent || "")) return "edge";
  const brands = navigator.userAgentData?.brands || [];
  if (brands.some(b=>b.brand === "Microsoft Edge")) return "edge";
  if (brands.some(b=>b.brand === "Brave")) return "brave";
  if (typeof navigator.brave?.isBrave === "function") {
    try { if (await navigator.brave.isBrave()) return "brave"; }
    catch (_) { return "unknown"; }
  }
  return "chrome";
}
async function connect() {
  if (port || connecting) return;
  connecting = true;
  try {
    const browser = await detectedBrowser();
    if (browser !== FULL_DIVE_HOST.browser) {
      status = "Wrong browser or browser identity unavailable: load the folder for " + FULL_DIVE_HOST.browser;
      return;
    }
    const p = chrome.runtime.connectNative(HOST);
    port = p; status = "Connected to local host";
    p.onDisconnect.addListener(() => {
      if (port !== p) return;
      status = chrome.runtime.lastError?.message || "Disconnected";
      port = null;
    });
    let pending = Promise.resolve();
    p.onMessage.addListener(message => {
      pending = pending.then(async () => {
        let reply;
        try { reply = {id: message.id, ok: true, result: await execute(message.command)}; }
        catch (e) { reply = {id: message.id, ok: false, error: String(e.message || e)}; }
        if (port === p) { try { p.postMessage(reply); } catch (_) {} }
      });
    });
  } catch (e) { status = String(e.message || e); port = null; }
  finally { connecting = false; }
}
chrome.runtime.onInstalled.addListener(() => { connect(); chrome.alarms.create("reconnect",{periodInMinutes:0.5}); });
chrome.runtime.onStartup.addListener(() => { connect(); chrome.alarms.create("reconnect",{periodInMinutes:0.5}); });
chrome.alarms.onAlarm.addListener(a => { if (a.name === "reconnect") connect(); });
chrome.runtime.onMessage.addListener((message,sender,send) => {
  if (sender.id !== chrome.runtime.id) return;
  if (message === "connect") connect();
  send({status,connected:!!port});
});
connect();

function requireText(v, max=20000) {
  if (typeof v !== "string" || !v.trim() || v.length > max) throw new Error("Missing or excessive text.");
  return v;
}
function httpUrl(value) {
  const u = new URL(requireText(value,8192));
  if (!["http:","https:"].includes(u.protocol) || u.username || u.password) throw new Error("Only HTTP(S) navigation without credentials is supported.");
  return u.href;
}
async function windowTabs(){
  const win = await chrome.windows.getLastFocused({windowTypes:["normal"]});
  if (!win || win.type !== "normal") throw new Error("No normal browser window; open " + FULL_DIVE_HOST.browser + " first.");
  const tabs=(await chrome.tabs.query({windowId:win.id})).sort((a,b)=>a.index-b.index);
  const tab=tabs.find(t=>t.active);
  if (!tab) throw new Error("No active browser tab.");
  return {win,tabs,tab};
}
async function activate(tab){
  await chrome.windows.update(tab.windowId,{focused:true});
  await chrome.tabs.update(tab.id,{active:true});
}
async function execute(command){
  if (!command || typeof command.op !== "string") throw new Error("Invalid browser operation.");
  const op=command.op,v=command.value;
  if(op==="bridge_status")return {protocol:1,ready:true,browser:FULL_DIVE_HOST.browser};
  if (op==="focus_browser") {
    const {tab}=await windowTabs();
    await activate(tab);return "Existing browser window activated.";
  }
  if (op==="new_window") {await chrome.windows.create({focused:true});return "New browser window opened.";}
  if (op==="navigate") {
    const url=httpUrl(v);
    let ctx;
    try{ctx=await windowTabs();}catch(_){await chrome.windows.create({url,focused:true});return "Navigation requested in a new window.";}
    await activate(ctx.tab);
    await chrome.tabs.update(ctx.tab.id,{url});return "Navigation requested: "+url;
  }
  if(op==="new_tab"){
    let ctx;
    try{ctx=await windowTabs();}catch(_){await chrome.windows.create({focused:true});return "New browser window opened.";}
    await chrome.tabs.create({windowId:ctx.win.id,active:true});await chrome.windows.update(ctx.win.id,{focused:true});return "New tab opened.";
  }
  if(op==="restore_tab"){
    const closed=await chrome.sessions.getRecentlyClosed({maxResults:25});
    const last=closed.find(c=>c.tab?.sessionId);
    if(!last)throw new Error("No restorable tab found.");
    await chrome.sessions.restore(last.tab.sessionId);return "Last closed tab restored.";
  }
  const {win,tabs,tab}=await windowTabs();
  if(op==="list_tabs")return tabs.map(t=>({number:t.index+1,active:t.active,title:t.title,url:t.url}));
  if(op==="page_info")return {title:tab.title,url:tab.url};
  if(op==="copy_url"){
    if(!tab.url)throw new Error("No current URL.");
    return tab.url;
  }
  if(op==="close_tab"){await chrome.tabs.remove(tab.id);return "Tab closed.";}
  if(op==="next_tab"||op==="previous_tab"){
    const i=(tab.index+(op==="next_tab"?1:-1)+tabs.length)%tabs.length;
    await activate(tabs[i]);return "Switched to tab "+(i+1)+".";
  }
  if(op==="select_tab"){
    if(!Number.isInteger(v)||v<1||v>tabs.length)throw new Error("Tab number does not exist.");
    await activate(tabs[v-1]);return "Selected tab "+v+".";
  }
  if(op==="tab_title"){
    const target=requireText(v).toLowerCase();
    const matches=tabs.filter(t=>(t.title||"").toLowerCase().includes(target));
    if(matches.length!==1)throw new Error("Tab missing or ambiguous: "+matches.length+" matches.");
    await activate(matches[0]);return "Selected "+matches[0].title+".";
  }
  if(op==="back"){await chrome.tabs.goBack(tab.id);return "Back navigation requested.";}
  if(op==="forward"){await chrome.tabs.goForward(tab.id);return "Forward navigation requested.";}
  if(op==="reload"){await chrome.tabs.reload(tab.id);return "Reload requested.";}
  if(op==="zoom"){
    if(![-1,0,1].includes(v))throw new Error("Invalid zoom direction.");
    const levels=[0.25,0.33,0.5,0.67,0.75,0.8,0.9,1,1.1,1.25,1.5,1.75,2,2.5,3,4,5];
    const current=await chrome.tabs.getZoom(tab.id);
    const next=v===0?0:v>0?(levels.find(x=>x>current+0.001)||5):([...levels].reverse().find(x=>x<current-0.001)||0.25);
    await chrome.tabs.setZoom(tab.id,next);return "Zoom: "+Math.round((await chrome.tabs.getZoom(tab.id))*100)+"%.";
  }
  if(op==="site_search"){
    const host=new URL(httpUrl(tab.url)).hostname;
    const q=requireText(v);
    const url=host==="youtube.com"||host.endsWith(".youtube.com")?"https://www.youtube.com/results?search_query="+encodeURIComponent(q):
      host==="wikipedia.org"||host.endsWith(".wikipedia.org")?"https://en.wikipedia.org/wiki/Special:Search?search="+encodeURIComponent(q):
      "https://www.google.com/search?q="+encodeURIComponent("site:"+host+" "+q);
    await chrome.tabs.update(tab.id,{url});return "Site search requested.";
  }
  const allowed=["read_page","inspect_page","click","type_search","type","paste_text","scroll","scroll_edge","key","select_all","copy_selection","find_text","play_result","media","code_block"];
  if(!allowed.includes(op))throw new Error("Unsupported browser operation: "+op);
  if(!/^https?:\/\//i.test(tab.url||""))throw new Error("Open an HTTP(S) page first. Chrome internal pages are not scriptable.");
  if(["click","type_search","type","paste_text","scroll","scroll_edge","key","select_all","find_text","play_result","media"].includes(op))await activate(tab);
  const [answer]=await chrome.scripting.executeScript({target:{tabId:tab.id},func:pageOperation,args:[op,v??null]});
  if(!answer?.result)throw new Error("No page result (page may have navigated). Check the target before repeating.");
  if(!answer.result.ok)throw new Error(answer.result.error);
  return answer.result.value;
}

// All code injected into a page is fixed; user values are data, never evaluated as JS.
async function pageOperation(op,v){
  try{
    const success=value=>({ok:true,value});
    const visible=e=>e instanceof Element && e.getClientRects().length>0 && getComputedStyle(e).visibility!=="hidden" && getComputedStyle(e).display!=="none";
    const text=e=>(e.getAttribute("aria-label")||e.innerText||e.getAttribute("title")||"").trim();
    const controls=()=>Array.from(document.querySelectorAll('a,button,[role="button"],[role="link"],input,textarea,select,[contenteditable="true"]')).filter(visible);
    const editable=e=>e instanceof HTMLTextAreaElement || (e instanceof HTMLInputElement && /^(text|search|email|url|tel|password|number)$/i.test(e.type)) || e?.isContentEditable;
    const ensureEditable=e=>{
      if(!e||!editable(e)||!visible(e)||e.disabled||e.readOnly)throw new Error("No visible editable field is focused.");
      if(e instanceof HTMLInputElement && e.type==="password")throw new Error("Password fields are not automated.");
      return e;
    };
    const exact=(list,desc)=>{if(list.length!==1)throw new Error(desc+" missing or ambiguous: "+list.length+" matches.");return list[0];};
    function edit(e,value,replace){
      ensureEditable(e);
      if(typeof value!=="string"||value.length>100000)throw new Error("Invalid input text.");
      e.focus();
      const before=new InputEvent("beforeinput",{bubbles:true,cancelable:true,inputType:"insertText",data:value});
      if(!e.dispatchEvent(before))throw new Error("Page rejected text input.");
      if(e instanceof HTMLInputElement || e instanceof HTMLTextAreaElement){
        const prev=e.value; let a=replace?0:(e.selectionStart??prev.length), b=replace?prev.length:(e.selectionEnd??prev.length);
        const next=prev.slice(0,a)+value+prev.slice(b);
        const proto=e instanceof HTMLInputElement?HTMLInputElement.prototype:HTMLTextAreaElement.prototype;
        Object.getOwnPropertyDescriptor(proto,"value").set.call(e,next);
        try{e.setSelectionRange(a+value.length,a+value.length);}catch(_){}
      }else{
        const sel=window.getSelection();
        if(replace||!sel.rangeCount||!e.contains(sel.anchorNode)){
          const r=document.createRange();r.selectNodeContents(e);if(!replace)r.collapse(false);sel.removeAllRanges();sel.addRange(r);
        }
        const range=sel.getRangeAt(0);range.deleteContents();
        const node=document.createTextNode(value);range.insertNode(node);range.setStartAfter(node);range.collapse(true);sel.removeAllRanges();sel.addRange(range);
      }
      e.dispatchEvent(new InputEvent("input",{bubbles:true,inputType:"insertText",data:value}));
    }
    switch(op){
      case "read_page":return success((document.body?.innerText||"").slice(0,600));
      case "inspect_page":return success({title:document.title,controls:controls().slice(0,100).map(e=>({tag:e.tagName.toLowerCase(),name:text(e)||e.getAttribute("placeholder")||e.getAttribute("name")||"",role:e.getAttribute("role")||null}))});
      case "click":{
        const target=String(v).trim().toLowerCase();
        if(!target)throw new Error("Enter a control name.");
        const candidates=controls().filter(e=>e.matches('a,button,[role="button"],[role="link"],input[type="button"],input[type="submit"]')&&!e.disabled&&e.getAttribute("aria-disabled")!=="true"&&(text(e)||e.value||"").toLowerCase()===target);
        const el=exact(candidates,"Control");el.scrollIntoView({block:"center"});el.click();return success("Clicked "+v+" (check resulting page).");
      }
      case "type_search":{
        const el=exact([...document.querySelectorAll('input[type="search"],input[name="q"],input[name="search_query"],input[role="searchbox"],input[aria-label*="search" i]')].filter(e=>visible(e)&&!e.disabled&&!e.readOnly),"Search field");
        edit(el,v,true);return success("Search text entered; not submitted.");
      }
      case "type":case "paste_text":edit(document.activeElement,v,false);return success("Text entered; not submitted.");
      case "scroll":if(!Number.isInteger(v)||Math.abs(v)>2000)throw new Error("Invalid scroll distance.");window.scrollBy(0,v);return success("Scroll requested.");
      case "scroll_edge":if(!["top","bottom"].includes(v))throw new Error("Invalid edge.");window.scrollTo(0,v==="top"?0:document.documentElement.scrollHeight);return success("Scroll requested.");
      case "key":{
        const e=document.activeElement;
        if(!["Enter","Escape"].includes(v))throw new Error("Invalid key.");
        const event=new KeyboardEvent("keydown",{key:v,code:v,bubbles:true,cancelable:true});
        const allowed=e.dispatchEvent(event);
        // Synthetic events do not perform browser default actions. Implement only known page actions.
        if(allowed&&v==="Enter"){
          if(e instanceof HTMLTextAreaElement||e.isContentEditable){edit(e,"\n",false);}
          else if(e.matches('button,a,[role="button"],input[type="submit"],input[type="button"]'))e.click();
          else if(e instanceof HTMLInputElement&&e.form){if(e.type==="password")throw new Error("Password form requires manual action.");e.form.requestSubmit();}
        } else if(allowed&&v==="Escape"){
          const dialogs=[...document.querySelectorAll("dialog[open]")];if(dialogs.length===1)dialogs[0].close();
        }
        e.dispatchEvent(new KeyboardEvent("keyup",{key:v,code:v,bubbles:true}));
        return success("Page key event dispatched (browser chrome and some sites require manual keys).");
      }
      case "select_all":{
        const e=document.activeElement;
        if(editable(e)){ensureEditable(e);if(typeof e.select==="function")e.select();else{const r=document.createRange();r.selectNodeContents(e);const sel=window.getSelection();sel.removeAllRanges();sel.addRange(r);}}
        else{const r=document.createRange();r.selectNodeContents(document.body);const sel=window.getSelection();sel.removeAllRanges();sel.addRange(r);}
        return success("Selection requested.");
      }
      case "copy_selection":{
        const e=document.activeElement;
        if(e instanceof HTMLInputElement&&e.type==="password")throw new Error("Password fields are excluded.");
        const selected=(e instanceof HTMLInputElement||e instanceof HTMLTextAreaElement)&&e.selectionStart!=null?e.value.slice(e.selectionStart,e.selectionEnd):window.getSelection()?.toString();
        if(!selected)throw new Error("No selected text.");
        if(selected.length>100000)throw new Error("Selection too large.");
        return success(selected);
      }
      case "find_text":if(typeof v!=="string"||!v.trim())throw new Error("Enter text to find.");return success(window.find(v,false,false,true,false,false,false)?"Match selected.":"No match found.");
      case "media":{
        const el=exact([...document.querySelectorAll("video,audio")].filter(visible),"Media element");
        if(v==="play")await el.play();else if(v==="pause")el.pause();else if(v==="mute"||v==="unmute")el.muted=v==="mute";else throw new Error("Unknown media control.");
        return success("Media: "+v+".");
      }
      case "play_result":{
        if(location.hostname!=="www.youtube.com")throw new Error("Search-result playback is supported on YouTube only.");
        const link=[...document.querySelectorAll('a[href*="/watch?"]')].find(e=>visible(e)&&(e.id==="video-title"||e.id==="video-title-link"));
        if(!link)throw new Error("No visible video result.");link.click();return success("First visible video requested.");
      }
      case "code_block":{
        if(location.hostname!=="chatgpt.com")throw new Error("Open ChatGPT in the active Chrome tab.");
        const messages=[...document.querySelectorAll('[data-message-author-role="assistant"]')];
        const last=messages.at(-1);if(!last)throw new Error("No assistant message found.");
        const blocks=[...last.querySelectorAll("pre code")];
        const i=v===null?blocks.length-1:Number(v)-1;
        if(!Number.isInteger(i)||i<0||i>=blocks.length)throw new Error("Code block not found.");
        const block=blocks[i],code=block.innerText;
        if(!code.trim()||code.length>100000)throw new Error("Code block empty or too large.");
        return success({code,language:block.className||"",index:i+1});
      }
      default:throw new Error("Unsupported operation.");
    }
  }catch(e){return {ok:false,error:String(e.message||e)};}
}
