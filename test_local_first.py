"""Context, approval, and missing-target regressions for ordinary Mac use."""
import os
import unittest
from unittest.mock import patch
import browser_extended as browser
import cloud_intent as cloud
import voice_router as voice
from offline_checks import setUpModule
from tools import check_commands


class LocalFirst(unittest.TestCase):
    def setUp(self):
        voice.reset()
        self.addCleanup(voice.reset)
        self.enterContext(patch.dict(os.environ, FULLDIVE_CLOUD='1'))
        self.enterContext(patch.object(voice, 'enabled', return_value=True))

    def test_reference(self):
        rows = check_commands.cases()
        check_commands.verify(rows)
        self.assertEqual(check_commands.render(rows),
                         (check_commands.ROOT/'COMMANDS.md').read_text(encoding='utf8'))

    def test_current_site_changes_between_commands(self):
        with patch.object(browser, 'chrome', side_effect=[
                'https://www.youtube.com/watch?v=1', 'https://en.wikipedia.org/',
                'https://youtube.com.example.org/']) as read, \
                patch.object(browser,'execute',return_value='Done') as run, \
                patch.object(cloud,'prepare') as fallback:
            for phrase, url in [
                ('Search for red birds','https://www.youtube.com/results?search_query=red+birds'),
                ('Look up red birds','https://en.wikipedia.org/wiki/Special:Search?search=red+birds'),
                ('Search for red birds','https://www.google.com/search?q=red+birds'),
                ('Search for red birds on Google','https://www.google.com/search?q=red+birds')]:
                self.assertEqual(voice.ask_agent(phrase),'Done')
                run.assert_called_with(('navigate',url))
            self.assertEqual(read.call_count,3)
            fallback.assert_not_called()

    def test_no_wrong_direction_and_no_negative_commands(self):
        with patch.object(browser,'keyboard') as keyboard, patch.object(cloud,'prepare') as fallback:
            for phrase in ('Increase zoom to max', 'Increase zoom all the way'):
                self.assertIn('one step',voice.ask_agent(phrase))
            for phrase in ('Don’t press command W', 'do not press command T'):
                self.assertEqual(voice.ask_agent(phrase),'')
            keyboard.assert_not_called()
            fallback.assert_not_called()

    def test_missing_target_does_not_become_an_api_retry(self):
        with patch.object(browser,'javascript',return_value='missing'), patch.object(cloud,'prepare') as fallback:
            for phrase in ('Play the next video','Play the third video','Click subscribe'):
                self.assertTrue(voice.ask_agent(phrase).startswith("I couldn't"))
            fallback.assert_not_called()

    def test_approval_must_be_recent_enabled_and_uninterrupted(self):
        with patch.object(cloud,'execute') as send:
            for interruption in ['disabled','expired','cancel','do not approve','reset']:
                with patch.dict(os.environ,FULLDIVE_CLOUD='1'):
                    self.assertIn('100',voice.ask_agent('create something unusual'))
                    if interruption=='disabled': os.environ['FULLDIVE_CLOUD']='0'
                    elif interruption=='expired': voice.api_pending=(voice.api_pending[0],-100)
                    elif interruption=='reset': voice.reset()
                    else: voice.ask_agent(interruption)
                    self.assertEqual(voice.ask_agent('approve api request'),'No pending API request.')
            send.assert_not_called()

if __name__=='__main__':
    unittest.main()
