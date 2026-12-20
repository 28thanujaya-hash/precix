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

- [ ] Add/Edit Citation
- [ ] Add Note
- [ ] Move Past Citation
- [ ] Add/Edit Bibliography
- [ ] Refresh
- [ ] Document Preferences
- [ ] Unlink Citations

### Help

- [ ] Help
- [ ] Check for Updates
- [ ] Community Discord

### Header & Footer

- [x] Quick Parts
- [x] Pictures...
- [x] Online Pictures...
- [x] Previous
- [x] Next
- [x] Different First Page

### Table Design

- [ ] Banded Columns
- [ ] Border Painter

### Table Layout

- [ ] Distribute Rows
- [ ] Distribute Columns
- [ ] Table Row Height
- [ ] Table Column Width
- [ ] Align Top Left
- [ ] Align Center Left
- [ ] Align Bottom Left
- [ ] Repeat Header Rows

### Chart Design

- [ ] Switch Row/Column
- [ ] Refresh Data
- [ ] Top left corner
- [ ] Top right corner
- [ ] Top edge

### Format (chart)

- [ ] Reset to Match Style
- [ ] Change Shape
- [ ] Shape Effects
- [ ] Format Object...
- [ ] Size and Position
- [ ] Format Text Effects...
- [ ] Text Effects

### Diagram Design

- [ ] Basic List
- [ ] SmartArtStylesGallery

### Equation

- [ ] Unicode
- [ ] Equation Options...
- [ ] Text
- [ ] Normal Text
- [ ] Equation options

## Part 2. PrezoP

Nobody has checked it. Start at the first tab. Press every button on every tab, also the grey ones. Write in results/prezop.md.

## Part 3. PreciX

Nobody has checked it. Start at the first tab. Press every button on every tab, also the grey ones. Write in results/precix.md.

## Keep your place

After each tab, write in results/PROGRESS.md under the heading "Gemini": the last tab you finished, the next tab, and the time. If you are stopped, begin there. Do not start again from the beginning. When all three parts are finished, write BUTTONS FINISHED on its own line. Do not start any coding.
