"""Test normal voice routing and rebuild the checked Mac phrasebook."""
from pathlib import Path
import argparse
import json
import os
import sys
from unittest.mock import Mock, patch
from urllib.parse import parse_qs, urlsplit

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
import browser_extended as browser
import browser_shortcuts as keys
import cloud_intent
import diagnostics
import voice_router as router


def cases():
    rows = []
    for name in ('commands', 'regressions'):
        rows.extend(json.loads((ROOT/'docs'/f'{name}.json').read_text(encoding='utf8')))
    if len({phrase.casefold() for phrase, _, _ in rows}) != len(rows):
        raise ValueError('Duplicate command in fixtures')
    return rows


def verify(rows):
    semantic = Mock()
    failures = []
    with patch.dict(os.environ, FULLDIVE_CLOUD='1'), \
            patch.dict(sys.modules, semantic_router=semantic), \
            patch.object(diagnostics.logger, 'disabled', True), \
            patch.object(diagnostics, 'activity'), \
            patch.object(router, 'enabled', return_value=True), \
            patch.object(cloud_intent, 'prepare') as prepare, \
            patch.object(cloud_intent, 'execute') as api, \
            patch.object(browser, 'execute', wraps=browser.execute) as run, \
            patch.object(browser, 'chrome', return_value='https://example.com/') as chrome, \
            patch.object(browser, 'apple') as apple, \
            patch.object(browser, 'javascript') as js, \
            patch.object(browser.subprocess, 'run') as process:
        for phrase, kind, value in rows:
            router.reset()
            for m in (prepare, api, semantic, run, js, process, chrome, apple):
                m.reset_mock()
            js.return_value = {'click':'CLICKED', 'type_search':'TYPED'}.get(kind,'requested')
            try:
                expected = (kind, value)
                parsed = browser.parse(phrase)
                if parsed != expected:
                    raise AssertionError(f'parsed {parsed}, expected {expected}')
                reply = router.ask_agent(phrase)
                run.assert_called_once_with(expected)
                prepare.assert_not_called()
                api.assert_not_called()
                semantic.parse.assert_not_called()
                if not reply or reply.startswith(("I couldn't", "Chrome could not", "Command failed",
                                                  "Invalid URL", "Enable Accessibility")):
                    raise AssertionError(reply)
                if not any(m.called for m in (js, apple, process, chrome)):
                    raise AssertionError('No browser dispatch')
                if kind == 'key':
                    code, mods = keys.chord(value)
                    native = 'key code ' + str(code) + (' using {' + mods + '}' if mods else '')
                    if native not in apple.call_args.args[0].splitlines():
                        raise AssertionError('Wrong key dispatch')
                if kind == 'navigate' and json.dumps(value) not in process.call_args.args[0][-1]:
                    raise AssertionError('Wrong destination')
            except Exception as error:
                failures.append(f'{phrase!r}: {error}')
    router.reset()
    if failures:
        raise AssertionError('\n'.join(failures))


def describe(phrase, kind, value):
    if kind == 'navigate':
        u = urlsplit(value)
        if u.hostname == 'mail.google.com':
            return 'Open a Gmail draft while signed in'
        if u.query:
            where = 'active YouTube or Wikipedia tab, otherwise Google' if phrase.lower() in (
                'search for birds','look up birds') else u.hostname
            return 'Search ' + where + ' for ' + next(iter(parse_qs(u.query).values()))[0]
        return 'Open ' + u.hostname
    if kind == 'key':
        return 'Send ' + value.replace('+',' + ').title()
    if kind == 'play_result':
        return 'Open visible YouTube video link ' + str(value or 1)
    if kind == 'media':
        return {'seek_forward':'Skip ahead 10 seconds', 'seek_back':'Rewind 10 seconds',
                'volume_up':'Raise player volume 10 points', 'volume_down':'Lower player volume 10 points',
                'next_video':'Use the YouTube Next button'}.get(value, value.title() + ' media')
    if kind == 'scroll':
        return f'Scroll {"down" if value > 0 else "up"} {abs(value)} pixels'
    if kind == 'zoom_in': return 'Zoom in one step'
    if kind == 'zoom_out': return 'Zoom out one step'
    if kind == 'scroll_edge': return 'Go to the ' + value
    if kind == 'select_tab': return 'Switch to tab ' + str(value)
    if kind == 'tab_title': return 'Switch to the unique tab matching ' + value
    if kind == 'click': return 'Click the unique matching control labelled ' + value
    if kind == 'type_search': return 'Enter ' + value + ' in a search field'
    if kind == 'type': return 'Type ' + value + ' at the cursor'
    if kind == 'site_search': return 'Search the current site for ' + value
    return {'restore_tab':'Reopen the last closed tab', 'page_info':'Get the page title',
            'list_elements':'List up to 20 visible controls', 'read_page':'Read up to 600 characters',
            'find':'Open Chrome Find', 'open_browser':'Open Chrome', 'copy_url':'Copy page URL',
            'zoom_reset':'Reset zoom', 'back':'Go back in history', 'forward':'Go forward in history'
            }.get(kind,kind.replace('_',' ').capitalize())


