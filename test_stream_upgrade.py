import unittest
from unittest.mock import patch
import browser_extended as b
import browser_commands as c
from offline_checks import setUpModule

class StreamingUpgradeTests(unittest.TestCase):
    def test_commands(self):
        for phrase, expected in [('Close it',('close_tab',None)),('Now open up YouTube',('navigate','https://youtube.com')),('Now search for Cardi B on YouTube on this tab',('navigate','https://www.youtube.com/results?search_query=Cardi+B')),('Play one of the videos on this current tab',('play_result',None))]:
            self.assertEqual(b.parse(phrase),expected)
    def test_url_boundary(self):
        with patch.object(c.subprocess,'run') as run:
            c.execute(('navigate','[https://youtube.com](https://youtube.com)'))
            self.assertIn('https://youtube.com',run.call_args.args[0][-1]); self.assertNotIn('[https',run.call_args.args[0][-1])
            run.reset_mock(); c.execute(('navigate','javascript:alert(1)')); run.assert_not_called()
if __name__=='__main__': unittest.main()
