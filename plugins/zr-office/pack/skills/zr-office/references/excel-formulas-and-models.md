# Excel Formulas & Spreadsheet Models Reference

## Live Formula Rules (`xlsx_create`)
- Any cell string starting with `=` is written as a genuine OOXML `<f>` formula evaluated by Excel, WPS, Google Sheets, and LibreOffice.
- Always use English standard OOXML function names inside `<f>` (Excel automatically displays them in the user's locale  -  e.g. `SUM` renders as `SUMA`, `AVERAGE` as `PROMEDIO`, `IF` as `SI`).

## Ready-to-Use Patterns

### 1. Teacher Gradebook (`Registro de Notas`)
- Columns: `Estudiante | Parcial 1 | Parcial 2 | Final | Promedio | Estado`
- `col_formats`: `["text", "decimal", "decimal", "decimal", "decimal", "text"]`
- Row formulas (for row `2`):
  - Promedio (`E2`): `"=AVERAGE(B2:D2)"`
  - Estado (`F2`): `"=IF(E2>=51,\"Aprobado\",\"Reprobado\")"`
- Summary bottom row (`bold_last_row: true`): `"=AVERAGE(E2:E30)"`

### 2. Project Budget / Invoice (`Presupuesto`)
- Columns: `Detalle | Cantidad | Costo Unitario | Subtotal`
- `col_formats`: `["text", "number", "currency", "currency"]`
- Row subtotal (`D2`): `"=B2*C2"`
- Total row (`bold_last_row: true`): `"=SUM(D2:D10)"`
- Enable `freeze_header: true` and `auto_filter: true` on large inventories or registries.
