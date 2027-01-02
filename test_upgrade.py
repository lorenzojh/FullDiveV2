import unittest
from unittest.mock import patch
import voice_router as router
import browser_extended as browser
from offline_checks import setUpModule

class UpgradeTests(unittest.TestCase):
    def test_phrases(self):
        for phrase, expected in [('Search on Google birds', ('navigate','https://www.google.com/search?q=birds')),('Enter into the search bar birds',('type_search','birds')),('Open up Google',('navigate','https://google.com')),('pause it',('media','pause')),('keep scrolling',('scroll',600))]:
            self.assertEqual(browser.parse(phrase),expected)
    def test_context(self):
        router.reset()
        with patch.object(router,'enabled',return_value=True), patch.object(browser,'execute',return_value='Done') as run:
            self.assertEqual(router.ask_agent('Open up'),'What should I open?')
            router.ask_agent('Google'); run.assert_called_with(('navigate','https://google.com'))
            router.ask_agent('scroll down'); router.ask_agent('again'); run.assert_called_with(('scroll',600))
            run.reset_mock(); router.ask_agent('hear me'); router.ask_agent('do not close this tab'); run.assert_not_called()
    def test_disabled(self):
        with patch.object(router,'enabled',return_value=False), patch.object(browser,'execute') as run:
            router.ask_agent('Open Google'); run.assert_not_called()
if __name__=='__main__': unittest.main()
