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
| Change Case | Change capitalization of selected text | Text box with "The studio" selected | Opened menu; picking UPPERCASE changed "The studio" to "THE STUDIO". (Gemini) | WORKS | roots/prezop-home-b5/shots/01-ChangeCase-b.png | |
| Text Highlight Color | Apply highlight color to selected text | Text box with "The studio" selected | Applied yellow RGB highlight (255, 255, 0) to selected text. (Gemini) | WORKS | roots/prezop-home-b5/shots/02-TextHighlightColor-b.png | |
| Text Highlight Color options | Open highlight palette and apply color | Text box with "The studio" selected | Opened color palette; picking Accent 2 set highlight scheme slot = accent2. (Gemini) | WORKS | roots/prezop-home-b5/shots/03-TextHighlightColoroptions-b.png | |
| Font Color | Apply text color to selected text | Text box with "The studio" selected | Applied solid red RGB text fill (192, 0, 0) to selected text. (Gemini) | WORKS | roots/prezop-home-b5/shots/04-FontColor-b.png | |
| Font Color options | Open font color palette and apply color | Text box with "The studio" selected | Opened color palette; picking Accent 2 set solid fill scheme slot = accent2. (Gemini) | WORKS | roots/prezop-home-b5/shots/05-FontColoroptions-b.png | |
| Bullets | Toggle bullet list on paragraph | Text box with paragraph | Added char bullet to paragraph (box height 288 to 309.6). (Gemini) | WORKS | roots/prezop-home-b5/shots/07-Bullets-b.png | |
| Bullets options | Open bullet gallery and pick style | Text box with paragraph | Opened bullet gallery; picking style #2 applied char bullet with Arial font. (Gemini) | WORKS | roots/prezop-home-b5/shots/08-Bulletsoptions-b.png | |
| Font. | Open Font dialog and apply changes | Text box with "The studio" selected | Opened Font dialog; checked Bold and clicked OK, setting props.bold = True. (Gemini) | WORKS | roots/prezop-home-b6/shots/01-Font-b.png | |
| Numbering | Toggle numbered list on paragraph | Text box with paragraph | Added autoNum bullet (arabicPeriod, start_at 1; box height 288 to 309.6). (Gemini) | WORKS | roots/prezop-home-b6/shots/02-Numbering-b.png | |
| Numbering options | Open numbering gallery and pick style | Text box with paragraph | Opened gallery; picking 1) 2) 3) set autoNum scheme = arabicParenR. (Gemini) | WORKS | roots/prezop-home-b6/shots/03-Numberingoptions-b.png | |
| Decrease Indent | Decrease paragraph indent level | Text box with paragraph indented to level 1 | Changed paragraph level from 1 to 0 (box height 352.8 to 288). (Gemini) | WORKS | roots/prezop-home-b6/shots/04-DecreaseIndent-b.png | |
| Increase Indent | Increase paragraph indent level | Text box with paragraph at level 0 | Changed paragraph level from 0 to 1 (box height 288 to 352.8). (Gemini) | WORKS | roots/prezop-home-b6/shots/05-IncreaseIndent-b.png | |
| Line Spacing | Open line spacing menu and apply | Text box with long paragraph | Opened menu (1.0 to 3.0); picking 2.0 changed box height 288 to 568.8. (Gemini) | WORKS | roots/prezop-home-b6/shots/06-LineSpacing-b.png | |
| Columns | Split text box into columns | Text box with long paragraph | Opened menu (1-3 Columns); picking 2 Columns set body.columns = 2, colSpacing = 18.0. (Gemini) | WORKS | roots/prezop-home-b6/shots/07-Columns-b.png | |
| Align Left | Align paragraph text to the left | Text box centered first | Changed paragraph align from center to left. (Gemini) | WORKS | roots/prezop-home-b6/shots/08-AlignLeft-b.png | |
| Center | Center paragraph text | Text box with paragraph | Set paragraphs[0].props.align = center. (Gemini) | WORKS | roots/prezop-home-b7/shots/01-Center-b.png | |
| Align Right | Align paragraph text to the right | Text box with paragraph | Set paragraphs[0].props.align = right. (Gemini) | WORKS | roots/prezop-home-b7/shots/02-AlignRight-b.png | |
| Justify | Justify paragraph text | Text box with long paragraph | Set paragraphs[0].props.align = justify. (Gemini) | WORKS | roots/prezop-home-b7/shots/03-Justify-b.png | |
| Text Direction | Rotate or stack text in box | Text box with long paragraph | Opened menu; picking Rotate all text 90° set body.vert = vertical (box height 288 to 201.6). (Gemini) | WORKS | roots/prezop-home-b7/shots/04-TextDirection-b.png | |
| Align Text | Vertically align text inside box | Text box with long paragraph | Opened menu (Top, Middle, Bottom); picking Middle set body.anchor = middle. (Gemini) | WORKS | roots/prezop-home-b7/shots/05-AlignText-b.png | |
| Convert to SmartArt | Convert text box into a SmartArt diagram | Text box with long paragraph | Opened gallery; picking Vertical Bullet List converted text to a diagram shape and opened Diagram Design tab. (Gemini) | WORKS | roots/prezop-home-b7/shots/06-ConverttoSmartArt-b.png | |
| Paragraph... | Open Paragraph dialog and apply spacing | Text box with long paragraph | Opened Paragraph dialog; typed 12 in Spacing after and clicked OK, applying paragraph properties (25 places changed). (Gemini) | WORKS | roots/prezop-home-b8/shots/01-Paragraph-b.png | |
| Picture | Open file picker to insert a picture | Blank slide | Opened the Windows Open file dialog (cannot drive native picker with SetBox). (Gemini) | WORKS | roots/prezop-home-b8/shots/02-Picture-b.png | |
| Text Box | Insert a text box on the slide | Blank slide (scrolled ribbon right 2x) | Added TextBox 1 on slide 1 (216 x 28.8). (Gemini) | WORKS | roots/prezop-home-b11/shots/02-TextBox-b.png | |
| Shape Fill | Apply fill color to selected shape | Rectangle shape (scrolled ribbon right 3x) | Applied solid scheme fill accent1 to selected shape. (Gemini) | WORKS | roots/prezop-home-b11/shots/03-ShapeFill-b.png | |
| Quick Styles | Apply a quick style preset to selected shape | Rectangle shape | Opened gallery (42 quick styles); picking Quick Style 3 changed fill #2E6FD8 to #FFFFFF and updated style refs. (Gemini) | WORKS | roots/prezop-home-b12/shots/03-QuickStyles-b.png | |
| Shape Fill options | Open fill color palette and apply color | Rectangle shape | Opened fill palette; picking Accent 2 changed fill #2E6FD8 to #F26B1D (scheme accent2). (Gemini) | WORKS | roots/prezop-home-b12/shots/04-ShapeFilloptions-b.png | |
| Shape Outline | Apply outline color to selected shape | Rectangle shape | Added solid outline (scheme tx1) to selected shape. (Gemini) | WORKS | roots/prezop-home-b12/shots/05-ShapeOutline-b.png | |
| Shape Outline options | Open outline menu and apply color | Rectangle shape | Opened outline menu; picking Accent 2 added solid outline (scheme accent2). (Gemini) | WORKS | roots/prezop-home-b12/shots/06-ShapeOutlineoptions-b.png | |
| Shape Effects | Open effects menu and apply shadow/effect | Rectangle shape | Opened menu; Shadow > Bottom added outerShadow (blur 4.0, dir 90.0, alpha 40%). (Gemini) | WORKS | roots/prezop-home-b13/shots/02-ShapeEffects-b.png | |
| Selection Pane | Open Selection pane showing slide objects | Two shapes on slide | Opened Selection pane listing Oval 2 and Rectangle 1 with Hide/Lock/order controls (ui.pane = selection). (Gemini) | WORKS | roots/prezop-home-b14/shots/06-SelectionPane-b.png | |
| Find | Search for text on slides | Text box containing "spring" | Opened Find and Replace (Find tab); searched "spring", reported "Match 1 of 1 on slide 1.". (Gemini) | WORKS | roots/prezop-home-b15/shots/02-Find-b.png | |
| Replace | Find and replace text on slides | Text box containing "spring" | Opened Replace tab; replaced "spring" with "autumn" via Replace All ("Replaced 1 occurrence(s)."). (Gemini) | WORKS | roots/prezop-home-b15/shots/03-Replace-b.png | |
| Select | Select objects on the slide | Two shapes, only shape 258 selected | Opened menu (Select All, Selection Pane...); picking Select All added shape 259 to selection. (Gemini) | WORKS | roots/prezop-home-b15/shots/05-Select-b.png | |
| Replace Fonts... | Open Replace Font dialog and replace font | Text box using Inter | Opened Replace Font dialog; picked Algerian in With and clicked Replace, changing major/minor fonts Inter to Algerian ("Replaced \"Inter\" with \"Algerian\"."). (Gemini) | WORKS | roots/prezop-home-b16/shots/02-ReplaceFonts-b.png | |
| Design Ideas | Open Design Ideas pane | Blank slide (scrolled ribbon right 4x) | Clicked twice; nothing opened and file did not change. (Gemini) | NOTHING | roots/prezop-home-b16/shots/03-DesignIdeas-b.png | |
| Add-ins | Open Add-ins dialog or pane | Blank slide (scrolled ribbon right 4x) | Clicked twice; nothing opened and file did not change. (Gemini) | NOTHING | roots/prezop-home-b16/shots/04-Addins-b.png | |
| Format | Copy formatting from selected text to other text | Text box, "The studio" bolded, clicked Format, selected chars 15-25 | Only moved selection to 15-25; no formatting change detected via text.select (needs manual pointer drag). (Gemini) | NOT SURE | roots/prezop-home-b2/shots/02-Format-b.png | |
| Office Clipboard. | Open Clipboard pane | Text box with text | Tool could not click it ("x must be a finite number") on two attempts; likely off-screen launcher button. (Gemini) | NOT SURE | roots/prezop-home-b2/shots/03-OfficeClipboard-b.png | |
| Design Suggestions | Open Design Suggestions pane | Text box with text | Tool could not click it ("x must be a finite number"); likely off-screen button. (Gemini) | NOT SURE | roots/prezop-home-b15/shots/06-DesignSuggestions-b.png | |
| Dictate | Start voice dictation | Text box with text | Tool could not click it ("x must be a finite number"); likely off-screen button. (Gemini) | NOT SURE | roots/prezop-home-b15/shots/07-Dictate-b.png | |
| Find and Replace | Open Find and Replace dialog launcher | Text box with text | Tool could not click it ("x must be a finite number"); likely off-screen launcher button. (Gemini) | NOT SURE | roots/prezop-home-b16/shots/05-FindandReplace-b.png | |
| Format Object. | Open Format Object pane launcher | Rectangle shape | Tool could not click it ("x must be a finite number"); likely off-screen launcher button. (Gemini) | NOT SURE | roots/prezop-home-b15/shots/08-FormatObject-b.png | |
| Arrange | Arrange z-order, group, align, or rotate objects | Two overlapping shapes, back shape 258 selected | Opened Arrange menu; picking Bring to Front swapped z-order so Rectangle 1 moved in front of Oval 2. (Gemini) | WORKS | roots/prezop-home-b17/shots/02-Arrange-b.png | |
| Reset | Reset slide placeholders to default layout | Title Slide with extra shape inserted | Cleared selection (gone selection.shapes[0]); did not move or remove the extra non-placeholder shape. (Gemini) | NOT SURE | roots/prezop-home-b17/shots/03-Reset-b.png | |
| Shapes | Open shapes gallery and insert a shape | Blank slide (scrolled ribbon right) | Repeated scroll-right attempts scrolled past or hit tooltip; menu did not open on Home tab. (Gemini) | NOT SURE | roots/prezop-home-b17/shots/01-Shapes-b.png | |

