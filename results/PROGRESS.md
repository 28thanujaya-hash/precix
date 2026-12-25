# READ FIRST (20 December, 2:30 PM)

Codex stopped at 2:06 PM because of its usage limit. Gemini carries on. Read results/START-HERE-GEMINI.md: it says exactly which buttons are finished and where to begin. Where the older lines below say something else, START-HERE-GEMINI.md wins.

## Gemini

Last tab finished: PrezoP View (12/12 non-skipped, 10 skipped), PrezoP Help (6/6), PrezoP Shape Format (18/18), PrezoP Picture Format (11/11 non-skipped, 6 skipped), and PrezoP Table Design (16/16 checked, saved in results/prezop.md, 2026-12-25 09:10). Next: PrezoP Table Layout (Layout).

# Progress of Codex (finished, keep as a record)

Status: not finished. PreseW Table Layout is complete. PreseW Picture Format is complete for this pass: 33 live controls have result rows. Next: Shape Format; 5 Shape Format buttons have initial results.

Memory check before the Picture Format run returned 673 MB. After two two-minute waits it returned 657 MB and then 587 MB. This is below the 700 MB start threshold in PROMPT.md section 9, so I stopped before pressing any Picture Format button. The Picture Format inventory was saved to `roots/lists/presew-picture-format-inventory.ps1`; no Picture Format results were recorded.

Started again 20 Dec 2026, 9:30 AM. Free memory later rose above 700 MB. Read `PROMPT.md`, `tools/lib.ps1`, `tools/press-presew.ps1` and the PreseW example before use. Ran the live Picture Format inventory. Tested Corrections (Sharpen), Color (Sepia), Transparency (50%), Artistic Effects (menu opened; Blur choice not found), Picture Effects (Shadow menu), Compress Pictures, Change Picture (error: path or data required), Reset Picture, Alt Text, Position, Wrap Text, Rotate, Icon Color, Change, Reset, Styles and Border. Saved rows and screenshots throughout the tab. Finished all 33 live Picture Format controls, including the disabled grouping controls with one picture selected.

## Handover

- Continue with PreseW Shape Format, then Chart Design, Format (chart), SmartArt Design, Equation and Outlining. After those, do the PreseW NOT SURE retests and specified disagreement retests from section 9.
- Then PrezoP: every button, from the first tab.
- Then PreciX: every button, from the first tab.
- Keep all work inside this folder, avoid owner windows and check memory before starting an app.

Picture Format complete for this pass: 33 live controls have rows in esults/presew.md. The two grey grouping controls are Grey OK for a single selected picture. Next: finish Shape Format (live inventory saved; five buttons tested), then Chart Design, Format (chart), SmartArt Design, Equation and Outlining. Remaining NOT SURE buttons and requested retests still need the section 9 follow-up.




Shape Format complete in this pass: all 34 live controls have rows in `results/presew.md` and screenshots under `roots/presew-shape-*`. Four controls visibly did their job; Group and Group options were grey with only one shape selected. The remaining 28 are NOT SURE because the test setup or helper did not show a completed outcome. Next: Chart Design, then Format (chart), SmartArt Design, Equation and Outlining. Then redo earlier NOT SURE items and required disagreements per PROMPT.md section 9.

Chart Design was checked from the live ribbon and all 21 controls now have rows in `results/presew.md`. Two visible changes were confirmed; 19 remain NOT SURE because their choice or data change was not completed. Next: PreseW Format (chart), then SmartArt Design, Equation and Outlining.

Format (chart) was checked from the live ribbon; all 30 controls have rows in `results/presew.md`. Four actions showed a document or pane change; the remaining 26 are NOT SURE because their change was not confirmed. Next: SmartArt Design, then Equation and Outlining.

