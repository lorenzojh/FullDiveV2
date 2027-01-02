import re
import json
import time
import subprocess
from urllib.parse import quote_plus
from diagnostics import event, failure
from browser_commands import parse as previous_parse
from browser_commands import execute as previous_execute


def normalize(text):
    text = text.strip().rstrip(".!?")

    return re.sub(
        r"^(?:(?:ok(?:ay)?|now|then|hey|please|can you|"
        r"could you|would you)[\s,]+)+",
        "", text, flags=re.I
    )


def apple(script):
    result = subprocess.run(
        ["osascript", "-e", script],
        capture_output=True,
        text=True,
        timeout=10
    )

    if result.returncode:
        raise RuntimeError(result.stderr.strip())

    return result.stdout.strip()


def chrome(script):
    return apple(
        'tell application "Google Chrome"\n'
        'activate\n'
        + script +
        '\nend tell'
    )


def keyboard(code, modifiers=""):
    chrome("activate")

    suffix = (
        " using {" + modifiers + "}"
        if modifiers else ""
    )

    return apple(
        'tell application "System Events"\n'
        'tell process "Google Chrome"\n'
        'if not frontmost then error "Chrome not focused"\n'
        f'key code {code}{suffix}\n'
        'end tell\n'
        'end tell'
    )


def javascript(code):
    return chrome(
        "execute active tab of front window "
        "javascript " + json.dumps(code)
    )


