"""Opt-in cloud classification. No page contents, credentials or arbitrary scripts."""
import os, json, re, urllib.request
from diagnostics import event
ACTIONS={'up':('scroll',-600),'down':('scroll',600),'bigger':('zoom_in',None),'smaller':('zoom_out',None),'next':('next_tab',None),'previous':('previous_tab',None),'window':('new_window',None),'tab':('new_tab',None),'back':('back',None),'forward':('forward',None),'reload':('reload',None),'tabs':('list_tabs',None),'page':('page_info',None),'play':('play_result',None)}
def prepare(text):
    if not os.getenv('OPENAI_API_KEY') or not os.getenv('FULLDIVE_API_MODEL'): return None
    if len(text)>300 or not re.match(r'^(?:open|create|start|show|find|scroll|move|go|switch|refresh|reload|zoom|make|increase|decrease|play|list|return|take|give)\b',text,re.I): return None
    if re.search(r"\b(?:not|never|don't|and|then|or|password|secret|token|key|email)\b",text,re.I): return None
    prompt='Classify explicit browser command. Return exactly one label or unknown. Do not guess missing direction or target. Labels: '+', '.join(ACTIONS)+'. Command: '+json.dumps(text)
    payload={'model':os.environ['FULLDIVE_API_MODEL'],'input':prompt,'max_output_tokens':100,'store':False}
    # Deliberately conservative byte-based estimate plus protocol allowance.
    return payload,len(prompt.encode('utf-8'))+64+100

def execute(payload):
    req=urllib.request.Request('https://api.openai.com/v1/responses',data=json.dumps(payload).encode(),headers={'Authorization':'Bearer '+os.environ['OPENAI_API_KEY'],'Content-Type':'application/json'})
    try:
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(req,timeout=8) as r: result=json.loads(r.read(65536))
        usage=result.get('usage') or {}; event('API_USAGE',input_tokens=usage.get('input_tokens'),output_tokens=usage.get('output_tokens'),total_tokens=usage.get('total_tokens'))
        if result.get('status')!='completed': return None
        label=''.join(c.get('text','') for item in result.get('output',[]) if item.get('type')=='message' for c in item.get('content',[]) if c.get('type')=='output_text').strip().lower()
        return ACTIONS.get(label)
    except Exception as exc:
        event('API_FAILED',error_type=type(exc).__name__); return None