Diagram Design has started but is not complete. A Basic Process SmartArt was inserted from Insert > Diagram. Add Shape changed the graphic; Promote said the item was already at the top level; Demote changed the graphic. The next setup failed because the Insert Diagram dialog's OK button was not found. The three results are not yet in the main table. Resume by checking the Insert Diagram dialog after each new file, then finish Diagram Design before Equation and Outlining.

SmartArt Design (live tab label: Diagram Design) is in progress with 15 button rows saved in results/presew.md: 13 WORKS; Promote and Basic List are NOT SURE. Initial cases inserted SmartArt after tab switching and gave false NOT FOUND results; corrected cases insert first. Whole-window screenshot capture fails with an invalid handle, but PreseW page renders and document inspector changes are saved. Next: finish remaining Diagram Design controls and retest the two NOT SURE results.

Diagram Design is complete for this pass: 22 live ribbon controls have rows (18 WORKS, 4 NOT SURE). Live choices tested included Basic List, Basic Process, Basic Cycle, Hierarchy, Basic Pyramid, Basic Radial, Change Colors with Accent 4, More with a Basic Cycle choice, and both layout navigation arrows. Next: PreseW Equation, then Outlining, then retest PreseW NOT SURE buttons tab by tab.

Equation is in progress with five button rows saved: Display and Justification changed equation state; Equation, Unicode and Ink Equation are NOT SURE for the recorded reasons. Next: test the other live Equation controls and retest these three using the actual button/choices.

Equation now has ten button rows. Inline and Close Equation are WORKS; Equation, Unicode and LaTeX remain NOT SURE pending a completed choice or visible result. Next: finish Equation's live controls, then retest the three NOT SURE buttons.

Equation has 15 rows. Number adds display formatting and a number marker. Structures, More and Convert still need a real final selection; Text showed no change. Next: test Normal Text, Equation Options, symbol choices and row navigation; choose actual gallery items.

Equation now has 20 rows. A real fraction, not-equal symbol and built-in triangle equation were inserted. Equation options > Linear changed math.linear to true. Convert > Current - Professional made no visible difference; it needs a different initial mode for a fair retest. Next: check the remaining live symbol buttons and row arrows, then close out Equation and go to Outlining.

Saved Equation symbol checks: =, ~, ×, ÷, !, ∝, < and the Next row/Previous row controls all changed the displayed equation or gallery as intended. Continuing with the second row of symbol buttons and checking remaining tab controls.

The second symbol row is saved: ∓, ≅, ≈, ≡ and ∀ all inserted into the equation. Remaining Equation checks are mode/format controls and retests for Unicode, LaTeX and the built-in gallery. The current summary will be rebuilt after duplicate retest rows are consolidated.

Equation symbol coverage is saved through all 20 visible symbol choices plus Next row and Previous row. The second Display control produced the same display=True change as the first, so it is a REPEAT candidate. The last batch stopped after that first case when the app control connection timed out. Free memory was 284 MB; wait two minutes and recheck before any app launch.

Equation is complete for the first pass: 39 live controls have rows in results/presew.md (32 WORKS, 1 REPEAT, 2 NOTHING, 2 WRONG, 2 NOT SURE). Insert > Equation was retested with selected text and no selection: it converted the selected word to an equation and inserted a blank equation at the caret. Equation NOT SURE rows are Text and Normal Text; retest them with a valid selection later. Next: PreseW Outlining, then the earlier NOT SURE retests.

Outlining has five saved button rows. Promote and Demote changed paragraph heading levels, Demote to Body Text returned it to Normal, and Move Up swapped the selected paragraph with the one above. Next: Move Down, Expand, Collapse and the display checkboxes.

Outlining now has ten rows. Move Down swapped the selected paragraph with the next one; Collapse added the selected heading to the collapsed list; both display checkboxes changed their view settings. Expand needs one clean test because it was pressed after Collapse in the same case, leaving no final change. Next: retest Expand, then check Outline Level, Show Level and Close Outline View.

