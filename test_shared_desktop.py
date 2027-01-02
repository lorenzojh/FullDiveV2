import json
import os
import unittest
from unittest.mock import Mock, patch
from shared_desktop import DesktopRequest, decode, execute
import shared_router as s
import voice_router as v


def envelope(kind, **fields):
    return {"version": 1, "action": dict(kind=kind, **fields)}


class DesktopPilotTests(unittest.TestCase):
    def tearDown(self):
        v.reset()

    def test_strict_contract(self):
        self.assertEqual(decode(envelope("active_window")), DesktopRequest("active_window"))
        self.assertEqual(decode(envelope("launch", app="calculator")), DesktopRequest("launch", "calculator"))
        self.assertEqual(decode(envelope("launch", app={"registered": "Other"})), DesktopRequest("unsupported_launch"))
        for bad in [envelope("shell"), envelope("launch", app="brave"),
                    envelope("active_window", extra=True), envelope("click", label=""),
                    envelope("click", label="x\ny"), envelope("set_text", text="x"*4097),
                    {"version": True, "action": {"kind": "active_window"}}]:
            with self.assertRaises(ValueError):
                decode(bad)

    def test_opt_in_transport(self):
        reply = Mock(stdout=json.dumps({"status": "desktop_matched",
                                       "command": envelope("focused_element")}))
        with patch.object(s.subprocess, "run", return_value=reply) as run:
            self.assertEqual(s.shared_parse("focused element", include_desktop=True),
                             DesktopRequest("focused_element"))
            self.assertEqual(run.call_args[0][0][-1], "--include-desktop")
            self.assertNotIn("shell", run.call_args[1])
            with self.assertRaises(s.SharedRouterUnavailable):
                s.shared_parse("focused element")

    def test_native_reads_launch_and_unsupported(self):
        ax, apple = Mock(), Mock()
        ax.active_window.return_value = {"app": "Example", "window": "Test"}
        ax.inspect.return_value = {"elements": []}
        ax.focused_element.side_effect = PermissionError()
        with patch.dict("sys.modules", {"engines.accessibility": ax,
                                       "engines.applescript": apple}), patch("engines.accessibility", ax, create=True), patch("engines.applescript", apple, create=True):
            self.assertIn("Test", execute(decode(envelope("active_window"))))
            self.assertIn("elements", execute(decode(envelope("inspect_active_window"))))
            self.assertIn("permission", execute(decode(envelope("focused_element"))))
            self.assertIn("Calculator", execute(decode(envelope("launch", app="calculator"))))
            apple.open_app.assert_called_once_with("Calculator")
            apple.reset_mock()
            for request in [decode(envelope("launch", app="power_shell")),
                            decode(envelope("click", label="Save")),
                            decode(envelope("set_text", text="hi")),
                            decode(envelope("list_windows")),
                            decode(envelope("read_screen")),
                            decode(envelope("launch", app={"registered": "Other"}))]:
                self.assertIn("not supported", execute(request))
            apple.open_app.assert_not_called()

    def test_voice_routes_only_to_desktop_and_clears_context(self):
        v.reset()
        v.last_action = ("scroll", 600)
        with patch.object(v, "enabled", return_value=True), patch.object(v, "parse_runtime", return_value=DesktopRequest("active_window")), patch.object(v, "execute_desktop", return_value="Window") as desktop, patch.object(v.browser, "execute") as browser, patch("cloud_intent.prepare") as cloud:
            self.assertEqual(v.ask_agent("active window"), "Window")
            desktop.assert_called_once_with(DesktopRequest("active_window"))
            browser.assert_not_called()
            cloud.assert_not_called()
            self.assertIsNone(v.last_action)

    def test_malformed_desktop_does_not_fall_back(self):
        legacy = Mock()
        reply = Mock(stdout=json.dumps({"status": "desktop_matched", "command": envelope("shell")}))
        with patch.dict(os.environ, {"FULLDIVE_SHARED_ROUTER":"1", "FULLDIVE_SHARED_DESKTOP":"1"}), patch.object(s.subprocess,"run",return_value=reply):
            with self.assertRaises(s.SharedRouteError):
                s.parse_runtime("bad", legacy)
            legacy.assert_not_called()


if __name__ == "__main__":
    unittest.main()
