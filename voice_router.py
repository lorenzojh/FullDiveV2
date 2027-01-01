import re
import json
from controller import route

ALIASES = {
    "what am i looking at": "active app",
    "what app am i using": "active app",
    "what application is open": "active app",
    "inspect the screen": "inspect desktop",
    "inspect the desktop": "inspect desktop",
    "what is selected": "focused element",
    "where am i": "pwd",
    "what directory am i in": "pwd",
    "show me my current directory": "pwd",
    "list files": "ls",
    "list my files": "ls",
    "show me my files": "ls",
    "check git status": "git status",
    "check my git status": "git status",
    "open chrome": "open app Google Chrome",
    "open the browser": "open app Google Chrome",
    "open terminal": "open app Terminal",
    "open the terminal": "open app Terminal",
    "open google": "navigate google.com",
    "open wikipedia": "navigate wikipedia.org",
    "open youtube": "navigate youtube.com",
    "open github": "navigate github.com",
    "read this page": "read page",
    "read the page": "read page",
    "inspect this page": "inspect page",
    "what tabs are open": "chrome tabs",
    "what website am i on": "chrome url",
    "scroll down a little": "scroll down",
    "scroll up a little": "scroll up",
}

def original_ask_agent(text):
    text = text.strip().rstrip(".!?")
    text = re.sub(
        r"^(?:(?:please|can you|could you|would you)\s+)+",
        "", text, flags=re.I
    )

    lower = text.lower()
    command = ALIASES.get(lower, text)

    patterns = [
        (r"open wikipedia and search (?:for )?(.+)",
         "search wikipedia for "),
        (r"look up (.+) on wikipedia",
         "search wikipedia for "),
        (r"google (.+)", "search google for "),
        (r"search for (.+)", "search google for "),
        (r"go to (.+)", "navigate "),
        (r"click on (.+)", "click "),
    ]

    for pattern, prefix in patterns:
        match = re.fullmatch(pattern, text, re.I)
        if match:
            command = prefix + match.group(1)
            break

    print(f"LOCAL COMMAND: {command}", flush=True)

    try:
        result = route(command)
    except Exception as error:
        print("Engine error:", error, flush=True)
        return "I couldn't complete that command."

    print("RESULT:", result, flush=True)

    if isinstance(result, dict):
        if "exit_code" in result:
            if result["exit_code"] != 0:
                return "The command failed. " + result["stderr"][:300]

            return result["stdout"][:500] or "Command completed."

        if "elements" in result:
            names = [
                e["title"] for e in result["elements"]
                if e.get("title")
            ][:8]

            app = result["app"]["name"]
            return f"You are using {app}. " + ", ".join(names)

        if "name" in result:
            return "You are using " + str(result["name"])

        return json.dumps(result, default=str)[:500]

    if result == "No local handler found. AI is disabled.":
        return "I don't recognize that command yet."

    return str(result)[:600] or "Command completed."



import browser_extended as browser
import semantic_router, desktop_commands
from diagnostics import event, failure
from urllib.parse import urlsplit, quote_plus
from usage_tracker import enabled

def clean_url(value):
    value = re.sub(r'\[[^\]]*\]\((https?://[^)]+)\)', r'\1', value).strip()
    if not value.startswith(('https://','http://')): value='https://'+value
    u=urlsplit(value)
    if not u.hostname or u.username or u.password or re.search(r'[\s<>\[\]]',value):
        raise ValueError('Invalid URL')
    return value

def ask_agent(text):
    text=browser.normalize(text)
    text=re.sub(r'\[[^\]]*\]\((https?://[^)]+)\)',r'\1',text)
    event('SPEECH_TRANSCRIBED',text=text)
    if re.search(r"\b(?:don't|do not|never|not gonna)\b",text,re.I): return 'No action taken.'
    try:
        if not enabled(): return 'Stopped.'
        result=desktop_commands.handle(text)
        if result is not None: return result
        action=browser.parse(text)
        if not action:
            if text.lower() in ALIASES and ALIASES[text.lower()] in ('active app','inspect desktop','focused element','pwd','ls','git status') or text.lower() in ('pwd','ls','whoami','git status','uptime','df','active app','inspect desktop','focused element') or text.lower().startswith(('cd ','open app ')):
                return original_ask_agent(text)
            action=semantic_router.parse(text)
            if action: event('SEMANTIC_ACTION',action=action)
        else: event('REGEX_MATCH',action=action)
        if not action: return 'No recognized command.'
        if not enabled(): return 'Stopped.'
        kind,value=action
        if kind=='navigate': value=clean_url(value)
        return browser.execute((kind,value))
    except Exception:
        failure('COMMAND_FAILED'); return 'Command failed. Check the log.'
