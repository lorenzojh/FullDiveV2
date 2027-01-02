"""Optional Ollama fallback. Disabled by default; only loopback, fixed actions."""
import os,json,re,urllib.request
from diagnostics import event
ALLOWED={'scroll_up':('scroll',-600),'scroll_down':('scroll',600),'zoom_in':('zoom_in',None),'zoom_out':('zoom_out',None),'list_tabs':('list_tabs',None),'page_info':('page_info',None)}
def parse(text):
    model=os.getenv('FULLDIVE_LOCAL_MODEL','')
    if not model or not re.match(r'^(?:show|scroll|move|zoom|tell|make|list|increase|decrease)\b',text,re.I): return None
    if re.search(r"\b(?:not|never|don't|stop|and|then|or)\b",text,re.I): return None
    try:
        prompt='Classify a browser command. Return JSON with key intent, value one of '+', '.join(ALLOWED)+', or unknown. Never infer missing intent. Input: '+json.dumps(text[:300])
        data=json.dumps({'model':model,'prompt':prompt,'stream':False,'format':'json','keep_alive':0,'options':{'num_ctx':512,'num_predict':24,'temperature':0}}).encode()
        req=urllib.request.Request('http://127.0.0.1:11434/api/generate',data=data,headers={'Content-Type':'application/json'})
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(req,timeout=3) as r: result=json.loads(r.read(65536))
        intent=json.loads(result['response']).get('intent'); event('LOCAL_INTENT',intent=intent,tokens=0)
        return ALLOWED.get(intent)
    except Exception: return None
