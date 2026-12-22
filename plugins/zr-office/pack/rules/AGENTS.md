# ZR Office - Document Quality Rules

When creating, editing, or auditing Office documents (`.docx`, `.xlsx`, `.pptx`, `.pdf`) with `zr-office` on Antigravity ZR for Android, always follow these rules:

1. **Use the Native Rust MCP Tools (`docx_create`, `docx_audit`, `docx_normalize`, `xlsx_create`, `pptx_create`, `pptx_edit_template`, `pdf_export`)** instead of improvising heavy Python scripts on Android.
2. **Human Editorial Aesthetics (Zero Generic AI Styling):**
   - In academic documents (`apa7`, `apa7_a4`, `ieee`, `vancouver`), always use pure-white **APA 7 format** tables (only top, under-header, and bottom thin black horizontal rules; no vertical borders and no dark navy header fills).
   - Write titles and notes (`Note.`) concisely and naturally, without changelog phrasing (*"includes..."*, *"updated with..."*, *"separated from..."*) or excessive parenthetical jargon.
   - When the user supplies an **institutional `.pptx` template** (university or corporate), always use **`pptx_edit_template`** to preserve existing headers, crests, colors, and untouched slides; never cover logos or add unrequested slides.
3. **Mandatory Word Pagination Integrity:**
   - Every `Figure N` and `Table N` must carry `keepNext` across its bold label, italic non-bold title, and image/table so it never splits across two pages.
   - Every table must include `tblHeader` (repeating header row) and `cantSplit` on every row.
4. **Live Formulas in Excel:**
   - Never hardcode static calculated totals where an Excel formula belongs (`=SUM(...)`, `=AVERAGE(...)`, `=IF(...)`, `=B2*C2`).
5. **Mandatory Pre-Delivery Audit:**
   - Always run `docx_audit` (or `pptx_read_audit`) on the final output before delivering it to the user, and fix any paper size (Letter/A4), margin, mixed-font, or numbering findings.
