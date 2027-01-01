import json
from urllib.parse import quote_plus
from engines import accessibility, applescript
from engines.shell import Shell
from engines.browser import Browser

shell = Shell()
browser = Browser()

def route(text):
    command = text.strip()
    lower = command.lower()

    if lower == "active app":
        return accessibility.frontmost()

    if lower == "inspect desktop":
        return accessibility.inspect()

    if lower == "focused element":
        return accessibility.focused_element()

    if lower == "chrome tabs":
        return applescript.chrome_tabs()

    if lower == "chrome url":
        return applescript.chrome_url()

    if lower.startswith("open app "):
        return applescript.open_app(command[9:])

    if lower.startswith("cd "):
        return shell.change_directory(command[3:])

    if lower in ("pwd", "ls", "whoami", "uptime", "df"):
        return shell.execute([lower])

    if lower == "git status":
        return shell.git_status()

    if lower.startswith("search wikipedia for "):
        query = command[21:]
        return browser.navigate(
            "https://en.wikipedia.org/wiki/Special:Search"
            "?search=" + quote_plus(query)
        )

    if lower.startswith("search google for "):
        query = command[18:]
        return browser.navigate(
            "https://www.google.com/search?q="
            + quote_plus(query)
        )

    if lower.startswith("navigate "):
        url = command[9:]
        if not url.startswith(("https://", "http://")):
            url = "https://" + url
        return browser.navigate(url)

    if lower == "inspect page":
        return browser.inspect()

    if lower == "read page":
        return browser.read()

    if lower.startswith("click "):
        return browser.click(command[6:])

    if lower == "scroll down":
        return browser.scroll()

    if lower == "scroll up":
        return browser.scroll(-600)

    return "No local handler found. AI is disabled."

print("FullDive V2 — Local Control Engine")
print("No API key required.")
print("Type exit to quit.")

try:
    while True:
        command = input("\nFullDive > ")

        if command.lower() == "exit":
            break

        try:
            result = route(command)
            if isinstance(result, (dict, list)):
                print(json.dumps(result, indent=2, default=str))
            else:
                print(result)
        except Exception as error:
            print("Engine error:", error)
finally:
    browser.close()