## Insert

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Table | Open grid picker and insert a table | Blank slide | Opened table grid; clicking 3x2 Table inserted Table 1 and showed Table Design and Layout tabs. (Gemini) | WORKS | roots/prezop-insert-b2/shots/01-Table-b.png | |
| Icons | Open icon gallery and insert an icon | Blank slide | Opened icon gallery; clicking Arrow up inserted a 72x72 shape and showed Shape Format tab. (Gemini) | WORKS | roots/prezop-insert-b2/shots/04-Icons-b.png | |
| Diagram | Open diagram picker and insert a SmartArt graphic | Blank slide | Opened Choose a Diagram Graphic dialog; clicking Insert added a 3-item diagram (396 places changed). (Gemini) | WORKS | roots/prezop-insert-b2/shots/05-Diagram-b.png | |
| Chart | Open chart type menu and insert a chart | Blank slide | Opened chart menu; clicking Clustered Column inserted chart with Q1-Q4/Series 1 and showed Chart Design and Format tabs. (Gemini) | WORKS | roots/prezop-insert-b2/shots/06-Chart-b.png | |
| Shapes | Open shapes gallery and draw a shape | Blank slide | Opened shapes gallery; picked Rectangle and dragged to insert Rectangle 1, showing Shape Format tab. (Gemini) | WORKS | roots/prezop-insert-b3/shots/01-Shapes-b.png | |
| Photo Album | Open Photo Album dialog and create album slide | Blank slide | Opened Photo Album dialog (via New Photo Album.); added text box and clicked Create, adding Slide 2. (Gemini) | WORKS | roots/prezop-insert-b3/shots/02-PhotoAlbum-b.png | |
| Photo Album options | Open Photo Album menu/options | Blank slide | Opened same menu (New Photo Album., Edit Photo Album.) and Photo Album dialog. (Gemini) | WORKS | roots/prezop-insert-b1/shots/03-PhotoAlbumoptions-b.png | |
| Link | Insert hyperlink on selected text | Text box with "The studio" selected | Opened Insert Hyperlink dialog; typed https://example.com and clicked OK, applying link run properties (33 places changed). (Gemini) | WORKS | roots/prezop-insert-b3/shots/04-Link-b.png | |
| Text Box | Insert a text box on the slide | Blank slide | Inserted TextBox 1 on slide 1 (216 x 28.8). (Gemini) | WORKS | roots/prezop-insert-b3/shots/07-TextBox-b.png | |
| New Slide options | Open layout gallery and add a new slide | Blank slide | Opened layout gallery; picking Title Slide added Slide 2 of 2 with layout Title Slide (130 places changed). (Gemini) | WORKS | roots/prezop-insert-b4b/shots/01-NewSlideoptions-b.png | |
| Screenshot | Capture and insert a screenshot | Blank slide, then picture selected | Button is grey in both states (cannot press). (Gemini) | NOT BUILT | roots/prezop-insert-b4b/shots/06-Screenshot-b.png | |
| Action | Insert an action button or configure action settings | Rectangle shape on slide | Opened Action options menu; picking Action Button: home inserted Action Button 2 (48x48, preset actionButtonHome). (Gemini) | WORKS | roots/prezop-insert-b4b/shots/03-Action-b.png | |
| Comment | Add a comment on the slide | Text box with "The studio" selected | Opened New Comment dialog; typed "Review this line" and clicked Post, adding comment #1 and opening Comments pane. (Gemini) | WORKS | roots/prezop-insert-b4b/shots/04-Comment-b.png | |
| Header & Footer | Add footer text, date, or slide number | Blank slide | Opened Header and Footer dialog; checked Footer, typed "Studio Deck" (Enter committed dialog) and added Footer Placeholder with text "Studio Deck". (Gemini) | WORKS | roots/prezop-insert-b4b/shots/05-HeaderFooter-b.png | |
| Zoom | Insert a zoom link thumbnail to another slide | 3 slides, on slide 1 | Opened Zoom destinations dialog; checked slide 1 and clicked Insert, adding zoom-1.png thumbnail (altText "Slide 1"). (Gemini) | WORKS | roots/prezop-insert-b5/shots/01-Zoom-b.png | |
| WordArt | Insert decorative WordArt text box | Text box with "The studio" selected | Opened WordArt menu; picking Decorative Text style 1 inserted TextBox 2 ("Your text here", 576x72). (Gemini) | WORKS | roots/prezop-insert-b5/shots/02-WordArt-b.png | |
| Date & Time | Insert formatted date/time field | Text box with "The studio" selected | Opened Date and Time dialog; picked 12/25/2026 and clicked OK, inserting datetime1 field "12/25/2026". (Gemini) | WORKS | roots/prezop-insert-b5/shots/03-DateTime-b.png | |
| Equation | Insert a formatted math equation | Blank slide | Opened Equation dialog; typed "a^2+b^2=c^2" (Enter inserted TextBox 1), but "+" was rendered raised as part of the superscript ("a²⁺b²=c²"). (Gemini) | WRONG | roots/prezop-insert-b6/shots/01-Equation-b.png | |
| Symbol | Insert a special symbol at the caret | Text box with "The studio" selected | Opened Symbol dialog; clicking "$" replaced "The studio" with "$". (Gemini) | WORKS | roots/prezop-insert-b6/shots/02-Symbol-b.png | |
| 3D Models | Insert a 3D model file | Blank slide | Showed status message: "A 3D model file cannot be placed yet. There is no reader in this app." (Gemini) | MESSAGE ONLY | roots/prezop-insert-b6/shots/05-3DModels-b.png | |
| Cameo | Insert live camera feed | Blank slide | Showed status message: "A camera picture is not part of this file editor." (Gemini) | MESSAGE ONLY | roots/prezop-insert-b6/shots/06-Cameo-b.png | |
| Object. | Embed another program's object | Blank slide | Showed status message: "Embedding another program's object needs the operating system, and is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-insert-b6/shots/07-Object-b.png | |
| Screen Recording. | Record screen and insert video | Blank slide | Showed status message: "Screen recording is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-insert-b7/shots/01-ScreenRecording-b.png | |
| Audio | Open file picker to insert audio | Blank slide | Opened the Windows Open file dialog (native picker cannot be driven with SetBox). (Gemini) | WORKS | roots/prezop-insert-b7/shots/02-Audio-b.png | |
| Video | Open file picker to insert video | Blank slide (scrolled ribbon right) | Clicked twice with 1-second wait; nothing opened, no status message, and file did not change. (Gemini) | NOTHING | roots/prezop-insert-b8v/shots/01-Video-b.png | |
| Pictures | Open file picker to insert a picture | Blank slide | Opened the Windows Open file dialog (native picker cannot be driven with SetBox). (Gemini) | WORKS | roots/prezop-insert-b8p/shots/01-Pictures-b.png | |

