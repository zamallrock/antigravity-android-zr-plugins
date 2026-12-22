# ZR Office (`v1.0.1-zr`) - Native Rust ARM64 Document Suite

Native **Android ARM64 Bionic** MCP Server & CLI engineered in **100% pure Rust** (zero Python, zero LibreOffice, zero C-FFI dependencies) to create, read, format, normalize, and audit the complete Microsoft Office suite directly on Android:

- **Word (`.docx`)**: Full creation with 6 built-in profiles (**APA 7 Letter (`apa7`)**, **APA 7 A4 (`apa7_a4`)**, **IEEE (`ieee`)**, **Vancouver (`vancouver`)**, **Teacher (`docente`)**, **Corporate (`corporativo`)**), cover pages, automatic TOC fields, headings, inline `**bold**`/`*italic*`, real Word lists, pure-white **APA 7 format** tables (`tblHeader` + `cantSplit`), embedded PNG/JPEG figures locked with `keepNext` + *`Note.`*, hanging-indent references, plus full **typographic QA auditing (`docx_audit`)** and **automated repair (`docx_normalize`)**.
- **Excel (`.xlsx`)**: Multi-sheet workbooks with real Excel formulas (`=SUM`, `=AVERAGE`, `=IF`, arithmetic), currency/decimal/percent number formatting, frozen header panes, auto-filters, bold total rows, auto-fit column widths, and workbook reading.
- **PowerPoint (`.pptx`)**: Clean 16:9 deck creation (4 editorial themes + pure-white APA tables + aspect-fit images), **surgical institutional template editing (`pptx_edit_template`)** that preserves 100% of university/corporate banners and logos, and deck auditing (`pptx_read_audit`).
- **PDF 1.4 (`pdf_export`)**: Zero-dependency pure-Rust PDF generator with WinAnsi typography, Letter/A4 margins, APA horizontal-rule tables, page numbers, and optional print-ready HTML preview.

## 12 Native Rust MCP Tools

`office_status` · `office_list_templates` · `docx_create` · `docx_read` · `docx_audit` · `docx_normalize` · `xlsx_create` · `xlsx_read` · `pptx_create` · `pptx_edit_template` · `pptx_read_audit` · `pdf_export`

## CLI Usage on Android

```sh
zr-office status
zr-office templates
zr-office audit-docx thesis.docx apa7
zr-office read-docx report.docx
zr-office read-xlsx budget.xlsx
zr-office audit-pptx defense.pptx
```

Built for **Antigravity ZR for Android** and compatible via MCP stdio (both `Content-Length` and NDJSON framing) on Android ARM64.
