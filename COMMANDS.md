# FullDive | Mac Chrome voice commands

**457 distinct utterances checked** through the normal local router and Python executor with cloud enabled. No phrase invoked a language model. Chrome, keyboard input and the page were simulated. Live microphone accuracy and page changes still need a Mac check.

## Start here

Open a regular Chrome window. Launch FullDive normally and activate listening. Wait for the visible result after each phrase. For a first run, try these in order.

1. Open Wikipedia and search for solar system
2. Scroll down
3. Scroll up
4. Zoom in
5. Reset zoom
6. Open a new browser tab
7. Press command L
8. Type example.com
9. Press Enter
10. Switch to the previous tab

The normal launcher is `bash launch.sh`. For speech and optional DeepSeek use `FULLDIVE_CLOUD=1 FULLDIVE_SPEAK=1 bash launch.sh`. Chrome keyboard control needs macOS Accessibility permission. Page and media controls depend on Chrome allowing JavaScript from Apple Events.

## How to use the list

Each row gives one exact spoken example. Several phrases can invoke the same action. For YouTube playback, search first, wait for results and then request a visible video.

After local rules and eligible semantic matching, a difficult eligible command can trigger a DeepSeek approval prompt. The app estimates total tokens and warns above 100. The estimate is not a spending cap. Say “Approve API request” within 20 seconds or “Cancel”. Only the fixed cloud action set is available.

## Sites and searches

Search for birds follows the current YouTube or Wikipedia tab. Name Google explicitly to override this. Websites need a connection. Gmail opens a draft only.

| Say | Expected action |
| --- | --- |
| Open Chrome | Open Chrome |
| Launch Chrome | Open Chrome |
| Start Google Chrome | Open Chrome |
| Open up YouTube | Open youtube.com |
| Open Wikipedia | Open wikipedia.org |
| Open Gmail | Open gmail.com |
| Open Google | Open google.com |
| Open GitHub | Open github.com |
| Open Reddit | Open reddit.com |
| Open ChatGPT | Open chatgpt.com |
| Open Amazon | Open amazon.com |
| Open Netflix | Open netflix.com |
| Open Yahoo | Open yahoo.com |
| Open Facebook | Open facebook.com |
| Open Instagram | Open instagram.com |
| Open Stack Overflow | Open stackoverflow.com |
| Open Twitter | Open x.com |
| Go to example dot com | Open example.com |
| Visit apple.com | Open apple.com |
| Take me to YouTube | Open youtube.com |
| Search YouTube for Cardi B | Search www.youtube.com for Cardi B |
| Search for Cardi B on YouTube | Search www.youtube.com for Cardi B |
| Find videos about jazz | Search www.youtube.com for jazz |
| Search Wikipedia for Alan Turing | Search en.wikipedia.org for Alan Turing |
| Open Wikipedia and search for Alan Turing | Search en.wikipedia.org for Alan Turing |
| Search Google for birds | Search www.google.com for birds |
| Search for birds | Search active YouTube or Wikipedia tab, otherwise Google for birds |
| Look up birds | Search active YouTube or Wikipedia tab, otherwise Google for birds |
| Search here for Cardi B | Search the current site for Cardi B |
| Search this site for Cardi B | Search the current site for Cardi B |
| Open Wikipedia and search for solar system | Search en.wikipedia.org for solar system |
| Open YouTube | Open youtube.com |
| Open Google Chrome | Open Chrome |
| Search YouTube for space station | Search www.youtube.com for space station |
| Search for solar system on Wikipedia | Search en.wikipedia.org for solar system |
| In this current tab on YouTube search for Cardi | Search www.youtube.com for Cardi |
| in this current tab on the YouTube search bar search for Cardi | Search www.youtube.com for Cardi |
| searching this current tab on YouTube search bar search for Cardi | Search www.youtube.com for Cardi |
| Open up youtube.com and search for the term Cardi B | Search www.youtube.com for Cardi B |
| Open up Wikipedia and search for Cardi B | Search en.wikipedia.org for Cardi B |
| Now search for Cardi B on YouTube on this tab | Search www.youtube.com for Cardi B |
| Go to YouTube and search Kanye West | Search www.youtube.com for Kanye West |
| Search for Alaska in the search bar on Wikipedia | Search en.wikipedia.org for Alaska |
| Start a new message on Gmail | Open a Gmail draft while signed in |
| Search on Google birds | Search www.google.com for birds |

## Tabs and windows

Use an ordinary Chrome window. Numbered tabs must exist. Restoring requires a recently closed tab.