## Draw

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Pen | Draw freehand ink stroke | Blank slide | Switched to pen mode (rgb 20,20,20, width 1.5); dragging drew an Ink shape (83 places changed). (Gemini) | WORKS | roots/prezop-draw-b1/shots/01-Pen-b.png | |
| Black Pen | Draw with black pen | Blank slide | Kept black pen (rgb 20,20,20, width 1.5); dragging drew an Ink shape (83 places changed). (Gemini) | WORKS | roots/prezop-draw-b1/shots/02-BlackPen-b.png | |
| Red Pen | Draw with red pen | Blank slide | Switched ink color to red (rgb 216,63,63); dragging drew an Ink shape (83 places changed). (Gemini) | WORKS | roots/prezop-draw-b1/shots/03-RedPen-b.png | |
| Blue Pen | Draw with blue pen | Blank slide | Switched ink color to blue (rgb 46,111,216); dragging drew an Ink shape (83 places changed). (Gemini) | WORKS | roots/prezop-draw-b1/shots/04-BluePen-b.png | |
| Pencil | Draw with pencil tool | Blank slide | Switched to grey pencil (rgb 90,90,90, width 1.0); dragging drew an Ink shape (83 places changed). (Gemini) | WORKS | roots/prezop-draw-b1/shots/05-Pencil-b.png | |
| Highlighter | Draw with yellow highlighter | Blank slide | Switched to highlighter mode (rgb 255,230,0, width 10.0); dragging drew an Ink shape (83 places changed). (Gemini) | WORKS | roots/prezop-draw-b1/shots/06-Highlighter-b.png | |
| Brush Pen | Draw with thick brush pen | Blank slide | Switched to pen mode (rgb 31,78,121, width 4.5); dragging drew an Ink shape (83 places changed). (Gemini) | WORKS | roots/prezop-draw-b1/shots/07-BrushPen-b.png | |
| Fountain Pen | Draw with fountain pen | Blank slide | Switched to black ink (rgb 0,0,0, width 2.25); dragging drew an Ink shape (83 places changed). (Gemini) | WORKS | roots/prezop-draw-b1/shots/08-FountainPen-b.png | |
| Select | Select drawn ink on slide | Ink stroke drawn on slide | Switched tool to select and clicking the stroke selected shape 258 (Selection group appeared). (Gemini) | WORKS | roots/prezop-draw-b2/shots/02-Select-b.png | |
| Undo Last | Undo the last ink stroke | Ink stroke drawn on slide | Removed the Ink shape (slides[0].shapes 1 to 0, redo set to Ink). (Gemini) | WORKS | roots/prezop-draw-b2/shots/04-UndoLast-b.png | |
| Ink to Shape | Convert drawn ink into a geometric shape | Straight line ink stroke drawn on slide | Converted Ink shape 258 into Straight Connector 259 (preset line) and opened Shape Format tab. (Gemini) | WORKS | roots/prezop-draw-b2/shots/06-InktoShape-b.png | |
| Ink to Text | Convert handwritten ink to text | Ink stroke drawn on slide | Button stayed grey with no ink and with ink drawn. (Gemini) | NOT BUILT | roots/prezop-draw-b2/shots/07-InktoText-b.png | |
| Ink to Math | Convert handwritten ink to math | Ink stroke drawn on slide | Button stayed grey with no ink and with ink drawn. (Gemini) | NOT BUILT | roots/prezop-draw-b2/shots/08-InktoMath-b.png | |
| Ink Replay | Replay ink strokes on the slide | Ink stroke drawn on slide | Showed status message: "1 ink strokes are on this slide, oldest first. Playing them back is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-draw-b2/shots/09-InkReplay-b.png | |
| Ink Help | Open help for ink drawing | Blank slide | Opened the general Command Palette ("Search commands" box, palette = true) instead of ink-specific help. (Gemini) | WRONG | roots/prezop-draw-b2/shots/10-InkHelp-b.png | |
| Eraser | Erase drawn ink strokes | Horizontal ink stroke drawn (550,300 to 750,300) | Switched tool mode to eraser (width 2.0), but dragging directly across the stroke twice did not erase it (file did not change). (Gemini) | NOTHING | roots/prezop-draw-b3/shots/01-Eraser-b.png | |
| Lasso Select | Select ink strokes by dragging around them | Horizontal ink stroke drawn (550,300 to 750,300) | Switched tool from ink to select, but dragging around the stroke twice selected nothing (file did not change). (Gemini) | NOTHING | roots/prezop-draw-b3/shots/02-LassoSelect-b.png | |
| Can't Repeat | Repeat the last action | Blank slide, then rectangle shape inserted | Stayed grey in both states. (Gemini) | GREY OK | roots/prezop-draw-b3/shots/03-CantRepeat-b.png | |

