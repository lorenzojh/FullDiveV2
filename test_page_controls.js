// Run with node test_page_controls.js. Simulates the DOM without network access.
const assert=require('node:assert/strict');
const controls=require('node:vm').runInThisContext('('+require('node:fs').readFileSync(__dirname+'/page_controls.js','utf8')+')');
let hits=[], rows=[], timer;
global.window=global;
global.innerWidth=900; global.innerHeight=500;
global.getComputedStyle=()=>({visibility:'visible',opacity:1});
global.setTimeout=(fn,ms)=>{assert.equal(ms,30000);timer=fn;};
function element(innerText,href,top) {
  return {innerText,href,top,style:{},append(){},attachShadow(){return this;},remove(){this.isConnected=false;},
    hasAttribute:()=>false,closest:()=>null,getAttribute:()=>null,querySelector:()=>null,isConnected:true,
    matches:s=>s.startsWith('a['),contains(e){return e===this;},
    getBoundingClientRect(){return {left:0,right:150,top:this.top,bottom:this.top+20};},
    click(){hits.push(innerText);}};
}
global.document={documentElement:element(),createElement:()=>element(),
  elementFromPoint:(x,y)=>rows.find(r=>r.top+10===y),querySelectorAll:()=>rows};
global.location=new URL('https://www.youtube.com/results');
rows=[element('Space Station','/watch?v=1',20),element('Space Science','/watch?v=2',60)];
let token=0;
function test(req,want) {
  const result=controls({...req,session:'test',previous:token,token:token+1});
  if(['shown','choose','marked'].includes(result)) token++;
  assert.equal(result,want);
}
const show={op:'show',kind:'video'}, find={op:'find',kind:'video'};
test(show,'shown');
test({op:'mark',index:2},'marked');
test({op:'use',index:-1},'clicked');
test({...find,title:'space station'},'clicked');
test({...find,title:'space'},'choose');
test({op:'use',index:2},'clicked');
test({...find,title:'space staton'},'choose');
assert.deepEqual(hits,['Space Science','Space Station','Space Science']);
test({op:'use',index:1},'clicked');
test(show,'shown');rows[0].href='/watch?v=9';test({op:'use',index:1},'stale');
test(show,'shown');rows[1].top+=30;test({op:'use',index:2},'stale');
test(show,'shown');timer();test({op:'use',index:1},'stale');
global.location=new URL('https://chatgpt.com/');
rows=[element('FullDive Voice Processing','/c/123',20),element('Other','/c/456',60)];
test({op:'show',kind:'conversation'},'shown');
test({op:'find',kind:'recent',title:'fulldive'},'clicked');
test({op:'find',kind:'conversation',title:'fulldive voice processing'},'clicked');
test({op:'show',kind:'link'},'shown');test({op:'clear'},'cleared');
test({op:'use',index:1},'stale');
assert.equal(hits.length,6);
console.log('Page controls simulated DOM checks passed');