| Say | Expected action |
| --- | --- |
| Open up a new tab | New tab |
| Close this tab | Close tab |
| Close it | Close tab |
| Reopen last closed tab | Reopen the last closed tab |
| Next tab | Next tab |
| Previous tab | Previous tab |
| Switch to tab three | Switch to tab 3 |
| Switch to the first tab | Switch to tab 1 |
| Switch to the second tab | Switch to tab 2 |
| Switch to the Gmail tab | Switch to the unique tab matching Gmail |
| List tabs | List tabs |
| Open a new window | New window |
| New window | New window |
| Open up a new window | New window |
| Open Chrome in a new window | New window |
| Create a fresh browser window | New window |
| Close window | Close window |
| Tab two | Switch to tab 2 |
| Tab 4 | Switch to tab 4 |
| close active tab | Close tab |
| close the active tab | Close tab |
| remove this tab | Close tab |
| get rid of this tab | Close tab |
| restore tab | Reopen the last closed tab |
| undo close tab | Reopen the last closed tab |
| bring back the closed tab | Reopen the last closed tab |
| reopen closed tab | Reopen the last closed tab |
| give me a new tab | New tab |
| create a tab | New tab |
| start a fresh tab | New tab |
| open blank tab | New tab |
| tab right | Next tab |
| move one tab right | Next tab |
| next browser tab | Next tab |
| switch right a tab | Next tab |
| tab left | Previous tab |
| move one tab left | Previous tab |
| previous browser tab | Previous tab |
| switch left a tab | Previous tab |
| create a window | New window |
| open another window | New window |
| new browser window | New window |
| close this window | Close window |
| close the current window | Close window |
| close the new window | Close window |
| close active window | Close window |
| list tab | List tabs |
| show open tabs | List tabs |
| tell me my tabs | List tabs |
| which tabs are open | List tabs |
| Open a new browser tab | New tab |
| Switch to the previous tab | Previous tab |
| Switch to the next tab | Next tab |
| open a new chrome tab | New tab |
| new browser tab | New tab |
| Open a new tab | New tab |
| Close the current tab | Close tab |
| Switch to the third tab | Switch to tab 3 |
| Switch to the fourth tab | Switch to tab 4 |
| Switch to the fifth tab | Switch to tab 5 |
| Switch to the sixth tab | Switch to tab 6 |
| Switch to the seventh tab | Switch to tab 7 |
| Switch to the eighth tab | Switch to tab 8 |
| Switch to the ninth tab | Switch to tab 9 |
| New tab in the browser | New tab |
| Go to the sixth tab | Switch to tab 6 |
| Switch to tab number nine | Switch to tab 9 |

## Navigation, scrolling and zoom

History must exist. Scroll on a long page. Each zoom command changes one step unless resetting.

| Say | Expected action |
| --- | --- |
| Go back | Go back in history |
| Go forward | Go forward in history |
| Refresh this page | Reload |
| Scroll down | Scroll down 600 pixels |
| Scroll up | Scroll up 600 pixels |
| Scroll down a little | Scroll down 250 pixels |
| Scroll down a lot | Scroll down 1200 pixels |
| A little further | Scroll down 600 pixels |
| A little higher | Scroll up 600 pixels |
| Scroll to the top | Go to the top |
| Scroll to the bottom | Go to the bottom |
| Zoom in | Zoom in one step |
| Zoom out | Zoom out one step |
| Reset zoom | Reset zoom |
| scroll back up | Scroll up 600 pixels |
| move up the page | Scroll up 600 pixels |
| go higher | Scroll up 600 pixels |
| scroll upwards | Scroll up 600 pixels |
| move further up | Scroll up 600 pixels |
| scroll further down | Scroll down 600 pixels |
| move down the page | Scroll down 600 pixels |
| scroll down some more | Scroll down 600 pixels |
| go lower | Scroll down 600 pixels |
| scroll downwards | Scroll down 600 pixels |
| scroll a little down | Scroll down 250 pixels |
| move down a bit | Scroll down 250 pixels |
| scroll slightly down | Scroll down 250 pixels |
| scroll a little up | Scroll up 250 pixels |
| move up a bit | Scroll up 250 pixels |
| scroll slightly up | Scroll up 250 pixels |
| jump to the top | Go to the top |
| go to the beginning | Go to the top |
| scroll all the way up | Go to the top |
| jump to the bottom | Go to the bottom |
| go to the end | Go to the bottom |
| scroll all the way down | Go to the bottom |
| previous page | Go back in history |
| return to the previous page | Go back in history |
| back a page | Go back in history |
| go to the last page | Go back in history |
| next page in history | Go forward in history |
| forward a page | Go forward in history |
| go forward in history | Go forward in history |
| refresh the website | Reload |
| reload current page | Reload |
| refresh current tab | Reload |
| reload this website | Reload |
| increase zoom | Zoom in one step |
| make the page bigger | Zoom in one step |
| enlarge the page | Zoom in one step |
| zoom in a lot | Zoom in one step |
| decrease zoom | Zoom out one step |
| make the page smaller | Zoom out one step |
| shrink the page | Zoom out one step |
| zoom out a lot | Zoom out one step |
| restore normal zoom | Reset zoom |
| reset page size | Reset zoom |
| actual size | Reset zoom |
| decrease zoom again | Zoom out one step |
| zoom in again | Zoom in one step |
| zoom out again | Zoom out one step |
| Go back a page | Go back in history |
| Reload | Reload |
| Increase zoom again | Zoom in one step |

