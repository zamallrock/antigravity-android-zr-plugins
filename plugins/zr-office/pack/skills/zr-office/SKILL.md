---
name: zr-office
description: Complete native Rust ARM64 Microsoft Office Suite for Android (Word .docx, Excel .xlsx, PowerPoint .pptx, PDF 1.4). Use whenever the user wants to create, read, edit, format, normalize, or audit academic theses/monographs (APA 7, IEEE, Vancouver), teacher exams/rubrics/gradebooks, corporate reports/CVs/budgets, or institutional PowerPoint decks offline on Android.
---

# ZR Office (Native Rust ARM64)

Native Bionic ARM64 Rust MCP server (`zr-office`) and CLI (`zr-office`) for creating, reading, formatting, normalizing, and auditing **Word (`.docx`), Excel (`.xlsx`), PowerPoint (`.pptx`), and PDF (`.pdf`)** files completely offline on Antigravity ZR for Android with zero Python or LibreOffice dependencies.

## Available MCP Tools (12)

| Tool | Purpose |
| :--- | :--- |
| `office_status` | Verify engine health, architecture, supported formats, and optional Chromium preview. |
| `office_list_templates` | Inspect built-in profiles: `apa7`, `apa7_a4`, `ieee`, `vancouver`, `docente`, `corporativo`. |
| `docx_create` | Build a complete `.docx` from structured JSON (cover, TOC, headings, inline `**bold**`/`*italic*`, lists, APA 7 format tables, embedded PNG/JPEG figures with `keepNext` + `Note.`, hanging-indent references, header/page numbers). |
| `docx_read` | Extract paragraphs, styles, tables, word count, and embedded media from any `.docx`. |
| `docx_audit` | Audit any `.docx` against a target profile (Letter/A4, margins `2.54 cm`, font/size uniformity, line spacing, sequential `Table`/`Figure`, `keepNext`/`cantSplit`/`tblHeader`, dark AI fills, empty spacer blocks, `updateFields` popup). Returns `0-100` score and exact issues. |
| `docx_normalize` | Auto-repair an existing `.docx` to match a profile (`apa7`, `apa7_a4`, `docente`, `corporativo`) and immediately re-audit it. |
| `xlsx_create` | Build multi-sheet `.xlsx` workbooks with live Excel formulas (`=SUM`, `=AVERAGE`, `=IF`), currency/decimal/percent number formats, freeze header panes, auto-filters, bold total rows, and auto-fit column widths. |
| `xlsx_read` | Inspect sheets, resolved shared strings, numeric cells, and raw formulas from any `.xlsx`. |
| `pptx_create` | Build clean 16:9 `.pptx` decks with 4 non-AI themes (`academico_verde`, `clasico_blanco`, `ejecutivo_azul`, `docente_claro`), pure-white APA tables, bullets, and aspect-ratio-fitted images. |
| `pptx_edit_template` | Surgically edit an existing institutional `.pptx` template preserving 100% of masters, crests, backgrounds, and untouched slides (text replacement + APA table/image injection). |
| `pptx_read_audit` | Inspect and audit any `.pptx` (slide count, text previews, media, tables, empty slides, leftover `CC BY-NC` watermarks). |
| `pdf_export` | Export structured blocks or an existing `.docx` directly to standalone PDF 1.4 in pure Rust plus optional print-ready HTML preview. |

## Standard Workflows

### 1. Creating an Academic, Teacher, or Corporate Word Document
1. Pick the matching profile via `office_list_templates`:
   - Students / Theses / Essays: `apa7` (Letter) or `apa7_a4` (A4), `ieee`, `vancouver`
   - Teachers / Professors: `docente` (exams, rubrics, syllabi, guides)
   - Professionals: `corporativo` (executive reports, formal letters, 1-page CVs)
2. Call `docx_create` with `cover`, `include_toc`, and ordered `blocks` (`heading`, `paragraph`, `bullets`, `numbered_list`, `table`, `figure`, `references`).
3. Always run `docx_audit` right after creation and verify `passed: true` (`score: 100`).
4. Optionally call `pdf_export` with `source_docx` to deliver a ready-to-share PDF alongside the editable `.docx`.

### 2. Auditing & Fixing a Messy Word Document from Mobile
1. Run `docx_audit` on the user's `.docx` with their required profile (`apa7`, `apa7_a4`, etc.).
2. Report exact findings (wrong paper size, margins, mixed fonts like `Calibri` inside `Times New Roman`, missing `cantSplit`/`keepNext`, dark AI table fills).
3. Run `docx_normalize` saving to a new output path (never overwrite the user's original file unless explicitly asked!) and verify the post-audit score.

### 3. Building Formula-Driven Excel Spreadsheets
- Pass live Excel formulas starting with `=` (e.g. `"=SUM(D2:D15)"`, `"=AVERAGE(B2:E2)"`, `"=IF(F2>=60,\"Pass\",\"Fail\")"`).
- Set `col_formats` (`text`, `number`, `decimal`, `currency`, `percent`), `freeze_header: true`, and `bold_last_row: true` for totals.
- Read `references/excel-formulas-and-models.md` for teacher gradebook and business budget patterns.

### 4. Editing Institutional PowerPoint Templates Without Breaking Branding
- Whenever the user supplies an existing `.pptx` (university thesis defense or company template), **ALWAYS use `pptx_edit_template`** instead of recreating from scratch.
- First call `pptx_read_audit` to inspect slide indices and exact text, then apply targeted `replacements`, `inject_tables` (`apa_white: true`), and `inject_images` strictly inside safe content coordinates clear of crests/stripes.
- Read `references/pptx-templates-and-audit.md` for safe bounding boxes and non-AI presentation standards.

## References
- [APA 7 & Academic Templates](references/apa7-and-academic-templates.md)
- [Excel Formulas & Models](references/excel-formulas-and-models.md)
- [PowerPoint Templates & Audit](references/pptx-templates-and-audit.md)
