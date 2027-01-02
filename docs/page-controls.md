# FullDive | Voice selection on Chrome for Mac

Use the normal launcher. Enable Chrome’s View → Developer → Allow JavaScript from Apple Events only if you trust local automation on this Mac. There is no new model, browser extension, screenshot capture or paid inference for recognized page commands. Existing speech transcripts may still appear in local logs. The spoken title is matched inside the active page, so avoid using this feature on untrusted sites.

## First live check

1. Open a regular web page with several links. Say **Show numbers**. Look for teal outlines and labels.
2. Say **Highlight number two** using a number you see. The chosen outline should turn gold.
3. Check its destination, then say **Open it**. Try this first on an ordinary informational link.
4. Go back, say **Highlight links**, then **Clear highlights**.
5. Say **Show numbers** again. Scroll enough to move the target. The old number should be rejected if the element moved. Refresh the numbers after any page changes.

## Commands

| Say | Effect |
| --- | --- |
| Show numbers | Label up to 50 detected controls in the viewport |
| Highlight buttons | Label buttons |
| Highlight fields | Label input fields |
| Highlight the search bar | Mark visible search fields |
| Highlight all videos | Mark visible YouTube video links |
| Show my conversations | Mark visible ChatGPT conversation links |
| Highlight links | Label page links |
| Highlight anything containing Python | Look for Python in control labels |
| Highlight the video called Space Station | Preview a matching title |
| Play the video called Space Station | Open a matching YouTube link |
| Open the video with Linux in the title | Match a title phrase |
| Open the ChatGPT conversation called FullDive | Open an already visible conversation |
| Open the conversation about Python | Match a conversation title |
| Click the link that says Documentation | Select a link by label |
| Click the button called Settings | Select an exact button or show candidates |
| Open the one about Python | Search the last highlighted group |
| Click number three | Activate control 3 or focus its field |
| Highlight number three | Select 3 for a follow-up |
| Open it | Activate the gold selection |
| Clear highlights | Remove numbers and forget the selection |

Open YouTube or ChatGPT first. Wait for results or expand the chat sidebar yourself. Replace sample titles with visible text. One exact match or one whole-phrase link match of at least four characters can open immediately. Typos and ambiguous matches require a number. Short-term selection lasts 30 seconds from the latest overlay. Switching pages, changing a label or moving the target can invalidate it. Clicks can have real effects. Check the highlighted target first.

Only the current page’s exposed HTML controls are covered. Offscreen history, browser chrome, canvas pixels, embedded frames, closed shadow trees and some custom controls are outside this version. Opening a video does not guarantee autoplay. A click request does not verify page load. Local tests simulate the DOM. For development, run python -m unittest test_page_awareness and optionally node test_page_controls.js.