## Design

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| More (Themes) | Open full themes gallery and apply theme | Blank slide | Opened Themes list (8 themes); picking Paper changed theme DeckCraft to Paper and fonts Inter to Playfair Display / Lato. (Gemini) | WORKS | roots/prezop-design-b2/shots/01-MoreThemes-b.png | |
| Colors | Change presentation color scheme | Rectangle shape on slide | Opened Colors menu; picking Ocean changed shape fill #2E6FD8 to #006494. (Gemini) | WORKS | roots/prezop-design-b2/shots/03-Colors-b.png | |
| Fonts | Change presentation font theme | Text box with "The studio" selected | Opened Fonts menu; picking Classic changed major/minor fonts Inter to Merriweather / Open Sans. (Gemini) | WORKS | roots/prezop-design-b2/shots/04-Fonts-b.png | |
| Background Styles | Apply preset slide background style | Blank slide | Opened gallery (Styles 1-12); picking Style 3 changed slide background #FFFFFF to #1E2B3C. (Gemini) | WORKS | roots/prezop-design-b2/shots/06-BackgroundStyles-b.png | |
| Slide Size | Switch slide aspect ratio or open Page Setup | Blank slide | Opened Slide Size menu; picking Standard (4:3) changed slide width 960.0 to 720.0. (Gemini) | WORKS | roots/prezop-design-b2/shots/07-SlideSize-b.png | |
| Format Background | Open Format Background pane | Blank slide | Opened Format Background pane (ui.pane = background) with fill radios, Color, Transparency, Hide background graphics, and Reset Background. (Gemini) | WORKS | roots/prezop-design-b2/shots/08-FormatBackground-b.png | |
| DeckCraft (Theme) | Apply the DeckCraft theme | Rectangle shape, switched to Paper theme first | Switched theme Paper to DeckCraft, fonts Playfair Display/Lato to Inter/Inter, shape fill #595959 to #2E6FD8. (Gemini) | WORKS | roots/prezop-design-b3/shots/01-DeckCraftTheme-b.png | |
| More (Variants) | Open theme variants gallery and apply a variant | Rectangle shape on slide | Opened Variants list; picking DeckCraft 4 changed slide background #FFFFFF to #000000. (Gemini) | WORKS | roots/prezop-design-b3/shots/02-MoreVariants-b.png | |
| Effects | Change theme effects for shapes | Rectangle shape on slide | Opened Effects menu; picking Soft (b2) and Glow (b3) made no change to the file on two tries. (Gemini) | NOTHING | roots/prezop-design-b3/shots/03-Effects-b.png | |
| Browse for Themes. | Open file picker to load a theme | Blank slide | Opened the Windows Open file dialog (native picker cannot be driven with SetBox). (Gemini) | WORKS | roots/prezop-design-b3/shots/06-BrowseforThemes-b.png | |
| Design Ideas | Open Design Ideas pane | Blank slide | Opened Design Ideas pane (ui.pane = designer) with layout ideas prompt and Presentation themes list. (Gemini) | WORKS | roots/prezop-design-b3/shots/07-DesignIdeas-b.png | |
| Previous row (Themes) | Scroll themes gallery back to the previous row | Blank slide, scrolled forward with Next row first | Pressing Previous row scrolled back to show Harbor and Ember. (Gemini) | WORKS | roots/prezop-design-b4/shots/01-PreviousrowThemes-b.png | |
| Previous row (Variants) | Scroll variants gallery back to the previous row | Blank slide (only 4 variants fit on 1 row) | Stayed grey because all 4 variants fit on one row (Next row is also grey). (Gemini) | GREY OK | roots/prezop-design-b4/shots/02-PreviousrowVariants-b.png | |
| DeckCraft (Variant) | Apply the first DeckCraft variant | Rectangle shape, switched to DeckCraft 4 (#000000) first | Changed slide background #000000 back to #FFFFFF. (Gemini) | WORKS | roots/prezop-design-b4/shots/03-DeckCraftVariant-b.png | |
| Design Suggestions | Open Design Suggestions pane | Blank slide | Clicked twice (600 ms and 1 s waits); nothing opened and file did not change. (Gemini) | NOTHING | roots/prezop-transitions-inv/shots/01-DesignSuggestions-b.png | |

## Transitions

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Preview | Preview the current slide transition | 3 slides with Fade transition on slide 1 | Started transition preview in slide show view (`showing.slide = 1`, `presenterSecs = 2.71`) with Previous/Next/Close. (Gemini) | WORKS | roots/prezop-transitions-b1/shots/01-Preview-b.png | |
| None | Remove the transition from the current slide | Blank slide with Fade transition applied | Removed transition from slide 0 (`transition: fade => empty`, cleared duration/option/advance). (Gemini) | WORKS | roots/prezop-transitions-b1/shots/02-None-b.png | |
| Previous row | Scroll transitions gallery back to previous row | Blank slide, scrolled forward with Next row first | Pressing Previous row scrolled back to show None, Morph, Fade, and Push. (Gemini) | WORKS | roots/prezop-transitions-b1/shots/03-Previousrow-b.png | |
| Duration | Set slide transition duration | Blank slide with Fade transition | Typed 2.5 in Duration spinner; changed `durationMs` 700 to 2500. (Gemini) | WORKS | roots/prezop-transitions-b1/shots/07-Duration-b.png | |
| After | Set time before auto-advancing slide | Blank slide with After: checked | Typed 5 in After spinner; changed `advanceAfterMs` 0 to 5000. (Gemini) | WORKS | roots/prezop-transitions-b1/shots/08-After-b.png | |
| Apply To All | Copy current transition to all slides | 3 slides, Fade transition applied on slide 1 | Applied Fade to slides 0 and 2 as well; slide thumbnails showed "Has animation or transition". (Gemini) | WORKS | roots/prezop-transitions-b1/shots/09-ApplyToAll-b.png | |
| More | Open full transitions gallery and apply transition | Blank slide | Opened 29-item transitions list; picking Dissolve set `transition.kind = dissolve`, `durationMs = 1200`. (Gemini) | WORKS | roots/prezop-transitions-b2/shots/01-More-b.png | |
| Effect Options | Change direction/variant of current transition | Blank slide with Push transition | Opened Effect Options menu; picking From Top changed `transition.option` from `u` to `d`. (Gemini) | WORKS | roots/prezop-transitions-b2/shots/02-EffectOptions-b.png | |
| Sound | Attach a sound to the slide transition | Blank slide | Opened Sound list; picking Chime embedded `Chime.wav` (52,964 bytes) and set `transition.sound = 258`. (Gemini) | WORKS | roots/prezop-transitions-b2/shots/03-Sound-b.png | |

## Animations

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Preview | Preview animations on the current slide | 2 shapes with Fade and Fly animations | Showed status "Previewing animations". (Gemini) | WORKS | roots/prezop-animations-b1/shots/01-Preview-b.png | |
| Animation Duration | Set duration of selected animation | 2 shapes with animations, first selected | Typed 2.5 in Animation Duration spinner; changed `durationMs` 500 to 2500. (Gemini) | WORKS | roots/prezop-animations-b1/shots/03-AnimationDuration-b.png | |
| Animation Delay | Set delay before selected animation starts | 2 shapes with animations, first selected | Typed 1.5 in Animation Delay spinner; changed `delayMs` 0 to 1500. (Gemini) | WORKS | roots/prezop-animations-b1/shots/04-AnimationDelay-b.png | |
| Move Later | Move selected animation later in play order | 2 shapes with Fade (258) then Fly (259), first selected | Swapped order so shape 259 Fly became #0 and shape 258 Fade became #1. (Gemini) | WORKS | roots/prezop-animations-b1/shots/05-MoveLater-b.png | |
| Fade (Entrance) | Add Fade entrance animation to shape | Rectangle shape with no animation | Added entrance animation (`class = entrance`, `effect = fade`, `presetId = 10`). (Gemini) | WORKS | roots/prezop-animations-b1/shots/06-FadeEntrance-b.png | |
| Fade (Exit) | Add Fade exit animation to shape | Rectangle shape with no animation | Added exit animation (`class = exit`, `effect = fadeOut`, `presetId = 10`). (Gemini) | WORKS | roots/prezop-animations-b1/shots/07-FadeExit-b.png | |
| Start | Set when selected animation starts | 2 shapes with animations, first selected | Opened Start menu; picking With Previous changed `animations[0].start` from `onClick` to `withPrevious`. (Gemini) | WORKS | roots/prezop-animations-b2/shots/01-Start-b.png | |
| Previous row | Scroll animations gallery to previous row | 2 shapes with animations | Stayed grey because all 13 quick animation tiles fit on one row. (Gemini) | GREY OK | roots/prezop-animations-b2/shots/02-Previousrow-b.png | |
| Next row | Scroll animations gallery to next row | 2 shapes with animations | Stayed grey because all 13 quick animation tiles fit on one row. (Gemini) | GREY OK | roots/prezop-animations-b2/shots/03-Nextrow-b.png | |
| More | Open full animations gallery and apply effect | Rectangle shape with no animation | Opened 31-item animations list; picking Bounce added entrance animation (`effect = bounce`, `presetId = 26`, `durationMs = 2000`). (Gemini) | WORKS | roots/prezop-animations-b3/shots/01-More-b.png | |
| Effect Options | Change direction/variant of selected animation | 2 shapes with Fly In animation selected | Opened Effect Options menu; picking From Top changed `animations[0].option` from `b` to `t`. (Gemini) | WORKS | roots/prezop-animations-b3/shots/02-EffectOptions-b.png | |
| Add Animation | Open menu to add an additional animation | 2 shapes with animations, first selected | Clicked twice (with 1 s wait); nothing opened and file did not change. (Gemini) | NOTHING | roots/prezop-animations-b3/shots/03-AddAnimation-b.png | |
| Trigger | Open menu to set animation trigger | 2 shapes with animations, first selected | Clicked twice (with 1 s wait); nothing opened and file did not change. (Gemini) | NOTHING | roots/prezop-animations-b3/shots/04-Trigger-b.png | |
| Animation Painter | Copy animation from one object to another | 2 shapes with animations, first selected | Clicked twice (with 1 s wait); no status/mode change appeared and destination shape was not clicked. (Gemini) | NOT SURE | roots/prezop-animations-b3/shots/05-AnimationPainter-b.png | |

## Slide Show

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Record | Start recording slide show | 3 slides | Button is grey in the Slide Show ribbon (`Record [Button,grey]`; clicking by name hit the Record tab). (Gemini) | NOT BUILT | roots/prezop-animations-b3/shots/06-SlideShowInv-b.png | |
| Always Use Subtitles | Toggle live subtitles during slide show | 3 slides | Showed status message: "Subtitles are not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-slideshow-b1/shots/07-AlwaysUseSubtitles-b.png | |
| Subtitle Settings | Open subtitle settings menu | 3 slides | Showed status message: "Subtitles are not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-slideshow-b1/shots/08-SubtitleSettings-b.png | |
| Keep Slides Updated | Sync slides with a shared file | 3 slides | Showed status message: "Keeping slides updated from a shared file is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-slideshow-b1/shots/09-KeepSlidesUpdated-b.png | |
| Rehearse with Coach | Open AI speaking coach during rehearsal | 3 slides | Showed status message: "Rehearse with Coach is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-slideshow-b1/shots/10-RehearsewithCoach-b.png | |
| Monitor | Choose display monitor for slide show | 3 slides (single monitor) | Button stayed grey (`Monitor [Button,grey]`). (Gemini) | NOT BUILT | roots/prezop-slideshow-b1/shots/11-Monitor-b.png | |
| Use Timings | Toggle using slide timings during show | 3 slides | Toggled Use Timings; reopening Set Up Slide Show showed `fields.ut` changed `True` to `False`. (Gemini) | WORKS | roots/prezop-slideshow-b2/shots/03-UseTimings-b.png | |
| Play Narrations | Toggle playing narrations during show | 3 slides | Toggled Play Narrations; reopening Set Up Slide Show showed `fields.nn` (Show without narration) changed `False` to `True`. (Gemini) | WORKS | roots/prezop-slideshow-b2/shots/04-PlayNarrations-b.png | |
| Custom Slide Show | Create and manage custom slide shows | 3 slides | Opened Custom Shows dialog, typed `1,3` in Slides, clicked Create; reopening listed `Custom Show 1` with Show and Delete enabled. (Gemini) | WORKS | roots/prezop-record-b1/shots/01-CustomSlideShowPersist-b.png | |
| Set Up Slide Show | Configure slide show options | 3 slides | Opened Set Up Slide Show dialog, checked Loop continuously until 'Esc', clicked OK; reopening showed `fields.loop = True`. (Gemini) | WORKS | roots/prezop-record-b1/shots/02-SetUpSlideShowPersist-b.png | |
| Show Media Controls | Toggle showing media controls during show | 3 slides | Clicked checkbox; no file or dialog field change was exposed to confirm the toggle state. (Gemini) | NOT SURE | roots/prezop-review-inv/shots/02-ShowMediaControls-b.png | |

## Record

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Cameo | Insert live camera feed | 3 slides | Button stayed grey (`Cameo [Button,grey]`). (Gemini) | NOT BUILT | roots/prezop-record-b1/shots/03-Cameo-b.png | |
| Screen Recording | Record screen and insert video | 3 slides | Showed status message: "Screen recording is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-record-b1/shots/05-ScreenRecording-b.png | |
| Clear Recording | Clear recorded narration/timings | 3 slides | Showed status message: "There is no recording in this app to clear." (Gemini) | MESSAGE ONLY | roots/prezop-record-b1/shots/06-ClearRecording-b.png | |
| Preview | Preview the recorded slide show | 3 slides | Showed status message: "There is no recording in this app to preview." (Gemini) | MESSAGE ONLY | roots/prezop-record-b1/shots/07-Preview-b.png | |
| Reset to Cameo | Reset camera placeholder | 3 slides | Showed status message: "A camera picture is not part of this file editor." (Gemini) | MESSAGE ONLY | roots/prezop-record-b1/shots/08-ResettoCameo-b.png | |
| Save as Show | Save presentation as a slide show (.ppsx) | 3 slides | Opened the generic Export dialog defaulting to PDF (.pdf) with no .ppsx show format option. (Gemini) | WRONG | roots/prezop-record-b1/shots/09-SaveasShow-b.png | |
| Export to Video | Export presentation as a video file | 3 slides | Opened the generic Export dialog defaulting to PDF (.pdf) with no video format (.mp4/.wmv) option. (Gemini) | WRONG | roots/prezop-record-b1/shots/10-ExporttoVideo-b.png | |
| Learn More | Open help about recording | 3 slides | Clicked twice (with 1 s wait); nothing opened, no status message, and file did not change. (Gemini) | NOTHING | roots/prezop-review-inv/shots/01-LearnMore-b.png | |

## Review

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Spelling | Check spelling of text on slides | Text box containing "This sentnce has a speling error." | Opened Check Spelling dialog; reported "Spell check complete. No en-US dictionary is installed, so only common misspellings are found." and missed both typos. (Gemini) | NOT SURE | roots/prezop-review-b1/shots/01-Spelling-b.png | |
| Thesaurus | Show synonyms for selected word | Text box with "happy" selected | Opened Thesaurus pane (`ui.pane = thesaurus`) and showed `No synonyms for "happy".` (Gemini) | NOT SURE | roots/prezop-review-b1/shots/02-Thesaurus-b.png | |
| Check Accessibility | Check presentation for accessibility issues | Blank slide with picture (no alt text) | Opened Accessibility Checker dialog and listed "Missing slide title" and "Alternative text is a file name - Picture 1". (Gemini) | WORKS | roots/prezop-review-b1/shots/03-CheckAccessibility-b.png | |
| Translate | Translate selected text | Text box with "The studio" selected | Button stayed grey with text selected (`Translate [Button,grey]`). (Gemini) | NOT BUILT | roots/prezop-review-b1/shots/04-Translate-b.png | |
| Compare | Compare with another presentation | 3 slides | Opened the Windows Open file dialog to pick a second presentation (native picker cannot be driven with SetBox). (Gemini) | WORKS | roots/prezop-review-b1/shots/06-Compare-b.png | |
| Accept All | Accept all changes during review | 2 comments on slide (no active Compare session) | Stayed grey because no comparison review is active. (Gemini) | GREY OK | roots/prezop-review-b1/shots/07-AcceptAll-b.png | |
| End Review | End the current comparison review | 2 comments on slide (no active Compare session) | Stayed grey because no comparison review is active. (Gemini) | GREY OK | roots/prezop-review-b1/shots/08-EndReview-b.png | |
| Language | Set proofing language for selected text | Text box with "The studio" selected | Opened Language dialog; picked English (United Kingdom) and clicked OK, updating run properties (30 places) and showing English (United Kingdom) on the status bar. (Gemini) | WORKS | roots/prezop-review-b2/shots/01-Language-b.png | |
| New Comment | Add a new comment to the slide | Text box with "The studio" selected | Opened New Comment dialog; typed "Nice slide" and clicked Post, adding comment #1 and opening Comments pane. (Gemini) | WORKS | roots/prezop-review-b3/shots/01-NewComment-b.png | |
| Previous | Jump to the previous comment | 2 comments on slide, clicked Next first | Showed raw error message: `invalid parameters for 'comment.prev': no more comments` instead of moving back to comment 1. (Gemini) | ERROR | roots/prezop-review-b3/shots/02-Previous-b.png | |
| Next | Jump to the next comment | 2 comments on slide, Comments pane open | Moved comment focus from index 0 to index 1 (`commentFocus[1]: 0 => 1`). (Gemini) | WORKS | roots/prezop-review-b3/shots/03-Next-b.png | |
| Delete | Delete the selected comment | 2 comments on slide, Comments pane open | Removed comments (`comments: 2 => 0`; pane showed "No comments yet."). (Gemini) | WORKS | roots/prezop-review-b3/shots/04-Delete-b.png | |
| Show Comments | Open or toggle the Comments pane | 2 comments on slide | Opened Comments pane (`ui.pane = comments`) listing both comments. (Gemini) | WORKS | roots/prezop-review-b3/shots/05-ShowComments-b.png | |
| Mark All as Read | Mark all comments as read/resolved | 2 unresolved comments on slide | Set `resolved: False => True` on both comments. (Gemini) | WORKS | roots/prezop-review-b3/shots/06-MarkAllasRead-b.png | |
| Show Changes | Show shared-file change history | 2 comments on slide | Showed status message: "Shared-file history is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-review-b3/shots/07-ShowChanges-b.png | |

## View

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Normal | Switch back to Normal slide view | Started in Slide Master view (3 slides) | Clicked View > Normal twice (with 1 s wait); stayed in Slide Master view and did not return to Normal view. (Gemini) | NOTHING | roots/prezop-view-b2/shots/01-Normal-b.png | |
| Slide Master | Open Slide Master view | 3 slides | Switched to Slide Master view (`target.kind: slides => layout`), opened Slide Master tab and Masters layout tree. (Gemini) | WORKS | roots/prezop-view-b1/shots/02-SlideMaster-b.png | |
| Handout Master | Open Handout Master view | 3 slides | Switched to Handout Master view (`target.kind: slides => handout`) and opened Handout Master tab. (Gemini) | WORKS | roots/prezop-view-b1/shots/03-HandoutMaster-b.png | |
| Notes Master | Open Notes Master view | 3 slides | Switched to Notes Master view (`target.kind: slides => notesMaster`) and opened Notes Master tab. (Gemini) | WORKS | roots/prezop-view-b1/shots/04-NotesMaster-b.png | |
| Grid Options | Open dialog to change grid and guide settings | 3 slides | Opened Grid Options dialog, checked Display grid on screen and typed 12 in Spacing (pt): (Enter submitted dialog); reopening showed `gridlines=True`, `spacing=12.0`, and `ui.gridlines: False => True`. (Gemini) | WORKS | roots/prezop-view-b2/shots/02-GridOptions-b.png | |
| Zoom | Open zoom menu and change slide zoom | 3 slides (82.22% fit) | Opened Zoom menu (`400%` to `33%`, `Fit`); picked `150%`, changing `canvasScale` from 0.8222 to 1.5 and `ui.zoom` to 1.5. (Gemini) | WORKS | roots/prezop-view-b2/shots/03-Zoom-b.png | |
| Fit to Window | Zoom slide back to fit the window | 3 slides zoomed to 150% | Changed `canvasScale` from 1.5 back to 0.8222 and cleared `ui.zoom`. (Gemini) | WORKS | roots/prezop-view-b2/shots/04-FittoWindow-b.png | |
| Grayscale | Display the slide in grayscale | Slide with color sample picture | Set `ui.grayscale: False => True`; screenshot shows the picture in grayscale on both the slide and thumbnail. (Gemini) | WORKS | roots/prezop-view-b2/shots/05-Grayscale-b.png | |
| Arrange All | Arrange open presentation windows side by side | 3 slides | Showed status message: "Arranging windows is not in this app. New Window opens a second view of this presentation." (Gemini) | MESSAGE ONLY | roots/prezop-view-b2/shots/06-ArrangeAll-b.png | |
| Cascade | Cascade open presentation windows | 3 slides | Showed status message: "Cascading windows is not in this app. New Window opens a second view of this presentation." (Gemini) | MESSAGE ONLY | roots/prezop-view-b2/shots/07-Cascade-b.png | |
| Switch Windows | Show open windows so user can switch | 3 slides | Immediately opened a second window (`Presentation8:2`) instead of offering a list of open windows to switch between. (Gemini) | WRONG | roots/prezop-view-b2/shots/08-SwitchWindows-b.png | |
| Move Split | Move the split bar between panes | 3 slides | Showed status message: "There is no split in this app to move." (Gemini) | MESSAGE ONLY | roots/prezop-view-b2/shots/09-MoveSplit-b.png | |

## Help

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Help | Open help documentation or guide | 3 slides | Opened the Command Palette (`Search commands`, `.result.palette: False => True`) instead of a help guide or documentation. (Gemini) | WRONG | roots/prezop-help-and-ctx-inv/shots/01-HelpButton-b.png | |
| Contact Support | Open support contact page or dialog | 3 slides | Showed status message: "Contact Support is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-help-and-view-scroll/shots/03-ContactSupport-b.png | |
| Feedback | Open feedback form or dialog | 3 slides | Showed status message: "Feedback is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-help-and-view-scroll/shots/04-Feedback-b.png | |
| Show Training | Show training tutorials | 3 slides | Showed status message: "Training is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-help-and-view-scroll/shots/05-ShowTraining-b.png | |
| What's New | Show recent release notes or changes | 3 slides | Showed status message: "What's New is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-help-and-view-scroll/shots/06-WhatsNew-b.png | |
| Get PowerPoint Mobile App | Show link/info for the mobile app | 3 slides | Showed status message: "The PowerPoint mobile app is not in this app." (Gemini) | MESSAGE ONLY | roots/prezop-help-and-view-scroll/shots/07-GetMobileApp-b.png | |

## Shape Format

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Shapes | Open gallery to insert a shape | Rectangle selected | Opened Shapes gallery and picked `Isosceles Triangle`; switched active tool to shape (`preset=triangle`). (Gemini) | WORKS | roots/prezop-shape-b2r/shots/01-Shapes-b.png | |
| Text Box | Insert a text box | Rectangle selected | Inserted a new text box (`slides[0].shapes: 1 => 2`) and placed caret inside it. (Gemini) | WORKS | roots/prezop-shape-b1/shots/02-TextBox-b.png | |
| Edit Shape | Change the selected shape to another shape | Rectangle selected | Opened Change Shape gallery and picked `Oval`; changed `preset: rect => ellipse`. (Gemini) | WORKS | roots/prezop-shape-b2r/shots/02-EditShape-b.png | |
| Merge Shapes | Combine two overlapping shapes | Rectangle and overlapping ellipse selected | Opened Merge Shapes menu and picked `Union`; merged 2 shapes into 1 custom Freeform (`shapes: 2 => 1`). (Gemini) | WORKS | roots/prezop-shape-b2r/shots/03-MergeShapes-b.png | |
| Shape Styles | Apply a preset shape style | Rectangle selected | Opened Quick Styles gallery and picked `Quick Style 10`; changed fill `#2E6FD8 => #F26B1D` and refs `accent1 => accent2`. (Gemini) | WORKS | roots/prezop-shape-b2r/shots/04-ShapeStyles-b.png | |
| Shape Fill | Open fill color menu to change shape fill | Rectangle selected | Clicked button with dropdown arrow; opened no menu and immediately applied solid `accent1` fill. (Gemini) | NO CHOICE | roots/prezop-shape-b1/shots/06-ShapeFill-b.png | |
| Shape Outline | Open outline color menu to change border | Rectangle selected | Clicked button with dropdown arrow; opened no menu and immediately applied solid `tx1` outline. (Gemini) | NO CHOICE | roots/prezop-shape-b1/shots/07-ShapeOutline-b.png | |
| Shape Effects | Apply shadow, glow, or other effect | Rectangle selected | Opened Shape Effects > Shadow > Outer; added `outerShadow` (`align=tl`, `blur=4.0`, `dir=45.0`). (Gemini) | WORKS | roots/prezop-shape-b3/shots/01-ShapeEffects-b.png | |
| Text Fill | Change fill color of text in shape | Rectangle with text selected | Opened color menu and picked `Red`; applied solid RGB(255,0,0) text fill. (Gemini) | WORKS | roots/prezop-shape-b4/shots/01-TextFill-b.png | |
| Text Outline | Change outline color of text in shape | Rectangle with text selected | Opened color menu and picked `Red`; updated text outline/run properties (84 places). (Gemini) | WORKS | roots/prezop-shape-b4/shots/02-TextOutline-b.png | |
| Text Effects | Apply text warp or shadow effect | Rectangle with text selected | Opened Text Effects menu and picked `Arch Up`; set `shape.text.body.warp = textArchUp`. (Gemini) | WORKS | roots/prezop-shape-b4/shots/03-TextEffects-b.png | |
| Alt Text | Open dialog to add alt text or mark decorative | Rectangle selected | Opened Alt Text dialog, checked `Mark as decorative`, clicked OK; set `shape.decorative: False => True`. (Gemini) | WORKS | roots/prezop-shape-b3/shots/02-AltText-b.png | |
| Bring Forward | Bring selected shape forward in layer order | Rectangle behind overlapping ellipse | Opened menu and picked `Bring to Front`; swapped z-order so ellipse became `shapes[0]` and rectangle became `shapes[1]`. (Gemini) | WORKS | roots/prezop-shape-b4/shots/04-BringForward-b.png | |
| Send Backward | Send selected shape backward in layer order | Rectangle brought in front of ellipse | Opened menu and picked `Send to Back`; swapped z-order back so rectangle became `shapes[0]`. (Gemini) | WORKS | roots/prezop-shape-b5/shots/01-SendBackward-b.png | |
| Selection Pane | Open Selection pane listing slide objects | Rectangle selected | Opened Selection pane (`ui.pane = selection`) listing `Rectangle 1`, Show All, Hide All, Hide/Lock buttons. (Gemini) | WORKS | roots/prezop-shape-b3/shots/08-SelectionPane-b.png | |
| Align | Align or distribute selected shapes | Rectangle and ellipse selected | Opened Align menu and picked `Align Left`; moved ellipse `x: 330 => 200` to align with rectangle. (Gemini) | WORKS | roots/prezop-shape-b5/shots/02-Align-b.png | |
| Group | Open Group/Ungroup menu for selected shapes | Rectangle and ellipse selected | Clicked button with dropdown arrow; opened no menu and immediately grouped both shapes into 1 group (`shapes: 2 => 1`). (Gemini) | NO CHOICE | roots/prezop-shape-b4/shots/07-Group-b.png | |
| Rotate | Open menu to rotate or flip shape | Rectangle selected | Clicked button with dropdown arrow; opened no menu and immediately rotated shape 90 degrees (`rot: 0 => 90`). (Gemini) | NO CHOICE | roots/prezop-shape-b4/shots/08-Rotate-b.png | |

## Picture Format

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Remove Background | Remove picture background | Sample picture (solid blue rectangle) selected | Showed raw error message: `invalid parameters for 'picture.removeBackground': no background found: select a picture whose edges show its background`. (Gemini) | ERROR | roots/prezop-pic-b1/shots/01-RemoveBackground-b.png | |
| Corrections | Adjust brightness or contrast | Sample picture selected | Opened menu and picked `Brightness +20%`; changed `adjust.brightness: 0.0 => 0.2`. (Gemini) | WORKS | roots/prezop-pic-b1/shots/02-Corrections-b.png | |
| Color | Adjust saturation or recolor picture | Sample picture selected | Opened menu and picked `Sepia`; added duotone RGB color transform. (Gemini) | WORKS | roots/prezop-pic-b1/shots/03-Color-b.png | |
| Artistic Effects | Apply artistic effect to picture | Sample picture selected | Opened menu and picked `Blur`; created `photo-artisticBlur.png` and set `effect = artisticBlur`. (Gemini) | WORKS | roots/prezop-pic-b1/shots/04-ArtisticEffects-b.png | |
| Transparency | Set picture transparency | Sample picture selected | Opened menu and picked `50%`; set `fill.alpha = 0.5`. (Gemini) | WORKS | roots/prezop-pic-b1/shots/05-Transparency-b.png | |
| Change Picture | Open file picker to replace picture | Sample picture selected | Opened the Windows Open file dialog on retry with 1 s wait (native picker cannot be driven with SetBox). (Gemini) | WORKS | roots/prezop-pic-b2/shots/01-ChangePicture-b.png | |
| Reset Picture | Reset picture adjustments to original | Picture with Brightness +20% | Reset `adjust.brightness: 0.2 => 0.0`. (Gemini) | WORKS | roots/prezop-pic-b2/shots/04-ResetPicture-b.png | |
| Compress Pictures | Compress picture resolution to reduce size | Sample picture selected | Opened Compression options dialog, picked E-mail (96 ppi), clicked Compress; reported "Pictures are already at or below that resolution". (Gemini) | WORKS | roots/prezop-pic-b2/shots/02-CompressPictures-b.png | |
| Picture Border | Add or change border around picture | Sample picture selected | Opened color menu and picked `Red`; added solid RGB(255,0,0) border. (Gemini) | WORKS | roots/prezop-pic-b2/shots/03-PictureBorder-b.png | |
| Reset Style | Reset picture style and border | Picture with Red border | Removed the border line (`shape.line` cleared). (Gemini) | WORKS | roots/prezop-pic-b2/shots/05-ResetStyle-b.png | |
| Alt Text | Open dialog to add alt text or mark decorative | Sample picture selected | Opened Alt Text dialog, checked `Mark as decorative`, clicked OK; set `shape.decorative: False => True`. (Gemini) | WORKS | roots/prezop-pic-b2/shots/06-AltText-b.png | |

## Table Design

| Button | What it should do | What I set up | What happened | Result | Screenshot file | After (new build) |
|---|---|---|---|---|---|---|
| Header Row | Toggle header row styling | 3x3 table with words, cells (1,1)-(1,2) selected | Toggled `table.firstRow: True => False`. (Gemini) | WORKS | roots/prezop-tbldesign-b1/shots/01-HeaderRow-b.png | |
| Total Row | Toggle total row styling | 3x3 table with words | Toggled `table.lastRow: False => True`. (Gemini) | WORKS | roots/prezop-tbldesign-b1/shots/02-TotalRow-b.png | |
| Banded Rows | Toggle banded rows styling | 3x3 table with words | Toggled `table.bandRow: True => False`. (Gemini) | WORKS | roots/prezop-tbldesign-b1/shots/03-BandedRows-b.png | |
| First Column | Toggle first column styling | 3x3 table with words | Toggled `table.firstCol: False => True`. (Gemini) | WORKS | roots/prezop-tbldesign-b1/shots/04-FirstColumn-b.png | |
| Last Column | Toggle last column styling | 3x3 table with words | Toggled `table.lastCol: False => True`. (Gemini) | WORKS | roots/prezop-tbldesign-b1/shots/05-LastColumn-b.png | |
| Banded Columns | Toggle banded columns styling | 3x3 table with words | Toggled `table.bandCol: False => True`. (Gemini) | WORKS | roots/prezop-tbldesign-b1/shots/06-BandedColumns-b.png | |
| Table Styles Gallery | Apply a preset table style | 3x3 table with words | Clicked `Medium Style 2 - Accent 2` orange tile; changed `table.style: medium2-accent1 => medium2-accent2`. (Gemini) | WORKS | roots/prezop-tbldesign-b3/shots/06-TableStyleOrange-b.png | |
| Borders | Open borders menu and apply borders | 3x3 table, middle cells selected | Opened Borders menu and picked `All Borders`; added solid black borders (208 places). (Gemini) | WORKS | roots/prezop-tbldesign-b2/shots/01-Borders-b.png | |
| Draw Table | Turn on Draw Table tool | 3x3 table with words | Switched active tool to `shape` with `preset = drawTable`. (Gemini) | WORKS | roots/prezop-tbldesign-b1/shots/08-DrawTable-b.png | |
| Eraser | Turn on table border eraser tool | 3x3 table with words | Switched active tool to `tableEraser`. (Gemini) | WORKS | roots/prezop-tbldesign-b1/shots/09-Eraser-b.png | |
| Pen Color | Set border pen color | 3x3 table, middle cells selected | Opened menu and picked `Red`; applied solid red RGB(192,0,0) borders (208 places). (Gemini) | WORKS | roots/prezop-tbldesign-b3/shots/01-PenColor-b.png | |
| Pen Style | Set border pen dash style | 3x3 table, middle cells selected | Opened menu and picked `Dash`; applied `dash` preset borders (221 places). (Gemini) | WORKS | roots/prezop-tbldesign-b3/shots/02-PenStyle-b.png | |
| Pen Weight | Set border pen thickness | 3x3 table, middle cells selected | Opened menu and picked `2.25 pt`; updated cell borders (221 places). (Gemini) | WORKS | roots/prezop-tbldesign-b3/shots/03-PenWeight-b.png | |
| Text Fill | Set text color in selected cells | 3x3 table, middle cells selected | Opened menu and picked `Accent`; applied solid RGB(46,117,182) text fill (132 places). (Gemini) | WORKS | roots/prezop-tbldesign-b3/shots/04-TextFill-b.png | |
| Text Effects | Apply text style/effect in cells | 3x3 table, middle cells selected | Opened menu and checked `Bold`; set `bold = True` on selected cell text (112 places). (Gemini) | WORKS | roots/prezop-tbldesign-b3/shots/05-TextEffects-b.png | |
| Format Text Effects... | Open Format Shape pane on Text Options | 3x3 table with words | Opened Format Shape pane directly on Text Options (`ui.formatTab: fill => text`, `ui.pane = format`). (Gemini) | WORKS | roots/prezop-tbldesign-b2/shots/07-FormatTextEffects-b.png | |
