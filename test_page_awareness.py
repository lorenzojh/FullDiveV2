import os
import unittest
from unittest.mock import patch
import voice_router as router
import webpage_awareness as page
from offline_checks import setUpModule

class PageTests(unittest.TestCase):
    def test_title_and_number(self):
        for phrase, expected in [
            ('Play the video called Space Station',dict(op='find',kind='video',title='space station')),
            ('Open the ChatGPT conversation about FullDive',dict(op='find',kind='conversation',title='fulldive')),
            ('Click the link that says Documentation',dict(op='find',kind='link',title='documentation')),
            ('Highlight number twenty three',dict(op='mark',index=23)),
            ('Click number 7',dict(op='use',index=7)),('Open it',dict(op='use',index=-1)),
            ('Show numbers',dict(op='show',kind='all')),('Highlight all videos',dict(op='show',kind='video')),
            ('Show my conversations',dict(op='show',kind='conversation')),
            ('Clear highlights',dict(op='clear'))]:
            self.assertEqual(page.parse(phrase),expected)

    def test_local(self):
        router.reset()
        with patch.dict(os.environ,FULLDIVE_CLOUD='1'), patch.object(router,'enabled',return_value=True), \
             patch('cloud_intent.prepare') as cloud, patch.object(router.browser,'javascript',return_value='shown') as js:
            router.ask_agent('Show numbers')
            self.assertTrue(page.selection)
            router.ask_agent('Click number two')
            router.ask_agent("Don't click number one")
            self.assertEqual(js.call_count,2)
            cloud.assert_not_called()
            router.reset()
            self.assertIsNone(page.selection)
