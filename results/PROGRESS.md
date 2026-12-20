# Progress

Status: not finished. PreseW Table Layout is complete. PreseW Picture Format is complete for this pass: 33 live controls have result rows. Next: Shape Format; 5 Shape Format buttons have initial results.

Memory check before the Picture Format run returned 673 MB. After two two-minute waits it returned 657 MB and then 587 MB. This is below the 700 MB start threshold in PROMPT.md section 9, so I stopped before pressing any Picture Format button. The Picture Format inventory was saved to `roots/lists/presew-picture-format-inventory.ps1`; no Picture Format results were recorded.

Started again 20 Dec 2026, 9:30 AM. Free memory later rose above 700 MB. Read `PROMPT.md`, `tools/lib.ps1`, `tools/press-presew.ps1` and the PreseW example before use. Ran the live Picture Format inventory. Tested Corrections (Sharpen), Color (Sepia), Transparency (50%), Artistic Effects (menu opened; Blur choice not found), Picture Effects (Shadow menu), Compress Pictures, Change Picture (error: path or data required), Reset Picture, Alt Text, Position, Wrap Text, Rotate, Icon Color, Change, Reset, Styles and Border. Saved rows and screenshots throughout the tab. Finished all 33 live Picture Format controls, including the disabled grouping controls with one picture selected.

## Handover

- Continue with PreseW Shape Format, then Chart Design, Format (chart), SmartArt Design, Equation and Outlining. After those, do the PreseW NOT SURE retests and specified disagreement retests from section 9.
- Then PrezoP: begin with “Not pressed yet” and retest NOT SURE buttons using real choices.
- Then PreciX: begin with buttons missing from the two Claude lists.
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