def render(rows):
    sections = [
        ('Sites and searches','navigate open_browser site_search',
         'Search for birds follows the current YouTube or Wikipedia tab. Name Google explicitly to override this. Websites need a connection. Gmail opens a draft only.'),
        ('Tabs and windows','new_tab close_tab restore_tab next_tab previous_tab select_tab tab_title list_tabs new_window close_window',
         'Use an ordinary Chrome window. Numbered tabs must exist. Restoring requires a recently closed tab.'),
        ('Navigation, scrolling and zoom','back forward reload scroll scroll_edge zoom_in zoom_out zoom_reset',
         'History must exist. Scroll on a long page. Each zoom command changes one step unless resetting.'),
        ('Video and sound','play_result media',
         'Keep a single player visible. Seeking needs recorded media. YouTube result numbers count distinct visible video links in page order. Next needs a visible Next button.'),
        ('Page controls and text','click type type_search copy_url copy_selection select_all paste enter escape find read_page page_info list_elements',
         'Check the focused field before typing, pasting or pressing Enter. Buttons need a unique exact label. Search fields must be focused or unique.'),
        ('Keyboard shortcuts','key',
         'Chrome receives physical US-layout keys. Focus determines the effect. A player shortcut like F only works when the player handles it. Single letters can be misheard.'),
    ]
    lines = ['# FullDive | Mac Chrome voice commands','',
        f'**{len(rows)} distinct utterances checked** through the normal local router and Python executor with cloud enabled. No phrase invoked a language model. Chrome, keyboard input and the page were simulated. Live microphone accuracy and page changes still need a Mac check.','',
        '## Start here','',
        'Open a regular Chrome window. Launch FullDive normally and activate listening. Wait for the visible result after each phrase. For a first run, try these in order.','',
        '1. Open Wikipedia and search for solar system','2. Scroll down','3. Scroll up','4. Zoom in','5. Reset zoom','6. Open a new browser tab','7. Press command L','8. Type example.com','9. Press Enter','10. Switch to the previous tab','',
        'The normal launcher is `bash launch.sh`. For speech and optional DeepSeek use `FULLDIVE_CLOUD=1 FULLDIVE_SPEAK=1 bash launch.sh`. Chrome keyboard control needs macOS Accessibility permission. Page and media controls depend on Chrome allowing JavaScript from Apple Events.','',
        '## How to use the list','',
        'Each row gives one exact spoken example. Several phrases can invoke the same action. For YouTube playback, search first, wait for results and then request a visible video.','',
        'After local rules and eligible semantic matching, a difficult eligible command can trigger a DeepSeek approval prompt. The app estimates total tokens and warns above 100. The estimate is not a spending cap. Say “Approve API request” within 20 seconds or “Cancel”. Only the fixed cloud action set is available.','']
    count = 0
    for title,kinds,note in sections:
        selected = [x for x in rows if x[1] in kinds.split()]
        lines += [f'## {title}', '', note, '', '| Say | Expected action |','| --- | --- |']
        for phrase,kind,value in selected:
            lines.append(f'| {phrase} | {describe(phrase,kind,value)} |')
            count += 1
        lines.append('')
    if count != len(rows):
        raise ValueError('Unlisted command category')
    lines += ['## Keeping the reference current','',
        'After a failure, compare `SPEECH_TRANSCRIBED`, `REGEX_MATCH` and the browser outcome in `bash monitor.sh`. A dispatch log only shows that a request was sent. Record a sanitized example and the intended action in `docs/regressions.json`. Run `.venv/bin/python tools/check_commands.py` to reproduce the mismatch, fix the rule, then use `--write` to rebuild this file after all checks pass. Use `test_local_first.py` for missing targets, blocked actions and multi-command context.','']
    return '\n'.join(lines)


def main():
    args = argparse.ArgumentParser()
    args.add_argument('--write', action='store_true', help='Update COMMANDS.md after verification')
    rows = cases()
    verify(rows)
    doc = render(rows)
    path = ROOT/'COMMANDS.md'
    if args.parse_args().write:
        path.write_text(doc, encoding='utf8')
    if path.read_text(encoding='utf8') != doc:
        raise SystemExit('Stale COMMANDS.md. Review fixtures and run with --write.')
    print(f'{len(rows)}/{len(rows)} local routes and mocked dispatches passed. No live automation or API calls.')


if __name__ == '__main__':
    main()