## Video and sound

Keep a single player visible. Seeking needs recorded media. YouTube result numbers count distinct visible video links in page order. Next needs a visible Next button.

| Say | Expected action |
| --- | --- |
| Play one of the videos | Open visible YouTube video link 1 |
| Play the video | Play media |
| Pause it | Pause media |
| Pause the video | Pause media |
| Resume the video | Play media |
| Mute the video | Mute media |
| Unmute the video | Unmute media |
| resume playback | Play media |
| start playback | Play media |
| play visible media | Play media |
| continue the video | Play media |
| pause playback | Pause media |
| pause the audio | Pause media |
| stop playback | Pause media |
| pause the media | Pause media |
| mute audio | Mute media |
| mute media | Mute media |
| silence the video | Mute media |
| unmute audio | Unmute media |
| unmute media | Unmute media |
| restore video sound | Unmute media |
| play the first video | Open visible YouTube video link 1 |
| open the first video | Open visible YouTube video link 1 |
| play a visible video | Open visible YouTube video link 1 |
| pause this video | Pause media |
| resume this video | Play media |
| increase volume | Raise player volume 10 points |
| turn down the volume | Lower player volume 10 points |
| decrease volume | Lower player volume 10 points |
| fast forward the video | Skip ahead 10 seconds |
| rewind the video | Rewind 10 seconds |
| skip forward ten seconds | Skip ahead 10 seconds |
| go back ten seconds | Rewind 10 seconds |
| Skip to the next video | Use the YouTube Next button |
| Video volume up | Raise player volume 10 points |
| Volume down | Lower player volume 10 points |
| Play the second video | Open visible YouTube video link 2 |
| Open the fourth video | Open visible YouTube video link 4 |
| Play the fourth video | Open visible YouTube video link 4 |
| Play the fifth video | Open visible YouTube video link 5 |
| Play the sixth video | Open visible YouTube video link 6 |
| Play the seventh video | Open visible YouTube video link 7 |
| Play the eighth video | Open visible YouTube video link 8 |
| Play the ninth video | Open visible YouTube video link 9 |
| Yeah pause the video | Pause media |
| Turn up the volume | Raise player volume 10 points |
| Fast forward through the video | Skip ahead 10 seconds |
| Play the next video | Use the YouTube Next button |
| Play the third video | Open visible YouTube video link 3 |
| Play video number four | Open visible YouTube video link 4 |
| Play the 2nd video | Open visible YouTube video link 2 |
| Skip forward 10 seconds | Skip ahead 10 seconds |
| Rewind ten seconds | Rewind 10 seconds |
| Turn the video volume down | Lower player volume 10 points |

## Page controls and text

Check the focused field before typing, pasting or pressing Enter. Buttons need a unique exact label. Search fields must be focused or unique.