Outlining is complete for this pass: all 13 live ribbon controls have rows and all 13 are WORKS. Expand removed the collapsed state; Outline Level changed Heading1 to Heading2; Show Level changed the visible level from All Levels to Level 2; Close Outline View returned to Print view. Next per PROMPT.md section 11: retest PreseW NOT SURE buttons tab by tab, then continue to PrezoP and PreciX.

The current next task is the first Home NOT SURE retest batch, starting with Enclose Characters, Text Effects and Typography, Text Highlight Color, Text Highlight Color options and Font Color options. Free memory was 574 MB; wait two minutes and recheck before starting the app.

Home NOT SURE retest batch 1: Text Effects and Typography, Text Highlight Color, and Text Highlight Color options are now WORKS with saved menu choices. Enclose Characters and Font Color options remain NOT SURE until a visible choice is applied; the first menu choices were Close and Automatic respectively.

Home retest batch 1 is resolved: Enclose Characters works when given a single character, and Font Color options works with #E97132. The other three buttons in the batch are also confirmed WORKS. Five Home NOT SURE rows were replaced, keeping one row per button.

Home retest batch 2: Bullets options, Multilevel List options and Sort are WORKS with saved choice/order evidence. Font settings and Phonetic Guide opened their dialogs but need values entered and OK pressed before a verdict. Next: complete those dialogs and continue the Home NOT SURE list.

Home retest batch 3: Font settings and Phonetic Guide are now WORKS. Font settings changed the selected word to 18 pt bold; Phonetic Guide stored “vih-zit-ers” as a ruby reading. The dialogs closed when Enter was used in their input fields, and the saved document values confirm both actions.

Home retest batch 4: Show/Hide ¶, Justify, both text directions and Shading options are now WORKS. View marks changed to true, justification was applied to the long paragraph, bidi changed in both directions, and #156082 was applied as shading.

Home retest batch 4: Borders added a visible bottom line; More opened the style gallery and Heading 1 changed the paragraph style. Paragraph settings and Paragraph Tools still need a real value/choice. Next also repeat Next row with a style choice.

Home retest batch 5: Paragraph settings now applies Spacing after 12; Paragraph Tools removed repeated spaces; Next row showed more styles and applied Heading 2. All three are WORKS with saved page/document evidence.

Home retest batch 6: Copy inserted the copied word at the new caret, Paste options applied Merge Formatting, and Clipboard settings opened a pane containing the copied word. Find still needs a query choice; Format still needs a confirmed formatting change.

Home retest batch 7: Find opened the Navigation pane but the helper typed into the wrong search box; Format did not confirm painting onto the destination word; Fonts expanded a family without applying one; Options showed font sizes but none was chosen; Font Color was pressed after its target was already orange. These five remain NOT SURE and will be retried with the correct field or target.

Home retest batch 8: Find now searches the document and showed a result; Fonts applied Arial; Options applied 18 pt; Font Color applied the preset orange to a second word. These four NOT SURE rows are now WORKS. Format remains NOT SURE because selecting the destination through the setup command did not show a formatting change.

Home retest batch 9: Styles settings is WORKS because it opened the Styles pane with style and management controls. Add-ins opened Templates and Add-ins but still needs an option change; Editor opened proofing suggestions but needs a correction choice.

Home retest batch 10: Editor corrected “sentnce” to “sentence” and reported spelling/grammar complete, so Editor is WORKS. Add-ins accepted a checkbox and closed its dialog, but I could not confirm the setting persisted; it remains NOT SURE. Next: verify Add-ins persistence and retry Format; then continue the remaining PreseW tabs.

Home Add-ins retest completed: after toggling Automatically update document styles and pressing OK, reopening the dialog showed link=True. The setting persisted, so Add-ins is WORKS.

Home retests are complete except Format, which remains NOT SURE after repeated attempts because no destination formatting change could be confirmed. Next, continue the PreseW Insert NOT SURE list with Shapes, Table, Pictures, Icons and Diagram.

