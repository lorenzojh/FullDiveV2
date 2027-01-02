"""Cheap deterministic aliases, before embedding or optional inference."""
import re
GROUPS = [
(('scroll',-600),'scroll back up|move up the page|go higher|scroll upwards|move further up'),
(('scroll',600),'scroll further down|move down the page|scroll down some more|go lower|scroll downwards'),
(('scroll',250),'scroll a little down|move down a bit|scroll slightly down'),
(('scroll',-250),'scroll a little up|move up a bit|scroll slightly up'),
(('scroll_edge','top'),'jump to the top|go to the beginning|scroll all the way up'),
(('scroll_edge','bottom'),'jump to the bottom|go to the end|scroll all the way down'),
(('close_tab',None),'close active tab|close the active tab|remove this tab|get rid of this tab'),
(('restore_tab',None),'restore tab|undo close tab|bring back the closed tab|reopen closed tab'),
(('new_tab',None),'give me a new tab|create a tab|start a fresh tab|open blank tab'),
(('next_tab',None),'tab right|move one tab right|next browser tab|switch right a tab'),
(('previous_tab',None),'tab left|move one tab left|previous browser tab|switch left a tab'),
(('new_window',None),'create a window|open another window|new browser window'),
(('close_window',None),'close this window|close the current window|close the new window|close active window'),
(('back',None),'previous page|return to the previous page|back a page|go to the last page'),
(('forward',None),'next page in history|forward a page|go forward in history'),
(('reload',None),'refresh the website|reload current page|refresh current tab|reload this website'),
(('zoom_in',None),'increase zoom|make the page bigger|enlarge the page|zoom in a lot'),
(('zoom_out',None),'decrease zoom|make the page smaller|shrink the page|zoom out a lot'),
(('zoom_reset',None),'restore normal zoom|reset page size|actual size'),
(('media','play'),'resume playback|start playback|play visible media|continue the video'),
(('media','pause'),'pause playback|pause the audio|stop playback|pause the media'),
(('media','mute'),'mute audio|mute media|silence the video'),
(('media','unmute'),'unmute audio|unmute media|restore video sound'),
(('play_result',None),'play the first video|open the first video|play a visible video'),
(('list_tabs',None),'list tab|show open tabs|tell me my tabs|which tabs are open'),
(('page_info',None),'what page is this|tell me the page title|which website is this'),
(('read_page',None),'read the current page|read this website|read page text'),
(('list_elements',None),'what can i click|list visible buttons|show visible links|list page controls'),
(('copy_url',None),'copy page address|copy current url|copy website address'),
(('copy_selection',None),'copy selection|copy highlighted text|copy the selected text'),
(('paste',None),'paste text|paste clipboard|paste from clipboard'),
(('select_all',None),'select everything|highlight all text|select all text'),
(('find',None),'find text on page|open page search|find in page'),
(('enter',None),'hit return|press return key|hit enter key'),
(('escape',None),'press escape key|hit escape|escape key'),
]
ALIASES={phrase:action for action,phrases in GROUPS for phrase in phrases.split('|')}
def parse(text):
    t=text.lower().strip()
    if t in ALIASES:return ALIASES[t]
    if re.fullmatch(r'(?:(?:open(?: up)?|create|start|launch|give me) (?:a |another |the )?)?(?:new |fresh )?(?:chrome |browser )?window',t) and t != 'window': return 'new_window',None
    if re.fullmatch(r'open(?: up)? (?:chrome|browser) in (?:a )?new window',t): return 'new_window',None
    if re.fullmatch(r'close (?:the |this |current |active )*(?:chrome |browser )?window',t): return 'close_window',None
    m=re.fullmatch(r'(?:select |switch to )?tab (\d+|one|two|to|three|four|five|six|seven|eight|nine)',t)
    if m:
        n=m[1]; return 'select_tab',int(n) if n.isdigit() else dict(zip('one two to three four five six seven eight nine'.split(),[1,2,2,3,4,5,6,7,8,9]))[n]