| Say | Expected action |
| --- | --- |
| Click Compose | Click the unique matching control labelled Compose |
| Click Sign in | Click the unique matching control labelled Sign in |
| Type Cardi B into the search box | Enter Cardi B in a search field |
| Enter into the search bar Cardi B | Enter Cardi B in a search field |
| Type hello | Type hello at the cursor |
| Press Enter | Enter |
| Press Escape | Escape |
| Find on page | Open Chrome Find |
| Select all | Select all |
| Copy selected text | Copy selection |
| Copy this page URL | Copy page URL |
| Paste | Paste |
| Read this page | Read up to 600 characters |
| What page am I on | Get the page title |
| what page is this | Get the page title |
| tell me the page title | Get the page title |
| which website is this | Get the page title |
| read the current page | Read up to 600 characters |
| read this website | Read up to 600 characters |
| read page text | Read up to 600 characters |
| what can i click | List up to 20 visible controls |
| list visible buttons | List up to 20 visible controls |
| show visible links | List up to 20 visible controls |
| list page controls | List up to 20 visible controls |
| copy page address | Copy page URL |
| copy current url | Copy page URL |
| copy website address | Copy page URL |
| copy selection | Copy selection |
| copy highlighted text | Copy selection |
| copy the selected text | Copy selection |
| paste text | Paste |
| paste clipboard | Paste |
| paste from clipboard | Paste |
| select everything | Select all |
| highlight all text | Select all |
| select all text | Select all |
| find text on page | Open Chrome Find |
| open page search | Open Chrome Find |
| find in page | Open Chrome Find |
| hit return | Enter |
| press return key | Enter |
| hit enter key | Enter |
| press escape key | Escape |
| hit escape | Escape |
| escape key | Escape |
| Type example.com | Type example.com at the cursor |
| Type example | Type example at the cursor |
| Type hello world | Type hello world at the cursor |
| Click the About link | Click the unique matching control labelled About |
| Click subscribe | Click the unique matching control labelled subscribe |
| Type in the search bar on this tab Kanye West | Enter Kanye West in a search field |
| Enter into the search bar birds | Enter birds in a search field |

## Keyboard shortcuts

Chrome receives physical US-layout keys. Focus determines the effect. A player shortcut like F only works when the player handles it. Single letters can be misheard.

