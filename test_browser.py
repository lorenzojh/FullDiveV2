from browser_extended import parse

tests = [
    ("Open YouTube", "navigate"),
    ("Open YouTube in the browser", "navigate"),
    ("Go to wikipedia.org", "navigate"),
    ("Go to yahoo.com", "navigate"),
    ("Visit example.net", "navigate"),
    ("Open a new tab", "new_tab"),
    ("Open another tab", "new_tab"),
    ("Close this tab", "close_tab"),
    ("Reopen the last closed tab", "restore_tab"),
    ("Switch to the next tab", "next_tab"),
    ("Switch to the previous tab", "previous_tab"),
    ("Go to the third tab", "select_tab"),
    ("Switch to tab 2", "select_tab"),
    ("Go back a page", "back"),
    ("Go forward", "forward"),
    ("Refresh this page", "reload"),
    ("Scroll down a little", "scroll"),
    ("Scroll up", "scroll"),
    ("Scroll to the bottom", "scroll_edge"),
    ("Search Google for Python", "navigate"),
    ("Search YouTube for Linux", "navigate"),
    ("Look up Einstein on Wikipedia", "navigate"),
    ("Zoom in", "zoom_in"),
    ("Zoom out", "zoom_out"),
    ("Press Enter", "enter"),
    ("Press Escape", "escape"),
    ("Click the About link", "click"),
    ("Type hello into the search box", "type_search"),
    ("Type hello world", "type"),
    ("Read this page", "read_page"),
    ("What tabs are open", "list_tabs"),
    ("What website am I on", "page_info"),
]

passed = 0

for speech, expected in tests:
    try:
        action = parse(speech)
        success = action and action[0] == expected
        passed += int(bool(success))

        print(
            f"{'PASS' if success else 'FAIL'} | "
            f"{speech} -> {action}"
        )
    except Exception as error:
        print(f"FAIL | {speech} | {error}")

print(f"\n{passed}/{len(tests)} tests passed")
print("AI tokens consumed: 0")

if passed != len(tests):
    raise SystemExit(1)
