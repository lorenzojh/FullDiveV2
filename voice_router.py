import re
from urllib.parse import urlsplit
import browser_extended as browser
from diagnostics import event, failure
from usage_tracker import enabled

semantic_failed = False
last_action = None
pending = None

def reset():
    global last_action, pending
    last_action = pending = None

def ask_agent(text):
    global semantic_failed, last_action, pending
    text = browser.normalize(text)
    event('SPEECH_TRANSCRIBED', text=text)
    if not enabled(): return ''
    if re.search(r"\b(?:don't|do not|never|not gonna)\b", text, re.I): return ''
    lower = text.lower()
    if lower in ('cancel', 'never mind', 'stop talking', 'be quiet'): pending = None; return ''
    if lower in ('hear me', 'can you hear me', 'hello'): return 'Listening.'
    if lower in ('open up', 'open', 'search', 'search for', 'search on google', 'search in the google bar'):
        pending = 'open' if lower.startswith('open') else 'search for'
        return 'What should I open?' if pending == 'open' else 'Search for what?'
    try:
        action = browser.parse(text)
        if pending:
            prefix, pending = pending, None
            if not action: action = browser.parse(prefix + ' ' + text)
        if lower in ('again', 'do that again', 'one more time') and last_action and last_action[0] in ('scroll','reload','zoom_in','zoom_out','back','forward'):
            action = last_action
        if not action and not semantic_failed and re.search(r'\b(tab|page|browser|chrome|scroll|zoom|refresh|reload|website)\b', lower):
            try:
                import semantic_router
                action = semantic_router.parse(text)
                if action: event('SEMANTIC_ACTION', action=action)
            except Exception:
                semantic_failed = True
                failure('SEMANTIC_DISABLED_UNTIL_RESTART')
        elif action: event('REGEX_MATCH', action=action)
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
        if not response.startswith(("I couldn't", 'Chrome could not', 'Enable Accessibility')): last_action = (kind,value)
        return response
    except Exception:
        failure('COMMAND_FAILED'); return 'Command failed.'
