"""Local page inspection. Only fixed status messages cross back into Python."""
import json
import re
import secrets
from pathlib import Path

SCRIPT = Path(__file__).with_name('page_controls.js').read_text(encoding='utf8')
session = secrets.token_hex(12)
selection = None

def reset():
    global selection
    selection = None

def number(word):
    words = 'zero one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen'.split()
    for tens, base in [('twenty',20),('thirty',30),('forty',40),('fifty',50)]:
        words.append(tens)
        words.extend(tens+' '+x for x in words[1:10])
    word = word.replace('-', ' ')
    if word in words:
        return words.index(word)
    return int(word) if re.fullmatch('[0-9]{1,2}', word) else 0

def parse(text):
    t = ' '.join(text.casefold().split())
    if t == 'show visible links': return None
    if t in ('clear highlights','hide numbers','clear numbers','clear overlays','remove highlights'):
        return {'op':'clear'}
    if t in ('open it','click it','open that one','click that one','play that one'):
        return {'op':'use','index':-1}
    m = re.fullmatch(r'(click|open|highlight|play|select) (?:on )?(?:(?:number|#) ?)?(.+)',t)
    if m:
        n = number(m[2])
        if n or m[2]=='0' or re.match(r'(?:click|open|highlight|play|select) (?:number\b|#)',t):
            return {'op':'mark' if m[1]=='highlight' else 'use','index':n}
    if t in ('show numbers','number everything','show clickable elements','number everything i can click'):
        return {'op':'show','kind':'all'}
    m = re.fullmatch(r'(?:show|number|highlight) (?:(?:all|my|the|visible|clickable) )*(videos|links|conversations|chats|buttons|fields|inputs)',t)
    if m:
        return {'op':'show','kind':{'chats':'conversation','inputs':'field'}.get(m[1],m[1][:-1])}
    if t in ('highlight the search bar','highlight search bar'):
        return {'op':'show','kind':'search'}
    m = re.fullmatch(r'(open|play|click|highlight) (?:on )?(?:the )?(?:(?:chat ?gpt|youtube) )?(video|conversation|chat|link|button|one) (?:called|named|titled|about|that says|with|containing) (.+)',t)
    if m:
        kind = {'chat':'conversation','one':'recent'}.get(m[2],m[2])
        title = re.sub(r' in (?:the|its) title$', '', m[3]).strip(' "“”')
        return {'op':'preview' if m[1]=='highlight' else 'find','kind':kind,'title':title}
    if t.startswith('highlight ') and t != 'highlight all text':
        return {'op':'preview','kind':'all','title':re.sub(r'^highlight (?:anything containing )?', '', t)}
    return None

def execute(request, javascript):
    global selection
    token = secrets.token_hex(12)
    payload = dict(request, session=session, previous=selection, token=token)
    result = javascript('('+SCRIPT+')('+json.dumps(payload,ensure_ascii=True)+')')
    if result in ('shown','choose','marked'):
        selection = token
    elif result in ('clicked','cleared','stale','missing'):
        selection = None
    return {
        'shown':'Numbers shown for 30 seconds.',
        'marked':'Highlighted. Say open it to select.',
        'choose':'Check the highlighted choices and say click number followed by its number.',
        'clicked':'Click requested.',
        'cleared':'Highlights cleared.',
        'stale':"I couldn't verify that selection. Say show numbers again.",
        'missing':"I couldn't find a visible match.",
        'invalid':"I couldn't find that number. Check the labels.",
    }.get(result,"I couldn't verify the page response.")
