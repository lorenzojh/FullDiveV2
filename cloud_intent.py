"""Opt-in DeepSeek classification; credentials retrieved only after approval."""
import os, json, re, urllib.request, urllib.error, subprocess, getpass
from diagnostics import event
ACTIONS={'up':('scroll',-600),'down':('scroll',600),'bigger':('zoom_in',None),'smaller':('zoom_out',None),'next':('next_tab',None),'previous':('previous_tab',None),'window':('new_window',None),'tab':('new_tab',None),'back':('back',None),'forward':('forward',None),'reload':('reload',None),'tabs':('list_tabs',None),'page':('page_info',None),'play':('play_result',None)}
def prepare(text):
    if os.getenv('FULLDIVE_CLOUD','0') != '1':
        event('API_DISABLED'); return None
    if len(text)>300 or not re.match(r'^(?:open|create|start|show|find|scroll|keep|move|go|switch|refresh|reload|zoom|make|increase|decrease|play|list|return|take|give)\b',text,re.I):
        event('API_SKIPPED_FILTER'); return None
    if re.search(r"\b(?:not|never|don't|and|then|or|password|secret|token|key|email)\b",text,re.I):
        event('API_SKIPPED_FILTER'); return None
    prompt='Classify explicit browser command. Return exactly one label or unknown. Do not guess missing direction or target. Labels: '+', '.join(ACTIONS)+'. Command: '+json.dumps(text)
    payload={'model':os.getenv('FULLDIVE_API_MODEL','deepseek-flash'),'messages':[{'role':'user','content':prompt}],'thinking':{'type':'disabled'},'max_tokens':100,'temperature':0,'stream':False}
    return payload,len(prompt.encode('utf-8'))+64+100

def retrieve_key():
    r=subprocess.run(['/usr/bin/security','find-generic-password','-a',getpass.getuser(),'-s','FullDive-DeepSeek','-w'],capture_output=True,text=True,timeout=30)
    if r.returncode or not r.stdout.strip(): raise RuntimeError('Keychain retrieval failed')
    return r.stdout.strip()

def execute(payload):
    try:
        key=retrieve_key()
        req=urllib.request.Request('https://api.deepseek.com/chat/completions',data=json.dumps(payload).encode(),headers={'Authorization':'Bearer '+key,'Content-Type':'application/json'})
        event('API_REQUEST_SENT',provider='deepseek')
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(req,timeout=8) as r: result=json.loads(r.read(65536))
        usage=result.get('usage') or {}; event('API_USAGE',input_tokens=usage.get('prompt_tokens'),output_tokens=usage.get('completion_tokens'),total_tokens=usage.get('total_tokens'))
        choice=result['choices'][0]
        if choice.get('finish_reason')!='stop': return None
        label=choice['message']['content'].strip().lower()
        action=ACTIONS.get(label); event('API_RESOLVED',matched=bool(action)); return action
    except urllib.error.HTTPError as exc:
        event('API_FAILED',error_type='HTTPError',status=exc.code); return None
    except Exception as exc:
        event('API_FAILED',error_type=type(exc).__name__); return None
