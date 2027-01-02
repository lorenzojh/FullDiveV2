"""Deterministic Chrome keyboard commands for the Mac adapter.

Only known key codes and browser-specific modifier combinations are emitted.
No user text is interpolated into AppleScript.
"""
import re

KEY_CODES = dict(zip(
    'a s d f h g z x c v b q w e r y t 1 2 3 4 6 5 equals 9 7 minus 8 0 rightbracket o u leftbracket i p l j quote k semicolon backslash comma slash n m period grave'.split(),
    [0,1,2,3,4,5,6,7,8,9,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,37,38,39,40,41,42,43,44,45,46,47,50]
))
KEY_CODES.update(enter=36, tab=48, space=49, backspace=51, escape=53,
                 delete=117, home=115, end=119, pageup=116, pagedown=121,
                 left=123, right=124, down=125, up=126,
                 f1=122, f2=120, f3=99, f4=118, f5=96, f6=97,
                 f7=98, f8=100, f9=101, f10=109, f11=103, f12=111)
# F keys above are recognized but only browser-appropriate function keys allowed.
SINGLE = set(KEY_CODES) - {'f1','f2','f3','f4','f7','f8','f9','f10','f11','f12'}
KEY_ALIASES = {
    'return':'enter','esc':'escape','space bar':'space','spacebar':'space',
    'back space':'backspace','forward delete':'delete','page up':'pageup',
    'page down':'pagedown','up arrow':'up','down arrow':'down','left arrow':'left',
    'right arrow':'right','arrow up':'up','arrow down':'down','arrow left':'left',
    'arrow right':'right','equal':'equals','plus':'equals','+':'equals',
    '=':'equals','-':'minus','/':'slash','forward slash':'slash',
    '.':'period',',':'comma',';':'semicolon',"'":'quote',
    'left bracket':'leftbracket','right bracket':'rightbracket',
    'zero':'0','one':'1','two':'2','three':'3','four':'4','five':'5',
    'six':'6','seven':'7','eight':'8','nine':'9',
}
MODIFIERS = {'cmd':'command','command':'command','control':'control','ctrl':'control',
             'option':'option','alt':'option','shift':'shift'}
ORDER = ('command','control','option','shift')
# Chrome-scoped shortcuts, not global macOS commands (no Cmd-Q, Cmd-Tab, etc.).
ALLOWED = {
    'command': set('t w n l f r c v x a z p s d y j g equals minus 0 left right 1 2 3 4 5 6 7 8 9'.split()),
    'command+shift': set('t n g r z b f j d left right leftbracket rightbracket'.split()),
    'command+option': {'left','right'},
    'control': {'tab'},
    'control+shift': {'tab'},
    'command+control': {'f'},
    'option': {'left','right','backspace'},
    'option+shift': {'left','right','up','down'},
    'shift': set('tab left right up down home end slash equals 1 2 3 4 5 6 7 8 9 0'.split()),
}
NAMED = {
    'focus address bar':'command+l','select address bar':'command+l',
    'focus the address bar':'command+l','select the address bar':'command+l',
    'open address bar':'command+l','go to the address bar':'command+l',
    'open browser history':'command+y','show browser history':'command+y','open history':'command+y',
    'open downloads':'command+shift+j','show downloads':'command+shift+j',
    'toggle bookmarks bar':'command+shift+b','show bookmarks bar':'command+shift+b',
    'open incognito window':'command+shift+n','open an incognito window':'command+shift+n',
    'find on this page':'command+f','find next match':'command+g','find previous match':'command+shift+g',
    'hard refresh':'command+shift+r','hard reload':'command+shift+r',
    'copy':'command+c','cut':'command+x','cut selection':'command+x','undo typing':'command+z','redo typing':'command+shift+z',
    'toggle browser fullscreen':'command+control+f','toggle browser full screen':'command+control+f',
    'press the space bar':'space','press space bar':'space','hit the space bar':'space',
}
# Keep existing return values for Enter/Escape and other existing contract aliases.
ALIASES = {
    'new tab in the browser':('new_tab',None), 'open a new browser tab':('new_tab',None),
    'open a new chrome tab':('new_tab',None),'new browser tab':('new_tab',None),
    'increase zoom again':('zoom_in',None),'decrease zoom again':('zoom_out',None),
    'zoom in again':('zoom_in',None),'zoom out again':('zoom_out',None),
    'pause this video':('media','pause'),'resume this video':('media','play'),
    'turn up the volume':('media','volume_up'),'increase volume':('media','volume_up'),
    'turn down the volume':('media','volume_down'),'decrease volume':('media','volume_down'),
    'fast forward through the video':('media','seek_forward'),'fast forward the video':('media','seek_forward'),
    'rewind the video':('media','seek_back'),'skip forward ten seconds':('media','seek_forward'),
    'go back ten seconds':('media','seek_back'),
}

def _key(text):
    return KEY_ALIASES.get(text,text)

def chord(value):
    """Validate canonical chord; return (key code, native modifier string)."""
    if not isinstance(value,str): raise ValueError('Invalid shortcut')
    parts=value.split('+')
    mods=parts[:-1]; key=parts[-1]
    if mods != [m for m in ORDER if m in mods] or key not in KEY_CODES:
        raise ValueError('Invalid shortcut')
    if (not mods and key not in SINGLE) or (mods and key not in ALLOWED.get('+'.join(mods),set())):
        raise ValueError('Unsupported browser shortcut')
    return KEY_CODES[key], ', '.join(m+' down' for m in mods)

def parse(text):
    t=re.sub(r'\s+',' ',text.lower().strip())
    if t in ALIASES: return ALIASES[t]
    if t in NAMED: return 'key', NAMED[t]
    # Single-key "click" requires explicit "key" so visible element labels still work.
    m=re.fullmatch(r'(press|hit|tap|click) (?:the )?(.+)',t)
    if not m: return None
    verb, raw=m.groups()
    explicit=raw.endswith(' key') or raw.endswith(' keys')
    raw=re.sub(r' keys?$','',raw)
    if verb in ('click','tap') and not explicit: return None
    if raw in ('question mark','question','shift slash','shift forward slash','shift and slash together'): return 'key','shift+slash'
    if raw in ('exclamation mark','exclamation point'): return 'key','shift+1'
    key=_key(raw)
    if key in ('enter','escape'): return key,None
    if key in SINGLE: return 'key',key
    # Accept Command Shift T, command plus shift plus T, command+shift+t.
    if raw.endswith(' plus') or raw.endswith(' +'):
        raw=raw.rsplit(' ',1)[0]+' equals'
    parts=re.sub(r'\s*(?:\+|\bplus\b|\band\b|\btogether\b)\s*',' ',raw).split()
    mods=[]
    while parts and parts[0] in MODIFIERS:
        mods.append(MODIFIERS[parts.pop(0)])
    if mods:
        key=_key(' '.join(parts))
        if len(mods)!=len(set(mods)): return 'shortcut_invalid',None
        value='+'.join([m for m in ORDER if m in mods]+[key])
        try: chord(value)
        except ValueError: return 'shortcut_invalid',None
        return 'key',value
    if explicit or raw in KEY_CODES: return 'shortcut_invalid',None
    return None
