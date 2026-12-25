# START HERE: Gemini takes over from Codex (20 December 2026)

Codex checked PreseW and then reached its usage limit. You carry on from the exact place where it stopped. The rules are in PROMPT.md. This page only says where to start.

## The line between Codex and you

- **Codex finished 468 PreseW buttons. Do not press them again and do not change their rows.** They are every row in results/presew.md that is not in the list in part 1 below.
- **You do everything else:** the 83 PreseW buttons in part 1, then all of PrezoP, then all of PreciX.
- In every row that you write, put `(Gemini)` at the end of the "What happened" cell. Then everyone can see who checked what.
- Change only the row of the same tab. Some names are on more than one tab. Codex once lost rows by writing over the wrong tab.
- If a Codex row looks wrong to you, do not change it. Write one line about it in results/PROGRESS.md.

## How you press: tools/ask.ps1, not steps.ps1

Your commands run inside a safety box that cannot see windows. A helper outside the box presses for you. Use this command wherever PROMPT.md says steps.ps1. The list files and the answers are the same:

    pwsh -NoProfile -File tools/ask.ps1 presew roots/lists/my-list.ps1 my-run

- Put only `Case` lines in the list, with the steps Click, PickNew, Names, Look, Mark, SetBox, Key, TypeText, Drag, Run and Start-Sleep. Use fixed values only: no variables, loops, pipes or other commands. The helper refuses anything else and tells you the line.
- Put 3 to 8 buttons in one list. One list may take up to 9 minutes. Send one list at a time.
- The tools and the setups cannot be changed. If you need other content, use `Run 'command' @{...}; Mark` at the start of the steps.
- Pictures go to roots/<run name>/shots, the same as before.
- If the helper does not answer, write it in results/PROGRESS.md and stop. Do not look for another way to press, and do not ask to leave the safety box.

## Changes in the press tool (20 December, 2:50 PM)

- **Pictures:** older -a.png and -b.png pictures sometimes showed another window. They were taken away. New ones come from the program itself. If a row rests on an older picture alone, press that button again.
- PreseW window pictures can be black when its window is covered. Use the -page pictures there.
- **Drag works now:** before this time `Drag x1 y1 x2 y2` always failed. Buttons that wait for a drag (painters, erasers, lasso, draw a box) need a real Drag over the right place before you judge them.
- **Some settings are not in FILE CHANGED:** for switches such as hyphenation, banded columns and header rows, also open the box or menu again and see if it kept the setting, and look at a page where the effect must show.

## Save your usage

Your weekly usage is limited, and there are hundreds of buttons.

- Read PROMPT.md sections 1, 3, 4, 5, 10 and 11 once. Do not read old logs, old lists or rows of other tabs.
- Send 5 to 8 buttons in one list. Open a picture only when FILE CHANGED, SCREEN STATE and NOW ON SCREEN do not answer the question.
- Keep each row short: one or two sentences.
- Two tries for one button are enough. Then write NOT SURE and the reason.
- If a Windows file window opens, that is enough: write what opened. SetBox cannot type in that window.

## Part 1. PreseW: press these 83 buttons

Codex could not settle these, or its note was lost, or they need a second look. Press each one again and reach your own answer. Nobody says what the answer should be. results/PRESS-AGAIN.md has setup help for some of them, and PROMPT.md section 10 has general help. Put an x in the box when the new row is saved.

### Picture Format

- [x] Artistic Effects
- [x] Compress Pictures...
- [x] Reset Picture
- [x] Icon Color
- [x] Change
- [x] Reset
- [x] Styles
- [x] Border
- [x] PictureStylesGallery
- [x] Picture Border
- [x] Picture...
- [x] Send Backward
- [x] Crop
- [x] Remove Background

### Shape Format

- [x] Shape Effects
- [x] Quick Styles
- [x] Text Outline
- [x] Align Text
- [x] Create Link
- [x] Position
- [x] Rotate
- [x] Bring Forward
- [x] Rotation
- [x] Top left corner
- [x] Top right corner
- [x] Top edge

### Home

- [x] Format

### Insert

- [x] Icons
- [x] Object

### Design

- [x] Colors

### Layout

- [x] Hyphenation
- [x] Bring Forward
- [x] Group
- [x] Rotate

### Mailings

- [x] Rules
- [x] Previous
- [x] Next

### Review

- [x] Thesaurus

### Developer

- [x] Add/Edit Citation
- [x] Add Note
- [x] Move Past Citation
- [x] Add/Edit Bibliography
- [x] Refresh
- [x] Document Preferences
- [x] Unlink Citations

