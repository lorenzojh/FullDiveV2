import unittest
from unittest.mock import patch
import browser_extended as b
import voice_router as v
from intent_rules import ALIASES
from offline_checks import setUpModule

class Tests(unittest.TestCase):
    def test_aliases(self):
        self.assertGreaterEqual(len(ALIASES),100)
        for phrase,action in ALIASES.items():
            with self.subTest(phrase=phrase): self.assertEqual(b.parse(phrase),action)
    def test_context(self):
        v.reset()
        with patch.object(v,'enabled',return_value=True),patch.object(b,'execute',return_value='Done') as execute:
            v.ask_agent('Switch to tab two');v.ask_agent('Next');execute.assert_called_with(('next_tab',None))
            v.ask_agent('Scroll up');v.ask_agent('a little more');execute.assert_called_with(('scroll',-250))
            execute.reset_mock();v.ask_agent('Search for');v.ask_agent('What in the world');execute.assert_not_called()
            self.assertEqual(v.ask_agent('Open'),'What should I open?')
    def test_dom(self):
        with patch.object(b,'javascript',return_value='requested') as js:
            self.assertIn('Opened',b.execute(('play_result',None)));self.assertIn('getBoundingClientRect',js.call_args.args[0])
        with patch.object(b,'chrome') as chrome:
            b.execute(('close_window',None));chrome.assert_called_once_with('close front window')
if __name__=='__main__':unittest.main()