Insert retest batch 1: Shapes inserted a Rectangle and Table inserted the 4-column by 1-row grid; both are WORKS. Pictures opened a system file picker that the tool could not target by its expected file-name field. Icons opened a file-picker/gallery, then the accessibility query failed before an icon was selected; these two remain NOT SURE. Next retest: recover the correct dialog controls for Pictures and Icons, then continue Diagram and the next Insert controls.

Insert retest batch 2: Chart inserted after choosing Clustered Column and pressing OK, so Chart is WORKS. Diagram dialog opened but the attempt changed the category to List and did not apply a layout; it remains NOT SURE. 3D Models was grey even with selected text, so it remains NOT SURE pending a better applicable setup. Next: correct the Diagram category/layout flow and inspect the remaining Insert controls.

Insert retest batch 3: Diagram now works. Process > Basic Process was selected and OK inserted the diagram; Diagram Design appeared. Next controls: Link, Bookmark, Cross-reference, Comment and Header/nearby Insert controls as appropriate.

Insert retest batch 4: Link, Bookmark and Comment are WORKS. A hyperlink to https://example.com was saved, Bookmark markers named ReviewPoint were inserted, and a comment was saved with text. Cross-reference still has no eligible bookmark target in its dialog and remains NOT SURE after its retry. Next: resolve remaining Insert NOT SURE rows, then continue the PreseW tab retests.

Insert retest batch 5: Decorative Text applied Solid Accent to selected text and Drop Cap set the paragraph to Dropped; both are WORKS. Quick Parts > Field opened the field picker but needs a field and OK to finish; it remains NOT SURE. Next: choose a field, then continue the remaining Insert controls.

Insert retest batch 6: Quick Parts inserted a NUMPAGES field and is WORKS. The next unresolved Insert controls include Pictures, Icons, 3D Models, Cross-reference, Date & Time, Object, and Equation options. Continue those controls with actual choices and saved evidence.

Insert retest batch 7: Date & Time selected the ISO date format 2026-12-20 and inserted it in place of the selected word; WORKS. Available memory dropped below the 700 MB threshold, so pause two minutes before the next app launch. Remaining Insert NOT SURE controls include Pictures, Icons, 3D Models, Cross-reference, Object and Equation options.

Insert retest batch 8: Equation options inserted the Sides of a right triangle template (a^2+b^2=c^2), so it is WORKS. Object still produced no dialog or file change, and Pictures/Icons dialogs remain inaccessible on this automation path. Continue unresolved Insert controls, then proceed tab by tab through the remaining app work.

Insert retest batch 9: Cross-reference is WORKS. Created ReviewPoint, selected it in Reference type > Bookmark, and inserted a REF ReviewPoint field with a hyperlink. Outstanding Insert NOT SURE rows still need better setup or accessible dialogs: Pictures, Icons, 3D Models, and Object. Continue with these, then proceed through remaining PreseW tabs and apps.

Insert retest batch 10: typing the sample image path after clicking Pictures did not insert an image; the dialog still did not accept a file selection and the row remains NOT SURE. The control path appears to hand off to an inaccessible system picker. Next: test 3D Models with an actual picture selected and review Object after an explicit setup.

Insert retest batch 11: 3D Models remained grey with an inserted sample picture selected, so it still has no usable activation path. Object also showed no dialog or document change on two attempts. Pictures and Icons remain unresolved because their system picker interaction is inaccessible through the current automation tool.

Draw retest batch 1 found an invalid empty-document setup command, so those first cases are not evidence. Repeated with valid text setup: Pencil added a pencil stroke and Thickness changed the draw width from 1.5 to 3.5; both WORKS. Drawing Canvas added a canvas object with width/height properties; WORKS. Next: retry Select and Lasso with actual ink, then continue Draw NOT SURE controls.