| Say | Expected action |
| --- | --- |
| Press command L | Send Command + L |
| Press command F | Send Command + F |
| Press command shift T | Send Command + Shift + T |
| focus address bar | Send Command + L |
| select address bar | Send Command + L |
| focus the address bar | Send Command + L |
| select the address bar | Send Command + L |
| open address bar | Send Command + L |
| go to the address bar | Send Command + L |
| open browser history | Send Command + Y |
| show browser history | Send Command + Y |
| open history | Send Command + Y |
| open downloads | Send Command + Shift + J |
| show downloads | Send Command + Shift + J |
| toggle bookmarks bar | Send Command + Shift + B |
| show bookmarks bar | Send Command + Shift + B |
| open incognito window | Send Command + Shift + N |
| open an incognito window | Send Command + Shift + N |
| find on this page | Send Command + F |
| find next match | Send Command + G |
| find previous match | Send Command + Shift + G |
| hard refresh | Send Command + Shift + R |
| hard reload | Send Command + Shift + R |
| copy | Send Command + C |
| cut | Send Command + X |
| cut selection | Send Command + X |
| undo typing | Send Command + Z |
| redo typing | Send Command + Shift + Z |
| toggle browser fullscreen | Send Command + Control + F |
| toggle browser full screen | Send Command + Control + F |
| press the space bar | Send Space |
| press space bar | Send Space |
| hit the space bar | Send Space |
| Press question mark | Send Shift + Slash |
| Press command plus | Send Command + Equals |
| Press shift slash | Send Shift + Slash |
| Press F | Send F |
| Press command plus shift plus T | Send Command + Shift + T |
| Press zero key | Send 0 |
| Press one key | Send 1 |
| Press two key | Send 2 |
| Press three key | Send 3 |
| Press four key | Send 4 |
| Press five key | Send 5 |
| Press six key | Send 6 |
| Press seven key | Send 7 |
| Press eight key | Send 8 |
| Press nine key | Send 9 |
| Press A key | Send A |
| Press B key | Send B |
| Press backslash key | Send Backslash |
| Press backspace key | Send Backspace |
| Press C key | Send C |
| Press comma key | Send Comma |
| Press D key | Send D |
| Press delete key | Send Delete |
| Press down arrow key | Send Down |
| Press E key | Send E |
| Press end key | Send End |
| Press equals key | Send Equals |
| Press F key | Send F |
| Press f5 key | Send F5 |
| Press f6 key | Send F6 |
| Press G key | Send G |
| Press grave key | Send Grave |
| Press H key | Send H |
| Press home key | Send Home |
| Press I key | Send I |
| Press J key | Send J |
| Press K key | Send K |
| Press L key | Send L |
| Press left arrow key | Send Left |
| Press left bracket key | Send Leftbracket |
| Press M key | Send M |
| Press minus key | Send Minus |
| Press N key | Send N |
| Press O key | Send O |
| Press P key | Send P |
| Press page down key | Send Pagedown |
| Press page up key | Send Pageup |
| Press period key | Send Period |
| Press Q key | Send Q |
| Press quote key | Send Quote |
| Press R key | Send R |
| Press right arrow key | Send Right |
| Press right bracket key | Send Rightbracket |
| Press S key | Send S |
| Press semicolon key | Send Semicolon |
| Press slash key | Send Slash |
| Press space key | Send Space |
| Press T key | Send T |
| Press tab key | Send Tab |
| Press U key | Send U |
| Press up arrow key | Send Up |
| Press V key | Send V |
| Press W key | Send W |
| Press X key | Send X |
| Press Y key | Send Y |
| Press Z key | Send Z |
| Press command zero | Send Command + 0 |
| Press command one | Send Command + 1 |
| Press command two | Send Command + 2 |
| Press command three | Send Command + 3 |
| Press command four | Send Command + 4 |
| Press command five | Send Command + 5 |
| Press command six | Send Command + 6 |
| Press command seven | Send Command + 7 |
| Press command eight | Send Command + 8 |
| Press command nine | Send Command + 9 |
| Press command A | Send Command + A |
| Press command C | Send Command + C |
| Press command D | Send Command + D |
| Press command equals | Send Command + Equals |
| Press command G | Send Command + G |
| Press command J | Send Command + J |
| Press command left arrow | Send Command + Left |
| Press command minus | Send Command + Minus |
| Press command N | Send Command + N |
| Press command P | Send Command + P |
| Press command R | Send Command + R |
| Press command right arrow | Send Command + Right |
| Press command S | Send Command + S |
| Press command T | Send Command + T |
| Press command V | Send Command + V |
| Press command W | Send Command + W |
| Press command X | Send Command + X |
| Press command Y | Send Command + Y |
| Press command Z | Send Command + Z |
| Press command shift B | Send Command + Shift + B |
| Press command shift D | Send Command + Shift + D |
| Press command shift F | Send Command + Shift + F |
| Press command shift G | Send Command + Shift + G |
| Press command shift J | Send Command + Shift + J |
| Press command shift left arrow | Send Command + Shift + Left |
| Press command shift left bracket | Send Command + Shift + Leftbracket |
| Press command shift N | Send Command + Shift + N |
| Press command shift R | Send Command + Shift + R |
| Press command shift right arrow | Send Command + Shift + Right |
| Press command shift right bracket | Send Command + Shift + Rightbracket |
| Press command shift Z | Send Command + Shift + Z |
| Press command option left arrow | Send Command + Option + Left |
| Press command option right arrow | Send Command + Option + Right |
| Press control tab | Send Control + Tab |
| Press control shift tab | Send Control + Shift + Tab |
| Press command control F | Send Command + Control + F |
| Press option backspace | Send Option + Backspace |
| Press option left arrow | Send Option + Left |
| Press option right arrow | Send Option + Right |
| Press option shift down arrow | Send Option + Shift + Down |
| Press option shift left arrow | Send Option + Shift + Left |
| Press option shift right arrow | Send Option + Shift + Right |
| Press option shift up arrow | Send Option + Shift + Up |
| Press shift zero | Send Shift + 0 |
| Press shift one | Send Shift + 1 |
| Press shift two | Send Shift + 2 |
| Press shift three | Send Shift + 3 |
| Press shift four | Send Shift + 4 |
| Press shift five | Send Shift + 5 |
| Press shift six | Send Shift + 6 |
| Press shift seven | Send Shift + 7 |
| Press shift eight | Send Shift + 8 |
| Press shift nine | Send Shift + 9 |
| Press shift down arrow | Send Shift + Down |
| Press shift end | Send Shift + End |
| Press shift equals | Send Shift + Equals |
| Press shift home | Send Shift + Home |
| Press shift left arrow | Send Shift + Left |
| Press shift right arrow | Send Shift + Right |
| Press shift tab | Send Shift + Tab |
| Press shift up arrow | Send Shift + Up |
| Press the F key | Send F |
| Hit F key | Send F |
| Press the question | Send Shift + Slash |
| Click the question key | Send Shift + Slash |
| Press shift and slash together | Send Shift + Slash |

## Keeping the reference current

After a failure, compare `SPEECH_TRANSCRIBED`, `REGEX_MATCH` and the browser outcome in `bash monitor.sh`. A dispatch log only shows that a request was sent. Record a sanitized example and the intended action in `docs/regressions.json`. Run `.venv/bin/python tools/check_commands.py` to reproduce the mismatch, fix the rule, then use `--write` to rebuild this file after all checks pass. Use `test_local_first.py` for missing targets, blocked actions and multi-command context.