def parse(text):
    text = normalize(text)
    lower = text.lower()
    if re.fullmatch(r"(?:press|hit|click|tap) (?:the )?(?:enter|return)(?: key)?", lower): return "enter", None
    if lower in ("open wiki", "open up wiki"): return "navigate", "https://en.wikipedia.org/"
    if lower in ("keep scrolling down", "continue scrolling down"): return "scroll", 600
    if lower in ("keep scrolling up", "continue scrolling up"): return "scroll", -600
    m = re.fullmatch(r"open(?: up)? (google|youtube|wikipedia) and search(?: for)? (.+)", text, re.I)
    if m:
        return "navigate", {"google":"https://www.google.com/search?q=", "youtube":"https://www.youtube.com/results?search_query=", "wikipedia":"https://en.wikipedia.org/wiki/Special:Search?search="}[m[1].lower()] + quote_plus(m[2])
    from intent_rules import parse as alias_parse
    alias = alias_parse(lower)
    if alias: return alias

    text = re.sub(r" (?:on|in) (?:this current|this|the current|the active|the) tab$", "", text, flags=re.I)
    lower = text.lower()
    if lower in ("close it", "close this", "close current tab"): return "close_tab", None
    if re.fullmatch(r"play (?:one of the|the first|a) videos?", lower): return "play_result", None
    m = re.fullmatch(r"(?:search(?: for)?|look up|find) (.+?) on (google|youtube|wikipedia)", text, re.I)
    if m:
        return "navigate", {"google":"https://www.google.com/search?q=", "youtube":"https://www.youtube.com/results?search_query=", "wikipedia":"https://en.wikipedia.org/wiki/Special:Search?search="}[m[2].lower()] + quote_plus(m[1])
    # Resolve search phrases before generic typing and clicking.
    m = re.fullmatch(r"(?:search|look up|find) (?:on )?(google|youtube|wikipedia)(?: for)? (.+)", text, re.I)
    if m:
        base = {"google":"https://www.google.com/search?q=", "youtube":"https://www.youtube.com/results?search_query=", "wikipedia":"https://en.wikipedia.org/wiki/Special:Search?search="}[m[1].lower()]
        return "navigate", base + quote_plus(m[2])
    m = re.fullmatch(r"(?:type|enter|put) (?:into |in )?(?:the )?(?:google )?search (?:bar|box|field) (.+)", text, re.I)
    if not m:
        m = re.fullmatch(r"(?:type|enter|put) (.+?) (?:into|in) (?:the )?(?:google )?search (?:bar|box|field)", text, re.I)
    if m: return "type_search", m[1]
    m = re.fullmatch(r"(?:look up|search for|find me|show me results for) (.+)", text, re.I)
    if m and not re.search(r" on (?:youtube|wikipedia|google)$", m[1], re.I):
        return "navigate", "https://www.google.com/search?q=" + quote_plus(m[1])
    m = re.fullmatch(r"(?:search|look up) (.+) on (google|youtube)", text, re.I)
    if m: return "navigate", ("https://www.google.com/search?q=" if m[2].lower()=="google" else "https://www.youtube.com/results?search_query=") + quote_plus(m[1])
    if lower in ("a little further", "further down", "keep scrolling", "scroll some more"): return "scroll", 600
    if lower in ("a little higher", "further up"): return "scroll", -600
    if lower in ("stop the video", "stop playing", "pause it"): return "media", "pause"
    if lower in ("play it", "resume it", "keep playing"): return "media", "play"
    rules = [
        (
            r"(?:close|remove) (?:this|current|the) tab",
            "close_tab"
        ),
        (
            r"(?:reopen|restore)(?: the)? "
            r"(?:last|closed|last closed) tab",
            "restore_tab"
        ),
        (
            r"(?:switch to |go to )?(?:the )?next tab",
            "next_tab"
        ),
        (
            r"(?:switch to |go to )?(?:the )?"
            r"(?:previous|last) tab",
            "previous_tab"
        ),
        (
            r"(?:go |navigate )?back(?: a page)?",
            "back"
        ),
        (
            r"(?:go |navigate )?forward(?: a page)?",
            "forward"
        ),
        (
            r"(?:refresh|reload)(?: this| the)?"
            r"(?: page| website| tab)?",
            "reload"
        ),
        (
            r"zoom in",
            "zoom_in"
        ),
        (
            r"zoom out",
            "zoom_out"
        ),
        (
            r"(?:reset zoom|normal zoom)",
            "zoom_reset"
        ),
        (
            r"(?:what tabs are open|list tabs|show my tabs)",
            "list_tabs"
        ),
        (
            r"(?:what website am i on|what page am i on|"
            r"what is the title of this page)",
            "page_info"
        ),
        (
            r"(?:press|hit) (?:enter|return)",
            "enter"
        ),
        (
            r"(?:press|hit) escape",
            "escape"
        ),
        (
            r"(?:open|create|make) (?:another|a new) tab",
            "new_tab"
        ),
        (
            r"(?:read|inspect) (?:this|the) page",
            "read_page"
        ),
    ]

    for pattern, action in rules:
        if re.fullmatch(pattern, lower):
            return action, None

    match = re.fullmatch(
        r"(?:scroll|go) (up|down)(.*)",
        lower
    )

    if match:
        amount = 600

        if "little" in match.group(2):
            amount = 250
        elif "lot" in match.group(2):
            amount = 1200

        if match.group(1) == "up":
            amount = -amount

        return "scroll", amount

    if lower in (
        "scroll to the top",
        "go to the top",
        "top of the page"
    ):
        return "scroll_edge", "top"

    if lower in (
        "scroll to the bottom",
        "go to the bottom",
        "bottom of the page"
    ):
        return "scroll_edge", "bottom"

    numbers = {
        "first": 1, "second": 2, "third": 3,
        "fourth": 4, "fifth": 5,
        "one": 1, "two": 2, "three": 3,
        "four": 4, "five": 5
    }

    match = re.fullmatch(
        r"(?:switch to|go to|select) (?:the )?"
        r"(\w+) tab",
        lower
    )

    if not match:
        match = re.fullmatch(
            r"(?:switch to|go to|select) tab (\w+)",
            lower
        )

    if match:
        value = match.group(1)

        if value.isdigit():
            return "select_tab", int(value)

        if value in numbers:
            return "select_tab", numbers[value]

    searches = [
        (
            r"(?:search youtube for|"
            r"find videos about|"
            r"look up on youtube) (.+)",
            "https://www.youtube.com/results?search_query="
        ),
        (
            r"(?:search wikipedia for|"
            r"open wikipedia and search for) (.+)",
            "https://en.wikipedia.org/wiki/Special:Search?search="
        ),
        (
            r"(?:search google for|google|search for) (.+)",
            "https://www.google.com/search?q="
        ),
    ]

    for pattern, base in searches:
        match = re.fullmatch(pattern, text, re.I)

        if match:
            return (
                "navigate",
                base + quote_plus(match.group(1))
            )

    match = re.fullmatch(
        r"look up (.+) on wikipedia",
        text, re.I
    )

    if match:
        return (
            "navigate",
            "https://en.wikipedia.org/wiki/Special:Search?search="
            + quote_plus(match.group(1))
        )

    match = re.fullmatch(
        r"(?:click|press)(?: on)? (?:the )?(.+)",
        text, re.I
    )

    if match:
        target = re.sub(
            r"\s+(?:button|link)$",
            "", match.group(1), flags=re.I
        )

        return "click", target

    match = re.fullmatch(
        r"type (.+?) into (?:the )?search box",
        text, re.I
    )

    if match:
        return "type_search", match.group(1)

    match = re.fullmatch(
        r"(?:type|enter) (.+)",
        text, re.I
    )

    if match:
        return "type", match.group(1)

    extra = {
        'play the video': ('media','play'), 'pause the video': ('media','pause'),
        'pause': ('media','pause'), 'resume the video': ('media','play'),
        'mute the video': ('media','mute'), 'unmute the video': ('media','unmute'),
        'copy this page url': ('copy_url',None), 'copy the link': ('copy_url',None),
        'copy selected text': ('copy_selection',None), 'paste': ('paste',None),
        'select all': ('select_all',None), 'find on page': ('find',None),
        'open a new window': ('new_window',None),
    }
    if lower in extra: return extra[lower]
    m=re.fullmatch(r'(?:search this site for|search here for) (.+)',text,re.I)
    if m: return 'site_search',m.group(1)
    m=re.fullmatch(r'(?:switch to|find) (?:the )?(.+?) tab',text,re.I)
    if m: return 'tab_title',m.group(1)
    return previous_parse(text)


