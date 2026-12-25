# PreciX changes from storytold/gridcraft

One line per listed pull request.

- #2798 Excel-like default chart style: skipped. Conflicts in the chart insert code.
- #2236 Change Chart Type from the right-click menu: skipped. Conflicts in the grid and the interface text.
- #2237 Move Chart dialog: skipped. Conflicts in the interface text and the chart notes.
- #3700 Each series' own data labels: skipped. Conflicts in the workbook tests.
- #5174 PivotTable style shows on open: added.
- #5169 Refresh keeps a custom PivotTable style: already in this branch, so the merge added nothing further.
- #698 Drag and reorder PivotTable fields: added.
- #4818 Refresh on the PivotTable right-click menu: skipped. Conflicts in the PivotTable pane.

## 2026-12-25: own wording, names and colours

Asked for by the owner, so nothing in the app reads or looks like it was taken from Microsoft. Every button stays where it was; command ids and saved file formats are unchanged.

- Messages: protected sheet, Flash Fill, sorting merged cells, inserting cells, resizing a table and moving a PivotTable field are written in our own words.
- Names: Decorative Text and WordArt labels are now Text Art; Office Clipboard is now Clipboard Pane; Office Scripts is now Cloud Scripts.
- Colours: new green for the app, and a new default theme palette for new workbooks.
- The note for AI agents no longer calls the app a clone.