### Help

- [x] Help
- [x] Check for Updates
- [x] Community Discord

### Header & Footer

- [x] Quick Parts
- [x] Pictures...
- [x] Online Pictures...
- [x] Previous
- [x] Next
- [x] Different First Page

### Table Design

- [x] Banded Columns
- [x] Border Painter

### Table Layout

- [x] Distribute Rows
- [x] Distribute Columns
- [x] Table Row Height
- [x] Table Column Width
- [x] Align Top Left
- [x] Align Center Left
- [x] Align Bottom Left
- [x] Repeat Header Rows

### Chart Design

- [x] Switch Row/Column
- [x] Refresh Data
- [x] Top left corner
- [x] Top right corner
- [x] Top edge

### Format (chart)

- [x] Reset to Match Style
- [x] Change Shape
- [x] Shape Effects
- [x] Format Object...
- [x] Size and Position
- [x] Format Text Effects...
- [x] Text Effects

### Diagram Design

- [x] Basic List
- [x] SmartArtStylesGallery

### Equation

- [x] Unicode
- [x] Equation Options...
- [x] Text
- [x] Normal Text
- [x] Equation options

## Where to start again (25 December 2026)

- Part 1 (PreseW) is finished. Do not press PreseW again.
- PrezoP: Home is finished (69 rows). On Insert, 9 buttons are finished: Table, Icons, Diagram, Chart, Shapes, Photo Album, Photo Album options, Link and Text Box. **Start at the 10th Insert button, the one after Text Box**, then the other Insert buttons and all later tabs. Do not press the 78 finished rows again, nor the buttons in "PrezoP buttons to skip" below.
- PreciX: wait. PreciX is getting new buttons now. Start PreciX only when a new line here says that apps/precix holds the new build.

## PrezoP buttons to skip (added 25 December 2026)

The owner decided that these PrezoP buttons are already settled and must not be pressed again. Do not write rows for them. Every other PrezoP button that has no row yet is yours, on every tab.

- Home: Paste, Cut, New Slide, Section, Increase Font Size, Decrease Font Size, Bold, Italic, Underline, Shadow, Strikethrough, Superscript, Subscript, Text Highlight Color, Font Color, Font Color options, Bullets, Numbering, Increase Indent, Center, Align Right, Text Box, Selection Pane
- Insert: New Slide, Text Box, Slide Number
- Draw: Ruler
- Design: Harbor, Ember, Meadow, Nocturne, DeckCraft 2, DeckCraft 3, DeckCraft 4, Next row
- Transitions: Morph, Fade, Push, Wipe, Split, Reveal, Cut, Next row, On Mouse Click, After:
- Animations: Appear, Fly In, Float In, Split, Wipe, Zoom, Pulse, Spin, Grow/Shrink, Fly Out, Lines, Move Earlier, Animation Pane
- Slide Show and Record: From Beginning (Slide Show), From Current Slide (Slide Show), Use Presenter View (Slide Show), Hide Slide (Slide Show), Rehearse Timings (Slide Show), From Beginning (Record), From Current Slide (Record)
- Review: Hide Ink
- View: Outline View, Slide Sorter, Notes Page, Reading View, Ruler, Gridlines, Guides, Notes, Dark Mode, New Window
- Picture Format: Simple Frame, White, Beveled Matte, White, Metal Frame, Drop Shadow Rectangle, Rounded Diagonal Corner, White, Snip Diagonal Corner, White

## Part 2. PrezoP

Home and 9 Insert buttons are done (see above). Carry on from there. Press every button on every tab, also the grey ones. Write in results/prezop.md.

## Part 3. PreciX

Nobody has checked it. Start at the first tab. Press every button on every tab, also the grey ones. Write in results/precix.md.

## Keep your place

After each tab, write in results/PROGRESS.md under the heading "Gemini": the last tab you finished, the next tab, and the time. If you are stopped, begin there. Do not start again from the beginning. When all three parts are finished, write BUTTONS FINISHED on its own line. Do not start any coding.

## Look check (standing rule, 25 December 2026)

Judge how every tab and everything a press opens **looks**, as well as what it does. Follow **LOOK-RULES.md** in the codex-check folder (one level up from results). It is the one set of look rules for every checker. Tabs already pressed still get the look check, but their buttons are not pressed again.

For PrezoP, do the look check for the tabs you have already pressed too (Home to Help, Shape Format, Picture Format, Table Design), before you go on with new buttons. It is one picture and a few lines per tab.