VISIBLE_JS = "const visible=e=>{const r=e.getBoundingClientRect(),s=getComputedStyle(e);return r.width>0&&r.height>0&&r.bottom>0&&r.right>0&&r.top<innerHeight&&r.left<innerWidth&&s.visibility!=='hidden'&&s.display!=='none'};const label=e=>(e.getAttribute('aria-label')||e.innerText||e.title||e.placeholder||'').trim();"

def execute(action):
    kind, value = action
    start = time.monotonic()

    event("EXTENDED_BROWSER_ACTION",
          action=kind, value=value)

    try:
        if kind in (
            "navigate", "new_tab", "open_browser"
        ):
            return previous_execute(action)

        elif kind in ('paste','select_all','find','new_window','copy_selection'):
            keyboard({'paste':9,'select_all':0,'find':3,'new_window':45,'copy_selection':8}[kind], 'command down')
            response = 'Shortcut sent.'
        elif kind == 'copy_url':
            url=chrome('get URL of active tab of front window')
            subprocess.run(['pbcopy'],input=url,text=True,check=True)
            response='Copied page URL.'
        elif kind == 'tab_title':
            titles=chrome('get title of every tab of front window')
            # Use AppleScript matching rather than splitting comma-containing titles.
            chrome('set matches to {}\nrepeat with i from 1 to count of tabs of front window\nif title of tab i of front window contains TARGET then set end of matches to i\nend repeat\nif count of matches is not 1 then error "Tab missing or ambiguous"\nset active tab index of front window to item 1 of matches'.replace('TARGET',json.dumps(value)))
            response='Switched to matching tab.'
        elif kind == "play_result":
            result = javascript("(()=>{"+VISIBLE_JS+"if(!/(^|\\.)youtube\\.com$/.test(location.hostname))return 'unsupported';const a=[...document.querySelectorAll('a[href*=\"/watch?\"],a[href*=\"/shorts/\"]')].find(visible);if(!a)return 'missing';a.click();return 'requested'})()")
            if result != "requested": raise RuntimeError("No visible YouTube result")
            response = "Opened first visible video result."
        elif kind == 'media':
            result=javascript("(()=>{const v=[...document.querySelectorAll('video,audio')].filter(e=>e.getClientRects().length);if(v.length!==1)return 'ambiguous';const a="+json.dumps(value)+";if(a==='play')v[0].play();else if(a==='pause')v[0].pause();else v[0].muted=a==='mute';return 'requested'})()")
            if result!='requested': raise RuntimeError('Media missing or ambiguous')
            response='Media action requested.'
        elif kind == 'site_search':
            from urllib.parse import urlsplit
            host=urlsplit(chrome('get URL of active tab of front window')).hostname or ''
            if (host=='youtube.com' or host.endswith('.youtube.com')): url='https://www.youtube.com/results?search_query='+quote_plus(value)
            elif (host=='wikipedia.org' or host.endswith('.wikipedia.org')): url='https://en.wikipedia.org/wiki/Special:Search?search='+quote_plus(value)
            else: url='https://www.google.com/search?q='+quote_plus('site:'+host+' '+value)
            return previous_execute(('navigate',url))
        elif kind == "close_window":
            chrome("close front window")
            response = "Closed the window."
        elif kind == "list_elements":
            response = javascript("(()=>{" + VISIBLE_JS + "return JSON.stringify([...document.querySelectorAll('a,button,input,[role=button],[role=link]')].filter(visible).map(label).filter(Boolean).slice(0,20))})()")
        elif kind == "close_tab":
            chrome("close active tab of front window")
            response = "Closed the tab."

        elif kind == "restore_tab":
            keyboard(17, "command down, shift down")
            response = "Requested the last closed tab."

        elif kind in ("next_tab", "previous_tab"):
            delta = 1 if kind == "next_tab" else -1

            chrome(f'''
set n to count of tabs of front window
set i to active tab index of front window
set i to i + ({delta})
if i > n then set i to 1
if i < 1 then set i to n
set active tab index of front window to i
''')
            response = "Switched tabs."

        elif kind == "select_tab":
            chrome(f'''
if {value} < 1 or {value} > (count of tabs of front window) then
    error "Tab does not exist"
end if
set active tab index of front window to {value}
''')
            response = f"Switched to tab {value}."

        elif kind == "back":
            chrome("go back active tab of front window")
            response = "Going back."

        elif kind == "forward":
            chrome("go forward active tab of front window")
            response = "Going forward."

        elif kind == "reload":
            chrome("reload active tab of front window")
            response = "Reloading."

        elif kind == "zoom_in":
            keyboard(24, "command down")
            response = "Zoomed in."

        elif kind == "zoom_out":
            keyboard(27, "command down")
            response = "Zoomed out."

        elif kind == "zoom_reset":
            keyboard(29, "command down")
            response = "Reset zoom."

        elif kind == "enter":
            keyboard(36)
            response = "Pressed Enter."

        elif kind == "escape":
            keyboard(53)
            response = "Pressed Escape."

        elif kind == "list_tabs":
            response = chrome(
                "get title of every tab of front window"
            )[:500]

        elif kind == "page_info":
            response = chrome(
                "get title of active tab of front window"
            )

        elif kind == "scroll":
            try:
                javascript(
                    f"window.scrollBy(0, {int(value)})"
                )
            except Exception:
                failure("DOM_SCROLL_FAILED")
                keyboard(121 if value > 0 else 116)

            response = "Scrolled."

        elif kind == "scroll_edge":
            keyboard(119 if value == "bottom" else 115,
                     "command down")
            response = f"Scrolled to the {value}."

        elif kind == "read_page":
            response = javascript(
                "document.body.innerText.slice(0, 600)"
            )

        elif kind == "click":
            target = json.dumps(value.lower())

            result = javascript("""
(() => {
    const target = """ + target + """;
    const elements = Array.from(
        document.querySelectorAll(
            'a,button,[role="button"],[role="link"]'
        )
    ).filter(e => e.getClientRects().length);

    const matches = elements.filter(e =>
        (e.getAttribute('aria-label') ||
         e.innerText || e.title || '')
        .trim().toLowerCase() === target
    );

    if (matches.length !== 1)
        return 'MATCHES:' + matches.length;

    matches[0].click();
    return 'CLICKED';
})()
""")

            if result != "CLICKED":
                raise RuntimeError(
                    "Target missing or ambiguous: " + result
                )

            response = f"Clicked {value}."

        elif kind == "type_search":
            target = json.dumps(value)

            result = javascript("""
(() => {
    const fields = Array.from(
        document.querySelectorAll(
            'input[type="search"],input[name="q"],'
            + 'input[name="search_query"],'
            + 'input[role="searchbox"],input[aria-label*="search" i],input[placeholder*="search" i]'
        )
    ).filter(e => e.getClientRects().length && !e.disabled);

    const focused = fields.includes(document.activeElement) ? document.activeElement : null;
    if (!focused && fields.length !== 1)
        return 'MATCHES:' + fields.length;

    const field = focused || fields[0];
    field.focus();

    Object.getOwnPropertyDescriptor(
        HTMLInputElement.prototype, 'value'
    ).set.call(field, """ + target + """);

    field.dispatchEvent(
        new Event('input', {bubbles:true})
    );

    return 'TYPED';
})()
""")

            if result != "TYPED":
                raise RuntimeError(
                    "Search field missing or ambiguous"
                )

            response = "Entered the search text."

        elif kind == "type":
            chrome("activate")

            apple(
                'tell application "System Events"\n'
                'tell process "Google Chrome"\n'
                'if not frontmost then error "Chrome not focused"\n'
                'keystroke ' + json.dumps(value) + '\n'
                'end tell\n'
                'end tell'
            )

            response = "Entered the text."

        else:
            raise ValueError("Unsupported action")

        event(
            "EXTENDED_BROWSER_SUCCESS",
            action=kind,
            seconds=round(time.monotonic()-start, 3),
            tokens=0
        )

        return response

    except Exception:
        failure("EXTENDED_BROWSER_FAILED")

        if "Invalid index. (-1719)" in str(__import__("sys").exc_info()[1]):
            return "I couldn't find an open Chrome window."
        if "not allowed to send keystrokes" in str(__import__('sys').exc_info()[1]):
            return "Enable Accessibility for the app launching FullDive in System Settings."
        return "I couldn't complete that browser command."
