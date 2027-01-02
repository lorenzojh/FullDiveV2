import os, re, time
import webpage_awareness as page
from local_browser_rules import contextual_search
from urllib.parse import parse_qs, urlsplit
import browser_extended as browser
from diagnostics import event, failure
from usage_tracker import enabled

semantic_failed = False
last_action = None
pending = None
last_time = 0
api_pending = None

def reset():
    page.reset()
    global last_action, pending, api_pending
    last_action = pending = api_pending = None

def ask_agent(text):
    global semantic_failed, last_action, pending, last_time, api_pending
    text = browser.normalize(text)
    event('SPEECH_TRANSCRIBED', text=text)
    if not enabled():
        reset()
        return ''
    if re.search(r"\b(?:don['’]t|do not|never|not gonna)\b", text, re.I):
        pending = api_pending = None
        return ''
    lower = text.lower()
    if api_pending:
        payload, stamp = api_pending
        api_pending = None
        if lower == 'approve api request' and time.monotonic()-stamp < 20 and os.getenv('FULLDIVE_CLOUD') == '1':
            from cloud_intent import execute
            if not enabled(): return ''
            action = execute(payload)
            if action and enabled():
                response = browser.execute(action)
                if not response.startswith(("I couldn't", 'Chrome could not', 'Enable Accessibility')):
                    last_action, last_time = action, time.monotonic()
                return response
            return 'API could not resolve the command.'
    if lower == 'approve api request': return 'No pending API request.'
    if lower in ('cancel', 'never mind', 'stop talking', 'be quiet'): pending = None; return ''
    if lower in ('hear me', 'can you hear me', 'hello'): return 'Listening.'
    if lower in ('open up', 'open', 'search', 'search for', 'search on google', 'search in the google bar'):
        pending = ('open' if lower.startswith('open') else 'search for', time.monotonic())
        return 'What should I open?' if pending[0] == 'open' else 'Search for what?'
    try:
        target = page.parse(text)
        if target:
            pending = None
            if not enabled(): return ''
            event('PAGE_REQUEST', operation=target['op'], tokens=0)
            reply = page.execute(target, browser.javascript)
            event('PAGE_RESULT', response=reply, tokens=0)
            return reply
        action = browser.parse(text)
        if pending:
            (prefix, stamp), pending = pending, None
            if not action and time.monotonic()-stamp < 5 and prefix == 'open' and re.fullmatch(r'google|twitter|youtube|github|gmail|facebook|instagram|wikipedia|wiki|chatgpt|yahoo|chrome|amazon|netflix',lower):
                action = browser.parse('open '+text)
                if action: event('SPEECH_FRAGMENT_JOINED',prefix='open')
            # Do not turn arbitrary conversation into a search. Require explicit continuation.
            if not action and time.monotonic()-stamp < 8 and lower.startswith("for ") and prefix == "search for":
                text = prefix + " " + text[4:]
                action = browser.parse(text)
        # Only bare searches inherit the live provider. Explicit destinations win.
        query = re.fullmatch(r'(?:search for|look up) (.+)', text, re.I)
        if query and action and action[0] == 'navigate' and action[1].startswith('https://www.google.com/search?') and not re.search(
                r' (?:on|in) (?:google|youtube|you tube|wikipedia)(?:[.](?:com|org))?(?: (?:on|in) .*tab)?$', text, re.I):
            terms = parse_qs(urlsplit(action[1]).query)['q'][0]
            try:
                tab_url = browser.chrome('get URL of active tab of front window')
            except (OSError, RuntimeError, TimeoutError):
                return "I couldn't check the current tab. Name the search website."
            action = ('navigate', contextual_search(tab_url, terms))
        if not action and last_action and time.monotonic()-last_time < 30:
            if lower in ('next','previous','go to the previous','go to the next') and last_action[0] in ('select_tab','next_tab','previous_tab','tab_title'):
                action = ('previous_tab' if 'previous' in lower else 'next_tab',None)
            elif lower in ('more','a bit more','a little more') and last_action[0]=='scroll':
                action = ('scroll', 250 if last_action[1]>0 else -250)
        if lower in ('again', 'do that again', 'one more time') and last_action and time.monotonic()-last_time < 30 and last_action[0] in ('scroll','reload','zoom_in','zoom_out','back','forward'):
            action = last_action
        if lower in ('switch to tab','switch to the tab','go to the previous','go to the next','next','previous') and not action: return 'Which tab?'
        if not action and not semantic_failed and re.match(r'^(?:scroll|move|go|switch|refresh|reload|zoom|show|list|tell|make|increase|decrease|open|close|return|take|give)\b',lower) and re.search(r'\b(tab|page|browser|chrome|scroll|zoom|refresh|reload|website)\b', lower):
            try:
                import semantic_router
                action = semantic_router.parse(text)
                if action: event('SEMANTIC_ACTION', action=action)
            except Exception:
                semantic_failed = True
                failure('SEMANTIC_DISABLED_UNTIL_RESTART')
        elif action: event('REGEX_MATCH', action=action)
        if not action and (lower in ('type','click','press','switch','enter') or re.search(r'\b(?:and|then|for|to|the)$',lower)):
            event('SPEECH_INCOMPLETE'); return 'Please finish the command.'
        if not action:
            from cloud_intent import prepare
            request = prepare(text)
            if request:
                payload, estimate = request
                api_pending = (payload, time.monotonic())
                event('API_APPROVAL_REQUIRED', estimated_tokens=estimate, threshold=100)
                return f'Estimated {estimate} tokens, above 100. Say approve API request to continue, or cancel.'
        if not action:
            event('COMMAND_UNMATCHED', text=text)
            return 'Command not understood.'
        if not enabled(): return ''
        kind, value = action
        if kind == 'navigate':
            value = re.sub(r'\[[^\]]*\]\((https?://[^)]+)\)', r'\1', value)
            u = urlsplit(value)
            if u.scheme not in ('http','https') or not u.hostname or u.username or u.password or re.search(r'[\s<>\[\]]',value): return 'Invalid URL.'
        response = browser.execute((kind,value))
        if not response.startswith(("I couldn't", 'Chrome could not', 'Enable Accessibility')): last_action = (kind,value); last_time = time.monotonic()
        return response
    except Exception:
        failure('COMMAND_FAILED'); return 'Command failed.'
