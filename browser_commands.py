import re
import subprocess
from urllib.parse import urlsplit
from diagnostics import event, failure

ALIASES = {
    "youtube": "youtube.com",
    "wikipedia": "wikipedia.org",
    "google": "google.com",
    "yahoo": "yahoo.com",
    "github": "github.com",
    "reddit": "reddit.com",
    "amazon": "amazon.com",
    "facebook": "facebook.com",
    "instagram": "instagram.com",
    "gmail": "gmail.com",
    "chatgpt": "chatgpt.com",
    "chat gpt": "chatgpt.com",
    "stackoverflow": "stackoverflow.com",
    "stack overflow": "stackoverflow.com",
    "netflix": "netflix.com",
    "twitter": "x.com"
}

def parse(text):
    text = text.strip().rstrip(".!?")

    text = re.sub(
        r"^(?:(?:ok(?:ay)?|hey|please|can you|"
        r"could you|would you)[\s,]+)+",
        "", text, flags=re.I
    )

    text = re.sub(
        r"\s+dot\s+", ".", text, flags=re.I
    )

    text = re.sub(r"\s*\.\s*", ".", text)

    text = re.sub(
        r"\s+slash\s+", "/", text, flags=re.I
    )

    if re.fullmatch(
        r"(?:open|create|make|start)"
        r"(?: up)? (?:a )?(?:new )?tab"
        r"(?: in (?:chrome|the browser))?",
        text, re.I
    ):
        return ("new_tab", None)

    if re.fullmatch(
        r"(?:open|launch|start)(?: up)? "
        r"(?:the )?(?:browser|chrome|google chrome)",
        text, re.I
    ):
        return ("open_browser", None)

    # Leave search commands to the existing router
    if re.search(
        r"\b(?:search|look up|find)\b", text, re.I
    ):
        return None

    intent = re.search(
        r"\b(?:open|visit|navigate|go to|"
        r"take me to|pull up|load|launch)\b",
        text, re.I
    )

    domain = re.search(
        r"(?<![@\w])(?:https?://)?"
        r"(?:[a-zA-Z0-9]"
        r"(?:[a-zA-Z0-9-]*[a-zA-Z0-9])?\.)+"
        r"[a-zA-Z]{2,63}"
        r"(?::[0-9]+)?"
        r"(?:[/?#][^\s]*)?",
        text
    )

    if domain and (
        intent or domain.group(0) == text
    ):
        url = domain.group(0).rstrip(".,!?")

        if not url.lower().startswith(
            ("http://", "https://")
        ):
            url = "https://" + url

        parsed = urlsplit(url)

        if parsed.hostname and not parsed.username:
            return ("navigate", url)

    if intent:
        for name in sorted(
            ALIASES, key=len, reverse=True
        ):
            if re.search(
                r"(?<!\w)" + re.escape(name) + r"(?!\w)",
                text, re.I
            ):
                return (
                    "navigate",
                    "https://" + ALIASES[name]
                )

    return None


def execute(action):
    kind, url = action

    if kind == "navigate":
        url = re.sub(r"\[[^\]]*\]\((https?://[^)]+)\)", r"\1", url)
        try:
            parsed = urlsplit(url)
            if parsed.scheme not in ("http", "https") or not parsed.hostname or parsed.username or parsed.password or re.search(r"[\s<>\[\]]",url): return "Invalid URL."
        except ValueError: return "Invalid URL."
    event("BROWSER_ACTION", action=kind, url=url)

    try:
        if kind == "navigate":
            subprocess.run(
                ["osascript", "-e", 'tell application "Google Chrome"\nactivate\nif (count of windows) is 0 then make new window\nset URL of active tab of front window to ' + __import__("json").dumps(url) + '\nend tell'],
                check=True,
                capture_output=True,
                text=True,
                timeout=10
            )

            response = (
                "Opening " + urlsplit(url).hostname
            )

        elif kind == "new_tab":
            script = '''
tell application "Google Chrome"
    activate
    if (count of windows) is 0 then
        make new window
    else
        tell front window to make new tab
    end if
end tell
'''
            subprocess.run(
                ["osascript", "-e", script],
                check=True,
                capture_output=True,
                text=True,
                timeout=10
            )

            response = "Opened a new tab."

        elif kind == "open_browser":
            subprocess.run(
                ["open", "-a", "Google Chrome"],
                check=True,
                timeout=10
            )

            response = "Opened Chrome."

        else:
            raise ValueError("Unknown browser action")

        event(
            "BROWSER_COMMAND_DISPATCHED",
            action=kind,
            tokens=0
        )

        return response

    except Exception:
        failure("BROWSER_COMMAND_FAILED")
        return "Chrome could not complete the command."
