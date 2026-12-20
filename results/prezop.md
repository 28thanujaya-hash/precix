# PrezoP button check

## Home

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Paste options | Open paste options menu and paste in chosen format | Text box with long paragraph, copy, caret at offset 20 | Menu opened (Paste, Paste and Match Formatting, Paste Special., Paste Formatting); picking Paste inserted clipboard text at caret 20. (Gemini) | WORKS | roots/prezop-home-b1/shots/02-Pasteoptions-b.png | |
| Cut | Cut selected text to clipboard | Text box with "The studio" selected | Removed "The studio" from text (caret 10 to 0, box height 288 to 266.4). (Gemini) | WORKS | roots/prezop-home-b1/shots/03-Cut-b.png | |
| Copy | Copy selected text to clipboard | Text box with "The studio" selected | Copied "The studio"; pasting at offset 20 inserted "The studio". (Gemini) | WORKS | roots/prezop-home-b1/shots/04-Copy-b.png | |
| New Slide options | Open layout gallery and add a new slide | Text box on slide 1 | Menu opened with slide layouts; picking Title Slide added Slide 2 of 2 (layout Title Slide). (Gemini) | WORKS | roots/prezop-home-b1/shots/08-NewSlideoptions-b.png | |
| Paste | Open paste menu and paste copied content | Text box with "The studio" copied, caret at offset 20 | Opened menu; picking Paste inserted "The studio" at offset 20. (Gemini) | WORKS | roots/prezop-home-b2/shots/01-Paste-b.png | |
| New Slide | Open layout menu and add a new slide | Text box on slide 1 | Opened menu; picking Title and Content added Slide 2 of 2 (layout Title and Content). (Gemini) | WORKS | roots/prezop-home-b2/shots/04-NewSlide-b.png | |
| Layout | Change layout of current slide | Blank slide with text box | Opened layout gallery; picking Title Slide changed layout Blank to Title Slide with placeholders. (Gemini) | WORKS | roots/prezop-home-b2/shots/05-Layout-b.png | |
| Section | Add or remove slide sections | Slide 1 with text box | Opened menu (Add Section, Remove All Sections); picking Add Section added Untitled Section (1). (Gemini) | WORKS | roots/prezop-home-b2/shots/07-Section-b.png | |
| Font | Change font family of selected text | Text box with "The studio" selected | Opened font list; picking Inter (Headings) set runs[0].props.font = Inter. (Gemini) | WORKS | roots/prezop-home-b2/shots/08-Font-b.png | |
| Fonts | Open font picker and change font | Text box with "The studio" selected | Opened font list; picking Agency FB set props.font = Agency FB (box height 288 to 288.45). (Gemini) | WORKS | roots/prezop-home-b3/shots/02-Fonts-b.png | |
| Font size | Set font size by typing a number | Text box with "The studio" selected | Typed 24 in Font size spinner; updated run properties (30 places changed). (Gemini) | WORKS | roots/prezop-home-b3/shots/03-Fontsize-b.png | |
| Presets | Choose a preset font size | Text box with "The studio" selected | Opened size presets list; picking 10 updated run properties and shrunk box height 288 to 266.4. (Gemini) | WORKS | roots/prezop-home-b3/shots/04-Presets-b.png | |
| Increase Font Size | Step font size up | Text box with "The studio" selected | Updated run properties and grew box height 288 to 290.4. (Gemini) | WORKS | roots/prezop-home-b3/shots/05-IncreaseFontSize-b.png | |
| Decrease Font Size | Step font size down | Text box with "The studio" selected | Updated run properties on selected text. (Gemini) | WORKS | roots/prezop-home-b3/shots/06-DecreaseFontSize-b.png | |
| Clear All Formatting | Remove formatting from selected text | Text box with "The studio" set Bold and Italic | Removed bold and other run properties, merging back into plain run. (Gemini) | WORKS | roots/prezop-home-b3/shots/07-ClearAllFormatting-b.png | |
| Bold | Toggle bold on selected text | Text box with "The studio" selected | Set runs[0].props.bold = True. (Gemini) | WORKS | roots/prezop-home-b3/shots/08-Bold-b.png | |
| Italic | Toggle italic on selected text | Text box with "The studio" selected | Set runs[0].props.italic = True. (Gemini) | WORKS | roots/prezop-home-b4/shots/01-Italic-b.png | |
| Underline | Toggle underline on selected text | Text box with "The studio" selected | Created run formatting properties (30 places changed). (Gemini) | WORKS | roots/prezop-home-b4/shots/02-Underline-b.png | |
| Shadow | Toggle text shadow on selected text | Text box with "The studio" selected | Created run shadow formatting properties (46 places changed). (Gemini) | WORKS | roots/prezop-home-b4/shots/03-Shadow-b.png | |
| Strikethrough | Toggle strikethrough on selected text | Text box with "The studio" selected | Created run formatting properties (30 places changed). (Gemini) | WORKS | roots/prezop-home-b4/shots/04-Strikethrough-b.png | |
| Superscript | Raise selected text as superscript | Text box with "The studio" selected | Set runs[0].props.baseline = 0.3. (Gemini) | WORKS | roots/prezop-home-b4/shots/05-Superscript-b.png | |
| Subscript | Lower selected text as subscript | Text box with "The studio" selected | Set runs[0].props.baseline = -0.25. (Gemini) | WORKS | roots/prezop-home-b4/shots/06-Subscript-b.png | |
| Character Spacing | Adjust spacing between characters | Text box with "The studio" selected | Opened menu (Very Tight to Very Loose); picking Very Tight updated run properties (30 places changed). (Gemini) | WORKS | roots/prezop-home-b4/shots/07-CharacterSpacing-b.png | |
