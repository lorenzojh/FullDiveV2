import unittest, os
from unittest.mock import patch
import voice_router as v
import cloud_intent as c
import intent_rules as rules
class Tests(unittest.TestCase):
    def test_grammar(self):
        for text in ('new window','open up a new window','open chrome in a new window','create a fresh browser window'):
            self.assertEqual(rules.parse(text),('new_window',None))
        self.assertEqual(rules.parse('close window'),('close_window',None))
    def test_disabled(self):
        with patch.dict(os.environ,{},clear=True): self.assertIsNone(c.prepare('show something'))
    def test_approval(self):
        v.reset()
        with patch.dict(os.environ,{'FULLDIVE_CLOUD':'1','FULLDIVE_SHARED_ROUTER':'0','OPENAI_API_KEY':'fake','FULLDIVE_API_MODEL':'fake'}),patch.object(v,'enabled',return_value=True),patch.object(v.browser,'parse',return_value=None),patch.object(c,'execute',return_value=('new_window',None)) as api,patch.object(v.browser,'execute',return_value='Done') as browser:
            self.assertIn('100',v.ask_agent('create something unusual'));api.assert_not_called()
            self.assertEqual(v.ask_agent('approve api request'),'Done');api.assert_called_once();browser.assert_called_once_with(('new_window',None))
            v.ask_agent('create something unusual');v.ask_agent('cancel');v.ask_agent('approve api request');self.assertEqual(api.call_count,1)
if __name__=='__main__': unittest.main()
