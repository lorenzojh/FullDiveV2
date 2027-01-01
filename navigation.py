import re
import time
import subprocess
from urllib.parse import urlsplit

from diagnostics import event, failure
from engines import applescript
from controller import browser

SITES = {
    "wikipedia": "wikipedia.org",
    "google": "google.com",
    "youtube": "youtube.com",
    "github": "github.com",
    "reddit": "reddit.com",
    "amazon": "amazon.com",
    "chat gpt": "chatgpt.com",
    "chatgpt": "chatgpt.com",
    "stack overflow": "stackoverflow.com"
}

def normalize_url(text):
    text = text.strip().rstrip(".!?")
    text = text.lower()

    text = SITES.get(text, text)

    text = re.sub(r"\s+dot\s+", ".", text)
    text = re.sub(r"\s*\.\s*", ".", text)
    text = re.sub(r"\s+slash\s+", "/", text)
    text = re.sub(r"\s+colon\s+", ":", text)
    text = text.replace("https colon", "https:")
    text = text.replace("http colon", "http:")

    if not text.startswith(("http://", "https://")):
        text = "https://" + text

    parsed = urlsplit(text)

    if (
        parsed.scheme not in ("http", "https")
        or not parsed.hostname
        or "." not in parsed.hostname
        or any(c.isspace() for c in text)
        or parsed.username
        or parsed.password
    ):
        raise ValueError("Invalid website address")

    return text

def extract_website(text):
    text = text.strip().rstrip(".!?")

    text = re.sub(
        r"^(?:(?:please|can you|could you|would you)\s+)+",
        "", text, flags=re.I
    )

    match = re.fullmatch(
        r"(?:go to|navigate to|navigate|visit|open|"
        r"take me to|pull up|load)\s+"
        r"(?:the website\s+)?(.+)",
        text, re.I
    )

    target = match.group(1) if match else text

    target = re.sub(
        r"\s+(?:website|in chrome|in the browser)$",
        "", target, flags=re.I
    )

    if (
        target.lower() in SITES
        or re.search(
            r"\.[a-z]{2,63}(?:[/?:#]|$)",
            target, re.I
        )
        or " dot " in target.lower()
        or target.lower().startswith(
            ("http://", "https://")
        )
    ):
        return target

    return None

def navigate(target):
    try:
        url = normalize_url(target)
    except Exception:
        failure("URL_NORMALIZATION_FAILED")
        return "I couldn't recognize that website address."

    event("NAVIGATION_REQUEST", url=url)

    start = time.monotonic()

    # Engine 1: Playwright
    try:
        event("ENGINE_ATTEMPT", engine="playwright")

        title = browser.navigate(url)

        event(
            "NAVIGATION_SUCCESS",
            engine="playwright",
            final_url=browser.page.url,
            title=title,
            seconds=round(time.monotonic()-start, 3),
            tokens=0
        )

        return f"Opened {title or target}."

    except Exception:
        failure("PLAYWRIGHT_FAILED")

    # Engine 2: AppleScript
    try:
        event("ENGINE_ATTEMPT", engine="applescript")

        applescript.chrome_navigate(url)

        event(
            "NAVIGATION_DISPATCHED",
            engine="applescript",
            seconds=round(time.monotonic()-start, 3),
            tokens=0
        )

        return f"Sent {target} to Chrome."

    except Exception:
        failure("APPLESCRIPT_FAILED")

    # Engine 3: Native macOS launcher
    try:
        event("ENGINE_ATTEMPT", engine="macos_open")

        subprocess.run(
            ["open", "-a", "Google Chrome", url],
            check=True,
            capture_output=True,
            text=True,
            timeout=10
        )

        event(
            "NAVIGATION_DISPATCHED",
            engine="macos_open",
            seconds=round(time.monotonic()-start, 3),
            tokens=0
        )

        return f"Sent {target} to Chrome."

    except Exception:
        failure("MACOS_OPEN_FAILED")

    event("ALL_ENGINES_FAILED", tokens=0)

    return "All three navigation methods failed."

# Improved natural-language website extraction

def extract_website(text):
    original = text
    text = text.strip()

    # Remove common speech filler
    text = re.sub(
        r"^(?:(?:ok(?:ay)?|hey|please|"
        r"can you|could you|would you)"
        r"[\s,]+)+",
        "", text, flags=re.I
    )

    # Convert spoken domain punctuation
    text = re.sub(r"\s+dot\s+", ".", text, flags=re.I)
    text = re.sub(r"\s*\.\s*", ".", text)
    text = re.sub(r"\s+slash\s+", "/", text, flags=re.I)

    event("SPEECH_NORMALIZED", text=text)

    # Avoid confusing searches with navigation
    if re.search(
        r"\b(?:search|look up|find)\b",
        text, re.I
    ):
        return None

    # Extract an explicit domain from anywhere
    # in a navigation instruction
    navigation_intent = re.search(
        r"\b(?:open|visit|navigate|go to|"
        r"take me to|pull up|load|launch)\b",
        text, re.I
    )

    domain_pattern = (
        r"(?<![@\w])"
        r"(?:https?://)?"
        r"(?:[a-zA-Z0-9]"
        r"(?:[a-zA-Z0-9-]*[a-zA-Z0-9])?\.)+"
        r"[a-zA-Z]{2,63}"
        r"(?::[0-9]+)?"
        r"(?:[/?#][^\s]*)?"
    )

    match = re.search(domain_pattern, text)

    if match and (
        navigation_intent or
        match.group(0).rstrip(".,!?") ==
        text.rstrip(".,!?")
    ):
        target = match.group(0).rstrip(".,!?")

        event(
            "DOMAIN_EXTRACTED",
            target=target
        )

        return target

    # Recognize named websites
    if navigation_intent:
        for name in sorted(SITES, key=len, reverse=True):
            if re.search(
                r"(?<!\w)" + re.escape(name) + r"(?!\w)",
                text, re.I
            ):
                event(
                    "SITE_ALIAS_MATCHED",
                    name=name,
                    target=SITES[name]
                )
                return SITES[name]

    event("NO_WEBSITE_EXTRACTED", text=original)
    return None
