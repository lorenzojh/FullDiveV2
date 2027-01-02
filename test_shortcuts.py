"""Offline tests; native Chrome actions are mocked and no APIs are called."""
import json, os, unittest
from pathlib import Path
from unittest.mock import patch
import browser_extended as browser
import browser_shortcuts as keys
import voice_router as router
import cloud_intent

SEQUENCE = json.loads((Path(__file__).parent/'docs/shortcut-sequence.json').read_text())

from offline_checks import setUpModule

class ShortcutTests(unittest.TestCase):
    def test_normal_routes(self):
        router.reset()
        with patch.dict(os.environ, {'FULLDIVE_CLOUD':'1'}), \
                patch.object(router,'enabled',return_value=True), \
                patch.object(browser,'execute',return_value='Done') as execute, \
                patch.object(cloud_intent,'prepare') as cloud:
            for phrase, expected in SEQUENCE:
                with self.subTest(phrase=phrase):
                    execute.reset_mock()
                    self.assertEqual(browser.parse(phrase), tuple(expected))
                    self.assertEqual(router.ask_agent(phrase),'Done')
                    execute.assert_called_once_with(tuple(expected))
            cloud.assert_not_called()

    def test_normal_executor_dispatch(self):
        # Exercise real Python executor and leave every native operation mocked.
        router.reset()
        with patch.dict(os.environ, {'FULLDIVE_CLOUD':'1'}), \
                patch.object(router,'enabled',return_value=True), \
                patch.object(browser,'keyboard') as keyboard, \
                patch.object(browser,'chrome') as chrome, \
                patch.object(browser,'javascript') as js, \
                patch.object(browser,'apple') as apple, \
                patch.object(browser.subprocess,'run') as process, \
                patch.object(cloud_intent,'prepare') as cloud:
            for phrase, expected in SEQUENCE:
                with self.subTest(phrase=phrase):
                    for mock in (keyboard,chrome,js,apple,process): mock.reset_mock()
                    response=router.ask_agent(phrase)
                    self.assertTrue(response)
                    self.assertFalse(response.startswith(("I couldn't","Chrome could not","Command failed","Invalid URL")))
                    kind,value=expected
                    if kind=='key': keyboard.assert_called_once_with(*keys.chord(value))
                    elif kind=='navigate': self.assertIn(value,process.call_args.args[0][-1])
                    elif kind=='new_tab': self.assertIn('make new tab',process.call_args.args[0][-1])
                    elif kind=='scroll': js.assert_called_once_with(f'window.scrollBy(0, {value})')
                    elif kind=='type': self.assertIn(json.dumps(value),apple.call_args.args[0])
                    elif kind in ('zoom_in','zoom_reset','enter','escape'): keyboard.assert_called_once()
                    else: chrome.assert_called_once()
            cloud.assert_not_called()

    def test_every_allowed_key_and_chord(self):
        cases = [(key, key) for key in sorted(keys.SINGLE) if key not in ('enter','escape')]
        cases += [(mods+' '+key, mods+'+'+key) for mods, values in keys.ALLOWED.items() for key in sorted(values)]
        cases += [('the F key','f'),('command plus shift plus t','command+shift+t'),
                  ('command plus','command+equals'),('right arrow key','right'),
                  ('question mark','shift+slash'),('space bar','space')]
        with patch.object(browser,'keyboard') as keyboard:
            for spoken, expected in cases:
                with self.subTest(spoken=spoken):
                    action=browser.parse('Press '+spoken)
                    self.assertEqual(action,('key',expected))
                    keyboard.reset_mock()
                    self.assertEqual(browser.execute(action),'Shortcut sent.')
                    keyboard.assert_called_once_with(*keys.chord(expected))

    def test_native_key_codes(self):
        expected={'f':(3,''),'shift+slash':(44,'shift down'),
                  'command+l':(37,'command down'),'command+shift+t':(17,'command down, shift down'),
                  'control+tab':(48,'control down'),'command+equals':(24,'command down'),
                  'right':(124,''),'space':(49,'')}
        for value, result in expected.items():
            self.assertEqual(keys.chord(value),result)
        with patch.object(browser,'apple',return_value='') as native:
            browser.execute(('key','command+shift+t'))
            script=native.call_args.args[0]
            self.assertIn('tell process "Google Chrome"',script)
            self.assertIn('if not frontmost then error',script)
            self.assertIn('key code 17 using {command down, shift down}',script)

    def test_named_shortcuts(self):
        for phrase, expected in keys.NAMED.items():
            with self.subTest(phrase=phrase):
                self.assertEqual(browser.parse(phrase),('key',expected))
                keys.chord(expected)

    def test_reject_unknown_or_global_shortcuts(self):
        with patch.object(browser,'keyboard') as keyboard:
            for phrase in ('Press command Q','Press command Tab','Press command Space',
                           'Press command option escape','Press mysterious key','Press F12'):
                action=browser.parse(phrase)
                self.assertEqual(action,('shortcut_invalid',None))
                self.assertTrue(browser.execute(action).startswith("I couldn't"))
            self.assertTrue(browser.execute(('key','command+q')).startswith("I couldn't"))
            keyboard.assert_not_called()
        self.assertEqual(browser.parse('Click About link'),('click','About'))

    def test_log_regressions(self):
        for phrase, expected in [
            ('Hit F key',('key','f')),('Click the question key',('key','shift+slash')),
            ('Yeah pause the video',('media','pause')),
            ('Turn up the volume',('media','volume_up')),
            ('Fast forward through the video',('media','seek_forward')),
            ('Play the third video',('play_result',3)),
            ('Go to YouTube and search space station',('navigate','https://www.youtube.com/results?search_query=space+station')),
            ('Search for Alaska in the search bar on Wikipedia',('navigate','https://en.wikipedia.org/wiki/Special:Search?search=Alaska')),
        ]:
            with self.subTest(phrase=phrase): self.assertEqual(browser.parse(phrase),expected)
        with patch.object(browser,'javascript',return_value='requested') as js:
            self.assertIn('result 3',browser.execute(('play_result',3)))
            self.assertIn('links[2]',js.call_args.args[0])
            self.assertIn('seen.has(id)',js.call_args.args[0])
            self.assertEqual(browser.execute(('media','volume_up')),'Media action requested.')
            self.assertIn('e.volume',js.call_args.args[0])

if __name__=='__main__': unittest.main()