Draw retest batch 2: Select works. After drawing ink, Select mode and a click on the stroke brought up the selected object frame and Shape Format. Lasso switched the Draw mode to lasso and performed a lasso gesture around ink, but selection could not be confirmed; keep NOT SURE. Next: retest remaining Draw controls (Color, Ink Replay) or move to Design after two attempts.

Draw retest batch 3: Color was tested after setting #E97132 and selecting a stroke, but the main Color button did not produce a separate confirmed change. Ink Replay opened its toolbar; the first attempt could not click Play because the pane’s controls were not yet available to automation. Keep both NOT SURE and retry Ink Replay after a delay.

Draw retest batch 4: Ink Replay is WORKS. Pressing it opened the replay pane with Pause visible during active playback and a one-stroke count. Lasso and the main Color button remain NOT SURE after repeated attempts; Ink to Math remains NOT BUILT. Next tab: Design NOT SURE retests.

Design retest batch 1: Set as Default is WORKS (the confirmation status said the current style/theme will be used for new documents); Page Color is WORKS (#E97132 produced an orange page); Page Borders is WORKS (Box added page border properties). Colors > Atelier produced no visible or document-state change and remains NOT SURE after a real choice. Effects remains NOT SURE after no effect/menu appeared. Next: test Effects with a selected shape, then continue Design.

Design retest batch 2: Effects remained without a menu or document change even with a shape selected; leave NOT SURE after repeated setup. Next tab: Layout NOT SURE retests.

Layout retest batch 1: Orientation WORKS (Landscape changed the section orientation and page dimensions) and Columns WORKS (column count changed from one to two). Text Direction, Margins and Size remain NOT SURE: the guessed direction label did not exist, while Normal margins and Letter were already active so showed no state change. Next retry these with non-default selections: Rotate 90°, Narrow margins and Legal paper.
Layout retest batch 2: Text Direction WORKS (Rotate all text 90 degrees changed textDirection to down), Margins WORKS (Narrow changed all margins from 72 to 36 points), and Size WORKS (Legal changed page height to 1008 points). Next Layout unresolved controls: Breaks, Hyphenation, Fit One Page, Indent Right, Spacing After, Position, Wrap Text, Bring Forward, Send Backward, and Align.
Layout retest batch 3: Breaks WORKS (Page break created a second page), Indent Right WORKS (indentRight changed to 36 points), and Spacing After WORKS (spaceAfter changed to 8 points). Hyphenation Automatic was already active, so there was no change. Page Setup set Top to 1.25 inches and persisted the 90-point margin, but the dialog committed on Enter before the script could press OK; retest with another value and explicit OK. Remaining Layout controls to retry: Hyphenation, Page Setup settings, Position, Wrap Text, Bring Forward, Send Backward, Align.
Layout retest batch 4: Page Setup settings WORKS (Top margin set to 1.5 inches and OK applied it), Position WORKS (Top left changed anchor/coordinates), and Wrap Text WORKS (Square changed the object wrap mode). Hyphenation None produced no change and stays NOT SURE after two choices. Bring Forward produced no change even with two objects selected; still NOT SURE. Next Layout controls: test Bring Forward with only the lower object selected, Send Backward with an overlapping pair, and Align with separated objects.
Layout retest batch 5: Send Backward WORKS (the selected overlapping object changed to behindText); Align WORKS (Align Left changed its horizontal anchor to margin). Bring Forward still produced no file change even with only the earlier object selected; it remains NOT SURE after repeated attempts. Next inspect remaining Layout controls and proceed to References.
References retest batch 1: Table of Contents WORKS (Automatic Table 1 inserted a TOC field), Add Text WORKS (Level 1 set the selected paragraph outline level), and Insert Endnote WORKS (an endnote marker/part was added and editing focus moved to it). Update Table needs a generated TOC with a changed heading and a retry using the correct duplicate control.
References retest batch 2: Update Table WORKS. After setting a paragraph to Level 1 and inserting Automatic Table 1, the update action produced TOC entries and page numbers. The References tab NOT SURE rows are now retested; next tab: continue the remaining PreseW NOT SURE list in tab order.
Review retest batch 1: Spelling & Grammar WORKS (sentnce was corrected to sentence), Read Aloud WORKS (playback reached Paused in the toolbar), and Check Accessibility WORKS (pane opened and reported no issues). Thesaurus did not expose a guests choice on this setup and remains NOT SURE. Translate was grey with selected text and remains NOT SURE after repeated attempts. Next Review controls: Language, Previous/Next comment, All Markup, Reviewing Pane.
Review retest batch 2: Language had no French (France) choice and remains NOT SURE after repeated attempts. Previous and Next comment controls were pressed with two real comments, but the selected-comment change was not distinguishable; keep NOT SURE after another better setup. All Markup opened the Display for Review menu with All Markup and No Markup choices; one actual choice is still needed. Reviewing Pane did not show a new pane with a comment present; remains NOT SURE after repeated attempts.
Review retest batch 3: Language WORKS (selected text lang changed to es-ES; dictionary installation is unavailable but language metadata saved). All Markup WORKS (after creating a tracked edit, choosing All Markup reported Markup: all). Previous and Next were again tested at the boundary and remained on the same comment; test with the opposite starting comment next. Reviewing Pane remains NOT SURE after repeated attempts.
Review retest batch 4: Hide Ink WORKS when tested with a real pen stroke; the view state changed hideInk from false to true. Previous/Next tracked-change controls did not expose a changed selection, Compare needs a real second document, and Block Authors remained grey; retain NOT SURE after repeated attempts. Next: test Compare with two saved document versions and continue Review unresolved rows.
Review retest batch 5: Compare now WORKS. Saved two document versions, selected them in Compare Documents, and the app reported Compared: 1 changes with a comparison result. Previous/Next tracked-change navigation still needs caret positioning; next retry from opposite document boundaries.
View retest: Vertical WORKS (singleColumn changed to true) and Side to Side WORKS (multiple pages appeared side by side with fit adjusted). Next tabs in PreseW order: Developer, then contextual tabs already partly covered.
Header & Footer retest: Header Position from Top and Footer Position from Bottom both WORKS; each button increased its stored position from 36 to 72 points. Pictures opened a local system picker that was inaccessible to the automation and remains NOT SURE after repeated attempts. Online Pictures remained grey. Next contextual tab: Table Design controls with unresolved outcomes.
Table Design retest: Banded Columns and Border Painter were retried with a table style and selected table data. The render changed as style state refreshed, but no saved table property or clear banded-column/border-paint change could be confirmed. Keep both NOT SURE after repeated attempts; move to remaining contextual table controls.
Table Layout retest batch 1: View Gridlines WORKS (view.tableGridlines changed from false to true) and Merge Cells WORKS (the selected row became one cell containing all values). Distribute Rows/Columns showed no measurable size change on equal-width/height cells; Table Row Height exposed unnamed data items but no concrete size choice yet. Next: inspect Table Row Height/Column Width with a varied table, then cell alignment with text.
Table Layout retest batch 2: Align Top Center and Align Top Right WORKS; the Potter cell text moved to each target position. Table Row Height and Table Column Width exposed unnamed items; no size change was confirmed. Align Top Left was pressed on an already top-left cell, so it still needs a changed starting alignment. Next: test the center and bottom alignment controls with content in a cell.
Table Layout retest batch 3: Align Center and Align Center Right worked with selected cell text; the render showed the text centered and right aligned. Align Bottom Center centered the text. Align Center Left and Align Bottom Left still lacked a visible vertical shift because the row was only one line high; leave NOT SURE after two attempts. Next: test the remaining alignment, sizing, repeat-header and tab-selector controls.
Table Layout retest batch 4: Align Bottom Right WORKS with cell text moved to the right edge, and the tab selector changed from Left Tab to Center Tab. Table Row Height/Column Width remained unclear after choosing their unnamed items; Repeat Header Rows could not be confirmed on a one-page table; Align Top Left remained at its default position. These controls stay NOT SURE after repeated attempts. Next: use a multi-page table for Repeat Header Rows, then finish remaining contextual tab retests.
Table Layout retest batch 5: Repeat Header Rows was retried with a multi-page 80-row table and still showed no saved repeat-header setting; leave NOT SURE after multiple attempts. All current Table Layout NOT SURE items have had at least two setups. Next tab: Chart Design.
Chart Design retest batch 1: Chart Title WORKS (Above Chart inserted a title), Legend WORKS (position changed from bottom to right), and Data Labels WORKS (dataLabels changed false to true and values appeared). Format Axis opened its axis-choice menu; Format Series opened a settings dialog and still need an actual choice. Next batch: choose Value Axis, set a series width, then test Data Labels options, Quick Layout and Edit Data.
Chart Design retest batch 2: Format Series WORKS; checking No fill and pressing OK changed the series noFill setting to true. Format Axis has a Value Axis dialog, Data Labels options offers None/Show, Quick Layout offers preset layouts, and Edit Data exposes editable category/value cells. Next: choose a minimum axis value, Show labels, a layout, and edit a value.

Chart Design is complete: all live controls have a saved result. Format Axis, label options, Quick Layout, Edit Data, Select Data, style, chart type, height and width changed chart data or settings. Switch Row/Column and Refresh Data opened the data editor but did not show their named action after two attempts; the three chart handle controls still showed no saved change after two attempts. Next tab: Format (chart).

Format (chart) retest batch 3: Chart Elements added a title, Format Selection enabled series labels, and Shape Fill/Outline changed the chart series. Draw Text Box inserted a default text box but the test drag failed; Reset to Match Style had no visible result in two setups. Next: finish Alt Text, Rotate and remaining Format (chart) controls; continue batches of five.

Format (chart) retest batch 4: Shape Height and Shape Width changed chart dimensions. Rotate changed the saved rotation to 90 degrees. Alt Text opened a description pane and accepted text but did not show a saved document value. Group, Bring Forward and Send Backward were not found because the selected shapes switched to a different contextual tab; rerun those with the correct live tab before judging. Next: remaining Format (chart) controls, then SmartArt Design.

Format (chart) remains in progress. A total of 20 controls have been retested in this run; confirmed changes include Chart Elements, Format Selection, Shape Fill, Shape Outline, Text Fill, Text Outline, Selection Pane, Shape Height, Shape Width and Rotate. Still to retry with a better setup or resolve: Reset to Match Style, Draw Text Box, Edit Shape, Change Shape, Shape Effects, Format Object, Size and Position, Format Text Effects, Text Effects, Bring Forward, Group, and Alt Text. Next steps are to test these in batches of five using the correct live contextual tab, then continue to SmartArt Design.

Format (chart) is complete. Working actions now include chart elements and formatting, shape fill/outline, title text fill/outline, sizing, rotation, Alt Text, grouping, and Bring Forward. Draw Text Box replaced the selected chart with a default text box in three attempts, so it is WRONG. Reset to Match Style and several format pane/effect controls remain NOT SURE after repeated attempts. Next tab: SmartArt Design.

SmartArt Design retest batches 1–3: Promote WORKS after demoting an item first. Move After WORKS after selecting the second item in the SmartArt text pane. Basic List remains NOT SURE because the page showed no graphic before the test action, so it did not prove a layout change. SmartArtStylesGallery remains NOT SURE: colors changed to colorful, but the style choice was not exposed. All SmartArt Design rows are present; next continue with the next PreseW ribbon tab, Equation (already mostly checked), then Outlining and the remaining apps.

Equation retest: the corrected LaTeX entry in an empty equation WORKS (\\frac{1}{2}  saved as a fraction run). Text and Normal Text still cannot be judged: the equation appears in the paragraph, but no equation text-style value changed. Next tab: Outlining, then PrezoP.

Home Format remains NOT SURE: selecting the target word after pressing Format did not show a change. Insert retests: Pictures WORKS after choosing the sample PNG in the app file browser; Quick Parts WORKS after inserting PAGE; Icons is WRONG because it reported that online video is not in the app; 3D Models was grey with and without a selection and is NOT BUILT; Object showed nothing after two presses. Next PreseW unresolved tab group: Draw and Design, then continue in ribbon order.

Draw/Design/Layout retest batches: Color WORKS; #E97132 was stored and the new stroke was orange. Lasso did not select the drawn stroke after two closed-path attempts (NOTHING). Effects did nothing with text and shape setups (NOTHING). Theme Colors had no effect after three palette choices (NOTHING). Hyphenation remains NOT SURE: Manual said complete and None showed no saved value. Next continue the remaining unresolved PreseW controls in ribbon order.

Results headings are now split into Review, View, Developer, Help, Header & Footer and Table Design, as required. Totals still match all 550 PreseW table rows. Next unresolved areas by ribbon order: Home Format, Layout Hyphenation, Review, then contextual tabs; keep testing in batches of five.

Review retest batches 1–2: Previous and Next comment navigation WORKS after adding comments on two separate words; the caret moved between the comment anchors. Translate and Block Authors stayed grey with selected text and are NOT BUILT. Reviewing Pane did not appear after two presses and is NOTHING. Thesaurus remains NOT SURE after no synonym pane appeared. Tracked-change navigation still needs a clearer selected-change indicator. Next continue Review uncertainty, then Developer and Help.

Picture Format repair retest batches 1–2: Alt Text, Rotate, Shape Height, Shape Width, Selection Pane, Position, Wrap Text, Align and Bring Forward were tested with pictures in the Picture Format tab and recorded with their own screenshot paths. The picture Color row was restored to the prior Sepia test. I am correcting other cross-tab rows by section before more retests.

Shape Format retest batch 1: Shape Fill and Shape Outline WORKS with explicit colors, Quick Styles WORKS with Intense, and Format Object opens a real pane with fill/line/layout controls. Shape Effects opened a Shadow submenu but needs one actual offset choice. These updates are scoped to the Shape Format section; continue with Text Fill/Outline, Alt Text, and object positioning in this tab.

Shape Format retest batch 2: Shape Effects WORKS after choosing Shadow > Offset: Bottom Right. Format Object WORKS after opening its pane and changing outline width to 3 points. Text Fill visibly changed text to orange. Text Outline changed the text to bold blue, but a separate outline edge was not clear and remains NOT SURE. Text Effects still needs a shadow offset choice. These Shape Format row edits are tab-scoped.

Shape Format retest batch 3: Size and Position WORKS after height changed from 72 to 3 points; Alt Text WORKS when marking the shape decorative; Text Effects WORKS with a visible bottom-right shadow. Draw Text Box changed the existing rectangle into a text box rather than adding a separate one, so it is WRONG. Styles now exposes eight named choices and needs a choice. I also restored the Outlining Promote row, which a repeated button name had overwritten.

Shape Format retest batch 4: Styles WORKS after choosing Solid Accent; the text changed visibly. Shape Height and Shape Width changed to 288 and 360 points. Wrap Text changed from inFrontOfText to square. Position showed named corner/edge options and changed the anchor, but no specific named position was chosen, so it remains NOT SURE.

Shape Format retest batch 5: Align Left changed the selected object's horizontal anchor from column to margin. Send Backward changed wrap from inFrontOfText to behindText. Bring Forward showed no saved layer change and remains NOT SURE; Rotate opened its choices but still needs one explicit choice. Group confirmed both shapes inside one group. Next: finish Rotate, then continue unresolved PreseW buttons in ribbon order.
