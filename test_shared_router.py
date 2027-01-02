import os
import unittest
from unittest.mock import patch, Mock
import json
import shared_router as s

def command(kind, target="auto", **fields):
    return {"version":1,"target":target,"action":{"kind":kind,**fields}}

class SharedRouterTests(unittest.TestCase):
    def test_translation(self):
        for value, expected in [
            (command("open_browser", "chrome"), ("open_browser", None)),
            (command("new_tab", "chrome"), ("new_tab", None)),
            (command("scroll", pixels=-250), ("scroll",-250)),
            (command("zoom", steps=0), ("zoom_reset",None)),
            (command("key", key="enter"), ("enter",None)),
            (command("type_text", text="Hello World"), ("type","Hello World")),
            (command("navigate", url="https://example.com:8080/a"), ("navigate","https://example.com:8080/a")),
        ]:
            self.assertEqual(s.to_mac_action(value),expected)

    def test_invalid_or_unsupported(self):
        for target in ["brave","edge","default"]:
            with self.assertRaises(s.SharedRouteError):
                s.to_mac_action(command("new_tab",target))
        for value in [command("shell"),command("scroll",pixels=True),
                      command("navigate",url="file:///tmp/test"),
                      command("navigate",url="https://user@site.com"),
                      command("navigate",url="https://site.com:99999"),
                      command("navigate",url="https://site.com/a b")]:
            with self.assertRaises(s.SharedRouterUnavailable):
                s.to_mac_action(value)

    def test_subprocess_no_shell_and_no_fallback_on_rejection(self):
        reply = Mock(stdout=json.dumps({"status":"matched","command":command("new_tab")}))
        with patch.object(s.subprocess,"run",return_value=reply) as run:
            self.assertEqual(s.shared_parse("new tab"),("new_tab",None))
            self.assertEqual(run.call_args[1]["input"],"new tab")
            self.assertEqual(run.call_args[1]["timeout"],s.TIMEOUT)
            self.assertNotIn("shell",run.call_args[1])
        legacy = Mock(return_value=("new_tab",None))
        with patch.dict(os.environ,{"FULLDIVE_SHARED_ROUTER":"1"}), patch.object(s,"shared_parse",side_effect=s.SharedRouteError("rejected")):
            with self.assertRaises(s.SharedRouteError): s.parse_runtime("bad",legacy)
            legacy.assert_not_called()

    def test_opt_in_and_legacy_fallback(self):
        legacy = Mock(return_value=("close_window",None))
        with patch.dict(os.environ,{"FULLDIVE_SHARED_ROUTER":"0"}), patch.object(s,"shared_parse") as shared:
            self.assertEqual(s.parse_runtime("close window",legacy),("close_window",None))
            shared.assert_not_called()
        with patch.dict(os.environ,{"FULLDIVE_SHARED_ROUTER":"1"}), patch.object(s,"shared_parse",return_value=None):
            self.assertEqual(s.parse_runtime("close window",legacy),("close_window",None))
        with patch.dict(os.environ,{"FULLDIVE_SHARED_ROUTER":"1"}), patch.object(s,"shared_parse",side_effect=s.SharedRouterUnavailable("missing")):
            with self.assertRaises(s.SharedRouteError): s.parse_runtime("close window",legacy)

    def test_voice_router_uses_shared_result_without_execution_in_test(self):
        import voice_router as v
        v.reset()
        with patch.dict(os.environ,{"FULLDIVE_SHARED_ROUTER":"1"}), patch.object(v,"enabled",return_value=True), patch.object(s,"shared_parse",return_value=("scroll",250)), patch.object(v.browser,"execute",return_value="Done") as execute:
            self.assertEqual(v.ask_agent("scroll a little down"),"Done")
            execute.assert_called_once_with(("scroll",250))
        v.reset()

if __name__ == "__main__":
    unittest.main()
