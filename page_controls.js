function pageControls(q) {
  const key = '__fullDiveVisibleTargets';
  const old = window[key];
  function clear() {
    const current = window[key];
    if (!current || current.owner !== 'FullDive') return;
    clearTimeout(current.timer);
    current.host.remove();
    delete window[key];
  }
  if (q.op === 'clear') { clear(); return 'cleared'; }
  const norm = s => s.normalize('NFKD').toLowerCase().replace(/\p{M}/gu,'')
    .replace(/[^\p{L}\p{N}]+/gu,' ').trim();
  function inspect(e) {
    if (!e.isConnected || e.closest('[inert],[aria-hidden=true],[aria-disabled=true]') ||
        e.matches(':disabled,input[type=hidden],input[type=password]')) return null;
    const r = e.getBoundingClientRect();
    const left = Math.max(0,r.left), top = Math.max(0,r.top);
    const w = Math.min(innerWidth,r.right)-left, h = Math.min(innerHeight,r.bottom)-top;
    if (w<3 || h<3 || getComputedStyle(e).visibility !== 'visible') return null;
    for (let p=e; p; p=p.parentElement) if (+getComputedStyle(p).opacity===0) return null;
    if (!e.contains(document.elementFromPoint(left+w/2,top+h/2))) return null;
    const link = e.matches('a[href],[role=link]');
    let url;
    if (e.matches('a[href]')) {
      try { url=new URL(e.href,location.href); } catch { return null; }
      if (!['http:','https:'].includes(url.protocol) || e.hasAttribute('download')) return null;
    }
    const field = e.matches('input:not([type=submit],[type=button],[type=checkbox],[type=radio]),textarea,select,[contenteditable=true],[role=textbox],[role=searchbox]');
    let kind = link?'link':field?'field':'button';
    if (url && url.origin===location.origin) {
      if (/(^|\.)youtube\.com$/.test(url.hostname) &&
          (url.pathname==='/watch' && url.searchParams.has('v') || url.pathname.startsWith('/shorts/'))) kind='video';
      if (['chatgpt.com','chat.openai.com'].includes(url.hostname) && /\/c\/[^/]+/.test(url.pathname)) kind='conversation';
    }
    const labels = [e.innerText,e.getAttribute('title'),e.getAttribute('aria-label'),
      e.getAttribute('placeholder'),e.querySelector('img')?.alt].filter(Boolean).map(norm).filter(Boolean);
    const search = field && (e.matches('input[type=search],[role=searchbox],[name=q],[name=search_query]') ||
      labels.some(s=>s.includes('search')));
    return {e,kind,link,search,labels,href:url?.href||'',left,top,w,h,
      signature:JSON.stringify([kind,labels,url?.href,e.getAttribute('type')])};
  }
  function valid() {
    return old && old.owner==='FullDive' && old.session===q.session && old.token===q.previous &&
      old.url===location.href && old.host.isConnected && Date.now()<old.until;
  }
  function fresh(item) {
    const now=inspect(item.e);
    return now && now.signature===item.signature && Math.abs(now.top-item.top)<4 &&
      Math.abs(now.left-item.left)<4 && Math.abs(now.w-item.w)<4 && Math.abs(now.h-item.h)<4 ? now:null;
  }
  function activate(item) {
    clear();
    if (item.kind==='field') item.e.focus();
    else item.e.click();
    return 'clicked';
  }
  function display(items, status, selected=-1) {
    clear();
    if (!items.length) return 'missing';
    items=items.slice(0,50);
    const host=document.createElement('div');
    host.style.cssText='all:initial!important;position:fixed!important;inset:0!important;pointer-events:none!important;z-index:2147483647!important';
    const root=host.attachShadow({mode:'closed'});
    items.forEach(({left,top,w,h},i)=>{
      const frame=document.createElement('div');
      const color=i===selected?'#ffce48':'#27e3dc';
      frame.style.cssText='position:absolute;box-sizing:border-box;pointer-events:none;border:2px solid '+color+
        ';border-radius:5px;left:'+left+'px;top:'+top+'px;width:'+w+'px;height:'+h+'px';
      const badge=document.createElement('span');
      badge.style.cssText='position:absolute;top:-2px;left:-2px;background:'+color+
        ';color:#071524;font:bold 14px/20px system-ui;padding:0 5px;border-radius:4px;box-shadow:0 1px 5px #0008';
      badge.textContent=String(i+1);
      frame.append(badge); root.append(frame);
    });
    document.documentElement.append(host);
    const state={owner:'FullDive',session:q.session,token:q.token,url:location.href,host,items,selected,until:Date.now()+30000};
    window[key]=state;
    state.timer=setTimeout(()=>{if(window[key]===state) clear();},30000);
    return status;
  }
  if (q.op==='use'||q.op==='mark') {
    if (!valid()) { clear(); return 'stale'; }
    const i=q.index===-1?old.selected:q.index-1;
    if (!old.items[i]) return 'invalid';
    const item=fresh(old.items[i]);
    if (!item) {clear();return 'stale';}
    return q.op==='mark'?display(old.items,'marked',i):activate(item);
  }
  let items;
  if(q.kind==='recent') {
    if(!valid()) {clear();return 'stale';}
    items=old.items.map(fresh);
    if(items.some(x=>!x)){clear();return 'stale';}
  } else {
    clear();
    items=[];
    const seen=new Map();
    for(const e of document.querySelectorAll('a[href],button,input,textarea,select,[role=link],[role=button],[role=searchbox],[role=textbox],[contenteditable=true]')) {
      const x=inspect(e);
      if(!x || !(q.kind==='all'||x.kind===q.kind||q.kind==='link'&&x.link||q.kind==='search'&&x.search)) continue;
      if(['video','conversation'].includes(x.kind)) {
        const u=new URL(x.href), id=u.pathname==='\/watch'?u.searchParams.get('v'):u.pathname;
        if(seen.has(id)) {
          const i=seen.get(id);
          if(x.labels.length && (!items[i].labels.length || e.innerText.trim())) items[i]=x;
          continue;
        }
        seen.set(id,items.length);
      }
      items.push(x);
    }
    items.sort((a,b)=>a.top-b.top||a.left-b.left);
  }
  if(q.op==='show') return display(items,'shown');
  const title=norm(q.title);
  if(!title || title.length>180) return 'missing';
  // Edit distance is for suggestions only. Never act on an approximate title.
  function near(label) {
    if(title.length<4 || Math.abs(label.length-title.length)>3) return false;
    let row=Array.from({length:title.length+1},(_,i)=>i);
    for(const c of label) {
      const next=[row[0]+1];
      for(let i=1;i<=title.length;i++) next.push(Math.min(next[i-1]+1,row[i]+1,row[i-1]+(c!==title[i-1])));
      row=next;
    }
    return row[title.length]<=Math.min(3,Math.floor(title.length/4));
  }
  const exact=items.filter(x=>x.labels.includes(title));
  const partial=items.filter(x=>x.labels.some(s=>(' '+s+' ').includes(' '+title+' ')));
  const matches=exact.length?exact:partial.length?partial:items.filter(x=>x.labels.some(near));
  if(!matches.length) {clear();return 'missing';}
  if(matches.length===1 && (exact.length || (partial.length && title.length>=4 && matches[0].link))) {
    if(q.op==='preview') return display(matches,'marked',0);
    return activate(matches[0]);
  }
  return display(matches,'choose');
}
