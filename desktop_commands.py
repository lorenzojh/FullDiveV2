import re
import json
import time
import shlex
import tempfile
import subprocess
from pathlib import Path
from diagnostics import event, failure

pending = None

def apple(script, *args):
    result = subprocess.run(
        ["osascript", "-e", script, *args],
        capture_output=True,
        text=True,
        timeout=15
    )

    if result.returncode:
        raise RuntimeError(result.stderr.strip())

    return result.stdout.rstrip("\n")


def activate(app):
    subprocess.run(
        ["open", "-a", app],
        check=True,
        timeout=10
    )


def clipboard(text):
    subprocess.run(
        ["pbcopy"],
        input=text,
        text=True,
        check=True
    )


def get_code_blocks():
    js = """
    (() => {
        if (location.hostname !== 'chatgpt.com')
            return JSON.stringify({error:'Not ChatGPT'});

        const messages = document.querySelectorAll(
            '[data-message-author-role="assistant"]'
        );

        if (!messages.length)
            return JSON.stringify({error:'No assistant message'});

        const latest = messages[messages.length - 1];

        const blocks = Array.from(
            latest.querySelectorAll('pre code')
        ).map(e => ({
            text: e.innerText,
            language: e.className
        }));

        return JSON.stringify({blocks});
    })()
    """

    script = '''
    on run argv
        tell application "Google Chrome"
            return execute active tab of front window ¬
                javascript (item 1 of argv)
        end tell
    end run
    '''

    data = json.loads(apple(script, js))

    if "error" in data:
        raise RuntimeError(data["error"])

    return data["blocks"]


def get_block(index=None):
    blocks = get_code_blocks()

    if not blocks:
        raise RuntimeError("No code blocks found")

    if index is None:
        return blocks[-1]

    if index < 1 or index > len(blocks):
        raise RuntimeError("Code block does not exist")

    return blocks[index - 1]


def prepare(index=None):
    global pending

    pending = None
    block = get_block(index)
    code = block["text"]

    if not code.strip():
        return "The code block is empty."

    pending = {
        "code": code,
        "created": time.monotonic()
    }

    clipboard(code)

    print("\n=== COMMAND PREVIEW ===")
    print(code)
    print("=======================\n")

    event("COMMAND_PREPARED",
          characters=len(code), tokens=0)

    return (
        "Command prepared. Review the preview "
        "in Terminal, then say run the command."
    )


def run_pending():
    global pending

    if pending is None:
        return "No command is prepared."

    task = pending
    pending = None

    if time.monotonic() - task["created"] > 120:
        return "Command expired. Prepare it again."

    # Save multiline commands exactly as extracted.
    with tempfile.NamedTemporaryFile(
        mode="w",
        suffix=".sh",
        prefix="fulldive-",
        delete=False
    ) as f:
        f.write(task["code"])
        path = f.name

    # Open a separate Terminal session rather than
    # typing into an unknown running process.
    command = (
        "/bin/bash " + shlex.quote(path)
        + "; result=$?; echo \"Exit status: $result\""
    )

    script = '''
    on run argv
        tell application "Terminal"
            activate
            do script (item 1 of argv)
        end tell
    end run
    '''

    apple(script, command)

    event("TERMINAL_COMMAND_DISPATCHED",
          tokens=0)

    return "Command sent to a new Terminal session."


def handle(text):
    global pending

    text = text.strip().rstrip(".!?").lower()

    text = re.sub(
        r"^(?:(?:okay|ok|please|can you|"
        r"could you|would you)[\\s,]+)+",
        "", text
    )

    if text in (
        "cancel the command",
        "cancel command",
        "discard the command"
    ):
        pending = None
        return "Command cancelled."

    if text in (
        "run the command",
        "execute the command",
        "run prepared command"
    ):
        return run_pending()

    if text in (
        "run the latest terminal command",
        "run the latest command from chatgpt",
        "prepare the latest command",
        "run the latest code block"
    ):
        return prepare()

    match = re.fullmatch(
        r"(?:prepare|run) (?:code )?block (\\d+)",
        text
    )

    if match:
        return prepare(int(match.group(1)))

    if text in (
        "copy the latest code block",
        "copy the last code block",
        "copy the latest command",
        "copy the code"
    ):
        clipboard(get_block()["text"])
        return "Copied the latest code block."

    numbers = {
        "first": 1,
        "second": 2,
        "third": 3,
        "fourth": 4,
        "fifth": 5
    }

    match = re.fullmatch(
        r"copy (?:the )?(\\w+) code block",
        text
    )

    if match:
        value = match.group(1)
        index = numbers.get(value)

        if value.isdigit():
            index = int(value)

        if index:
            clipboard(get_block(index)["text"])
            return f"Copied code block {index}."

    apps = {
        "open terminal": "Terminal",
        "switch to terminal": "Terminal",
        "switch to chrome": "Google Chrome",
        "switch to the browser": "Google Chrome",
        "switch to finder": "Finder"
    }

    if text in apps:
        activate(apps[text])
        return "Switched to " + apps[text]

    return None
