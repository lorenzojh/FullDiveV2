"""Pure, full-utterance Mac browser rules. No IO or model loading."""
import re
from urllib.parse import quote_plus, urlsplit

SEARCH = {
    'google': 'https://www.google.com/search?q=',
    'youtube': 'https://www.youtube.com/results?search_query=',
    'wikipedia': 'https://en.wikipedia.org/wiki/Special:Search?search=',
}
SITE = r'(google(?:\.com)?|you\s?tube(?:\.com)?|wikipedia(?:\.org)?)'
TAB = r'(?:on|in) (?:this(?: current)?|the (?:current|active)) tab'
BAR = r'(?:the )?search (?:bar|field|box)'
RANKS = 'first second third fourth fifth sixth seventh eighth ninth'.split()
NUMBERS = 'one two three four five six seven eight nine'.split()
RANK = {name: n for names in (RANKS, NUMBERS, list('123456789'))
        for n, name in enumerate(names, 1)}
RANK.update({str(n)+suffix:n for n,suffix in enumerate(
    ('st','nd','rd','th','th','th','th','th','th'),1)})

def search_url(site, query):
    return SEARCH[site.lower().replace(' ','').split('.')[0]] + quote_plus(query)

def contextual_search(url, query):
    """Resolve against the current tab, never stale navigation history."""
    parsed = urlsplit(url)
    host = parsed.hostname or ''
    if parsed.scheme in ('https','http'):
        for site, domain in [('youtube','youtube.com'), ('wikipedia','wikipedia.org')]:
            if host == domain or host.endswith('.' + domain):
                return search_url(site, query)
    return search_url('google', query)

def parse(text):
    t = re.sub(rf' {TAB}$', '', text, flags=re.I)
    t = re.sub(rf'^(?:searching )?{TAB}[, ]+', '', t, flags=re.I)
    t = re.sub(r'^searching this current tab ', '', t, flags=re.I)
    for pattern in (
        rf'(?:open(?: up)?|visit|go to) {SITE} and (?:search|look up)(?: for)? (.+)',
        rf'(?:on|in) (?:the )?{SITE}(?: search (?:bar|field|box))?[,]? (?:search|look up)(?: for)? (.+)',
        rf'(?:search|find|look up) (?:on )?{SITE}(?: for)? (.+)',
    ):
        m = re.fullmatch(pattern, t, re.I)
        if m:
            query = re.sub(r'^the term ', '', m[2], flags=re.I)
            return 'navigate', search_url(m[1], query)
    m = re.fullmatch(rf'(?:search(?: for)?|look up|find) (.+?) on {SITE}', t, re.I)
    if m:
        query = re.sub(rf' (?:in|into) {BAR}$', '', m[1], flags=re.I)
        return 'navigate', search_url(m[2], query)
    m = re.fullmatch(rf'(?:type|enter|put) (?:into |in )?{BAR} {TAB} (.+)', t, re.I)
    if m:
        return 'type_search', m[1]
    m = re.fullmatch(r'(?:open|play) (?:the )?(?:video (?:number )?(\w+)|(\w+) video)',t,re.I)
    if m:
        n = RANK.get((m[1] or m[2]).lower())
        if n:
            return 'play_result', None if n == 1 else n
    m = re.fullmatch(r'(?:go to|switch to|select) (?:the )?(?:tab (?:number )?(\w+)|(\w+) tab)',t,re.I)
    if m:
        n = RANK.get((m[1] or m[2]).lower())
        if n:
            return 'select_tab', n
    m = re.fullmatch(r'(?:turn (up|down) (?:the )?(?:video )?volume|(?:turn )?(?:the )?(?:video )?volume (up|down))',t,re.I)
    if m:
        return 'media', 'volume_' + (m[1] or m[2]).lower()
    m = re.fullmatch(r'(fast forward|skip forward|rewind|skip back|go back)(?: (?:the )?video)? (?:by )?(?:10|ten) seconds?',t,re.I)
    if m:
        return 'media', 'seek_forward' if 'forward' in m[1].lower() else 'seek_back'
    if re.fullmatch(r'(?:play|skip to|go to) (?:the )?next video',t,re.I):
        return 'media', 'next_video'
    if re.fullmatch(r'(?:open|start|compose|write) (?:a )?(?:new )?(?:message|email|e-mail) (?:on|in) gmail',t,re.I):
        return 'navigate', 'https://mail.google.com/mail/?view=cm&fs=1'
    if re.fullmatch(r'(?:increase zoom|zoom in|decrease zoom|zoom out) (?:all the way|to (?:the )?(?:max(?:imum)?|min(?:imum)?))',t,re.I):
        # Never infer the opposite direction from a low-margin semantic candidate.
        return 'clarify_zoom', None
