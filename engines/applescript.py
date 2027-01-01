import subprocess

def run(script):
    result = subprocess.run(
        ["osascript", "-e", script],
        capture_output=True,
        text=True,
        timeout=15
    )
    if result.returncode:
        raise RuntimeError(result.stderr.strip())
    return result.stdout.strip()

def open_app(name):
    subprocess.run(["open", "-a", name], check=True)
    return f"Opened {name}"

def active_app():
    return run(
        'tell application "System Events" to get '
        'name of first application process '
        'whose frontmost is true'
    )

def chrome_tabs():
    return run(
        'tell application "Google Chrome" '
        'to get title of every tab of every window'
    )

def chrome_url():
    return run(
        'tell application "Google Chrome" '
        'to get URL of active tab of front window'
    )

def chrome_navigate(url):
    import json
    return run(
        'tell application "Google Chrome"\n'
        'activate\n'
        'if (count of windows) is 0 then make new window\n'
        'set URL of active tab of front window to '
        + json.dumps(url) + '\n'
        'end tell'
    )
