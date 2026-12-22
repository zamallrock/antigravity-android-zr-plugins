use crate::docx_engine::{attr_val, local_name, xml_esc};
use quick_xml::events::Event;
use quick_xml::reader::Reader;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Debug, Deserialize)]
pub struct XlsxSheetSpec {
    pub name: String,
    pub headers: Option<Vec<String>>,
    #[serde(default)]
    pub rows: Vec<Vec<Value>>,
    #[serde(default = "default_true")]
    pub freeze_header: bool,
    #[serde(default)]
    pub auto_filter: bool,
    #[serde(default)]
    pub bold_last_row: bool,
    /// Optional per-column number format: "text", "number", "decimal", "currency", "percent"
    #[serde(default)]
    pub col_formats: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct XlsxCreateSpec {
    pub output_path: String,
    /// "clean" (light header) or "apa7" (white + thin black horizontal rules)
    #[serde(default = "default_style")]
    pub style: String,
    pub sheets: Vec<XlsxSheetSpec>,
}

fn default_true() -> bool {
    true
}
fn default_style() -> String {
    "clean".to_string()
}

fn col_letter(idx: usize) -> String {
    let mut n = idx + 1;
    let mut s = String::new();
    while n > 0 {
        let rem = (n - 1) % 26;
        s.insert(0, (b'A' + rem as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

/// Build a schema-valid Microsoft Excel (.xlsx) workbook with real formulas, styles, freeze panes, and auto-fit widths.
pub fn create_xlsx(spec: &XlsxCreateSpec) -> Result<Value, String> {
    if spec.sheets.is_empty() {
        return Err("Se requiere al menos una hoja en 'sheets'.".to_string());
    }

    let mut shared_strings: Vec<String> = Vec::new();
    let mut ss_index: HashMap<String, usize> = HashMap::new();
    let mut intern_str = |s: &str| -> usize {
        if let Some(&idx) = ss_index.get(s) {
            idx
        } else {
            let idx = shared_strings.len();
            shared_strings.push(s.to_string());
            ss_index.insert(s.to_string(), idx);
            idx
        }
    };

    let is_apa = spec.style.eq_ignore_ascii_case("apa7");
    let mut sheet_xmls: Vec<(String, String, usize, usize)> = Vec::new();
    let mut total_formulas = 0usize;

    for (si, sh) in spec.sheets.iter().enumerate() {
        let safe_name: String = sh
            .name
            .chars()
            .filter(|c| !matches!(c, '\\' | '/' | '?' | '*' | '[' | ']' | ':'))
            .take(31)
            .collect();
        let sheet_name = if safe_name.is_empty() {
            format!("Hoja{}", si + 1)
        } else {
            safe_name
        };

        let mut max_cols = sh.headers.as_ref().map(|h| h.len()).unwrap_or(0);
        for r in &sh.rows {
            if r.len() > max_cols {
                max_cols = r.len();
            }
        }
        max_cols = max_cols.max(1);
        let mut col_widths = vec![12usize; max_cols];

        let mut rows_xml = String::new();
        let mut cur_row = 1usize;

        // Header row (style index 1 = header)
        if let Some(hdrs) = &sh.headers {
            rows_xml.push_str(&format!("<row r=\"{}\" ht=\"22\" customHeight=\"1\">", cur_row));
            for (ci, h) in hdrs.iter().enumerate() {
                let cell_ref = format!("{}{}", col_letter(ci), cur_row);
                let sid = intern_str(h);
                col_widths[ci] = col_widths[ci].max(h.chars().count() + 4);
                rows_xml.push_str(&format!(
                    "<c r=\"{}\" s=\"1\" t=\"s\"><v>{}</v></c>",
                    cell_ref, sid
                ));
            }
            rows_xml.push_str("</row>");
            cur_row += 1;
        }

        // Data rows
        let data_len = sh.rows.len();
        for (ri, r) in sh.rows.iter().enumerate() {
            let is_total = sh.bold_last_row && ri + 1 == data_len;
            rows_xml.push_str(&format!("<row r=\"{}\">", cur_row));
            for (ci, cell) in r.iter().enumerate() {
                let cell_ref = format!("{}{}", col_letter(ci), cur_row);
                let fmt = sh.col_formats.get(ci).map(|s| s.as_str()).unwrap_or("");
                let base_style = if is_total {
                    match fmt {
                        "currency" => 7,
                        "percent" => 8,
                        "decimal" => 6,
                        _ => 2,
                    }
                } else {
                    match fmt {
                        "currency" => 4,
                        "percent" => 5,
                        "decimal" => 3,
                        _ => 0,
                    }
                };

                match cell {
                    Value::Number(n) => {
                        let s = n.to_string();
                        col_widths[ci] = col_widths[ci].max(s.len() + 4);
                        rows_xml.push_str(&format!("<c r=\"{}\" s=\"{}\"><v>{}</v></c>", cell_ref, base_style, s));
                    }
                    Value::String(s) if s.starts_with('=') => {
                        total_formulas += 1;
                        let expr = &s[1..];
                        col_widths[ci] = col_widths[ci].max(14);
                        rows_xml.push_str(&format!(
                            "<c r=\"{}\" s=\"{}\"><f>{}</f></c>",
                            cell_ref,
                            base_style,
                            xml_esc(expr)
                        ));
                    }
                    Value::String(s) => {
                        let sid = intern_str(s);
                        col_widths[ci] = col_widths[ci].max(s.chars().count().min(48) + 3);
                        rows_xml.push_str(&format!(
                            "<c r=\"{}\" s=\"{}\" t=\"s\"><v>{}</v></c>",
                            cell_ref, base_style, sid
                        ));
                    }
                    Value::Bool(b) => {
                        rows_xml.push_str(&format!(
                            "<c r=\"{}\" s=\"{}\" t=\"b\"><v>{}</v></c>",
                            cell_ref,
                            base_style,
                            if *b { 1 } else { 0 }
                        ));
                    }
                    Value::Null => {
                        rows_xml.push_str(&format!("<c r=\"{}\" s=\"{}\"/>", cell_ref, base_style));
                    }
                    other => {
                        let s = other.to_string();
                        let sid = intern_str(&s);
                        rows_xml.push_str(&format!(
                            "<c r=\"{}\" s=\"{}\" t=\"s\"><v>{}</v></c>",
                            cell_ref, base_style, sid
                        ));
                    }
                }
            }
            rows_xml.push_str("</row>");
            cur_row += 1;
        }

        let last_row = (cur_row - 1).max(1);
        let cols_xml: String = col_widths
            .iter()
            .enumerate()
            .map(|(i, w)| {
                format!(
                    "<col min=\"{}\" max=\"{}\" width=\"{}\" customWidth=\"1\"/>",
                    i + 1,
                    i + 1,
                    (*w).clamp(10, 52)
                )
            })
            .collect();

        let views_xml = if sh.freeze_header && sh.headers.is_some() {
            "<sheetViews><sheetView workbookViewId=\"0\"><pane ySplit=\"1\" topLeftCell=\"A2\" activePane=\"bottomLeft\" state=\"frozen\"/></sheetView></sheetViews>"
        } else {
            "<sheetViews><sheetView workbookViewId=\"0\"/></sheetViews>"
        };

        let filter_xml = if sh.auto_filter && sh.headers.is_some() {
            format!("<autoFilter ref=\"A1:{}{}\"/>", col_letter(max_cols - 1), last_row)
        } else {
            String::new()
        };

        let ws_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
            <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
            <dimension ref=\"A1:{last_col}{last_row}\"/>\
            {views}\
            <cols>{cols}</cols>\
            <sheetData>{rows}</sheetData>\
            {filter}\
            </worksheet>",
            last_col = col_letter(max_cols - 1),
            last_row = last_row,
            views = views_xml,
            cols = cols_xml,
            rows = rows_xml,
            filter = filter_xml
        );

        sheet_xmls.push((sheet_name, ws_xml, last_row, max_cols));
    }

    // Build sharedStrings.xml
    let mut ss_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <sst xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" count=\"{}\" uniqueCount=\"{}\">",
        shared_strings.len(),
        shared_strings.len()
    );
    for s in &shared_strings {
        ss_xml.push_str(&format!("<si><t xml:space=\"preserve\">{}</t></si>", xml_esc(s)));
    }
    ss_xml.push_str("</sst>");

    // Build workbook.xml, rels, and Content_Types
    let mut wb_sheets = String::new();
    let mut wb_rels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rIdStyles\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\
        <Relationship Id=\"rIdSharedStrings\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings\" Target=\"sharedStrings.xml\"/>",
    );
    let mut ct_overrides = String::from(
        "<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
        <Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/>\
        <Override PartName=\"/xl/sharedStrings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml\"/>",
    );

    for (idx, (sname, _, _, _)) in sheet_xmls.iter().enumerate() {
        let n = idx + 1;
        wb_sheets.push_str(&format!(
            "<sheet name=\"{}\" sheetId=\"{}\" r:id=\"rId{}\"/>",
            xml_esc(sname),
            n,
            n
        ));
        wb_rels.push_str(&format!(
            "<Relationship Id=\"rId{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet{}.xml\"/>",
            n, n
        ));
        ct_overrides.push_str(&format!(
            "<Override PartName=\"/xl/worksheets/sheet{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>",
            n
        ));
    }
    wb_rels.push_str("</Relationships>");

    let workbook_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
        <sheets>{}</sheets></workbook>",
        wb_sheets
    );

    let content_types = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        {}</Types>",
        ct_overrides
    );

    let styles_xml = build_xlsx_styles_xml(is_apa);

    let out_p = Path::new(&spec.output_path);
    if let Some(parent) = out_p.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let f = File::create(out_p).map_err(|e| format!("No se pudo crear {:?}: {}", out_p, e))?;
    let mut zw = ZipWriter::new(f);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let mut put = |name: &str, data: &[u8]| -> Result<(), String> {
        zw.start_file(name, opts).map_err(|e| e.to_string())?;
        zw.write_all(data).map_err(|e| e.to_string())
    };
    put("[Content_Types].xml", content_types.as_bytes())?;
    put("_rels/.rels", XLSX_ROOT_RELS.as_bytes())?;
    put("xl/workbook.xml", workbook_xml.as_bytes())?;
    put("xl/_rels/workbook.xml.rels", wb_rels.as_bytes())?;
    put("xl/styles.xml", styles_xml.as_bytes())?;
    put("xl/sharedStrings.xml", ss_xml.as_bytes())?;
    for (idx, (_, ws_xml, _, _)) in sheet_xmls.iter().enumerate() {
        put(&format!("xl/worksheets/sheet{}.xml", idx + 1), ws_xml.as_bytes())?;
    }
    zw.finish().map_err(|e| e.to_string())?;

    let fsize = fs::metadata(out_p).map(|m| m.len()).unwrap_or(0);
    let sheets_summary: Vec<Value> = sheet_xmls
        .iter()
        .map(|(nm, _, r, c)| json!({"name": nm, "rows": r, "cols": c}))
        .collect();

    Ok(json!({
        "ok": true,
        "output_path": spec.output_path,
        "bytes": fsize,
        "style": spec.style,
        "sheet_count": sheets_summary.len(),
        "formula_count": total_formulas,
        "sheets": sheets_summary
    }))
}

const XLSX_ROOT_RELS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
</Relationships>";

fn build_xlsx_styles_xml(is_apa: bool) -> String {
    let font_name = if is_apa { "Times New Roman" } else { "Calibri" };
    let hdr_fill = if is_apa {
        "<fill><patternFill patternType=\"none\"/></fill>"
    } else {
        "<fill><patternFill patternType=\"solid\"><fgColor rgb=\"FFEBF1F6\"/><bgColor indexed=\"64\"/></patternFill></fill>"
    };
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
        <numFmts count=\"3\">\
          <numFmt numFmtId=\"164\" formatCode=\"#,##0.00\"/>\
          <numFmt numFmtId=\"165\" formatCode=\"#,##0.00 &quot;Bs&quot;\"/>\
          <numFmt numFmtId=\"166\" formatCode=\"0.0%\"/>\
        </numFmts>\
        <fonts count=\"2\">\
          <font><sz val=\"11\"/><name val=\"{f}\"/><color rgb=\"FF000000\"/></font>\
          <font><b/><sz val=\"11\"/><name val=\"{f}\"/><color rgb=\"FF000000\"/></font>\
        </fonts>\
        <fills count=\"3\">\
          <fill><patternFill patternType=\"none\"/></fill>\
          <fill><patternFill patternType=\"gray125\"/></fill>\
          {hf}\
        </fills>\
        <borders count=\"3\">\
          <border><left/><right/><top/><bottom/><diagonal/></border>\
          <border><left/><right/><top style=\"thin\"><color rgb=\"FF000000\"/></top><bottom style=\"thin\"><color rgb=\"FF000000\"/></bottom><diagonal/></border>\
          <border><left/><right/><top style=\"thin\"><color rgb=\"FF000000\"/></top><bottom style=\"double\"><color rgb=\"FF000000\"/></bottom><diagonal/></border>\
        </borders>\
        <cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
        <cellXfs count=\"9\">\
          <xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/>\
          <xf numFmtId=\"0\" fontId=\"1\" fillId=\"2\" borderId=\"1\" xfId=\"0\" applyFont=\"1\" applyFill=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment horizontal=\"center\" vertical=\"center\"/></xf>\
          <xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"2\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\"/>\
          <xf numFmtId=\"164\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>\
          <xf numFmtId=\"165\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>\
          <xf numFmtId=\"166\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/>\
          <xf numFmtId=\"164\" fontId=\"1\" fillId=\"0\" borderId=\"2\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyNumberFormat=\"1\"/>\
          <xf numFmtId=\"165\" fontId=\"1\" fillId=\"0\" borderId=\"2\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyNumberFormat=\"1\"/>\
          <xf numFmtId=\"166\" fontId=\"1\" fillId=\"0\" borderId=\"2\" xfId=\"0\" applyFont=\"1\" applyBorder=\"1\" applyNumberFormat=\"1\"/>\
        </cellXfs>\
        </styleSheet>",
        f = font_name,
        hf = hdr_fill
    )
}

/// Read an existing .xlsx workbook (sheets, resolved sharedStrings, cell values, and raw formulas).
pub fn read_xlsx(path_str: &str, max_rows_per_sheet: usize) -> Result<Value, String> {
    let f = File::open(path_str).map_err(|e| format!("No se pudo abrir {:?}: {}", path_str, e))?;
    let mut za = ZipArchive::new(f).map_err(|e| format!("XLSX/ZIP inválido: {}", e))?;

    // 1. Parse sharedStrings.xml if present
    let mut sst: Vec<String> = Vec::new();
    if let Ok(mut ssf) = za.by_name("xl/sharedStrings.xml") {
        let mut s = String::new();
        if ssf.read_to_string(&mut s).is_ok() {
            let mut rdr = Reader::from_str(&s);
            let mut in_si = false;
            let mut in_t = false;
            let mut cur = String::new();
            loop {
                match rdr.read_event() {
                    Ok(Event::Start(e)) => {
                        let ln = local_name(e.name().as_ref());
                        if ln == "si" {
                            in_si = true;
                            cur.clear();
                        } else if ln == "t" && in_si {
                            in_t = true;
                        }
                    }
                    Ok(Event::Text(t)) if in_t => {
                        if let Ok(u) = t.unescape() {
                            cur.push_str(&u);
                        }
                    }
                    Ok(Event::End(e)) => {
                        let ln = local_name(e.name().as_ref());
                        if ln == "t" {
                            in_t = false;
                        } else if ln == "si" {
                            in_si = false;
                            sst.push(cur.clone());
                        }
                    }
                    Ok(Event::Eof) => break,
                    _ => {}
                }
            }
        }
    }

    // 2. Parse sheet names from xl/workbook.xml
    let mut sheet_names: Vec<String> = Vec::new();
    if let Ok(mut wbf) = za.by_name("xl/workbook.xml") {
        let mut s = String::new();
        if wbf.read_to_string(&mut s).is_ok() {
            let mut rdr = Reader::from_str(&s);
            loop {
                match rdr.read_event() {
                    Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                        if local_name(e.name().as_ref()) == "sheet" {
                            if let Some(nm) = attr_val(&e, "name") {
                                sheet_names.push(nm);
                            }
                        }
                    }
                    Ok(Event::Eof) => break,
                    _ => {}
                }
            }
        }
    }

    // 3. Parse worksheets/sheetN.xml
    let mut sheets_out = Vec::new();
    let count = sheet_names.len().max(1);
    for idx in 0..count {
        let part = format!("xl/worksheets/sheet{}.xml", idx + 1);
        let Ok(mut wsf) = za.by_name(&part) else { continue };
        let mut ws_str = String::new();
        wsf.read_to_string(&mut ws_str).map_err(|e| e.to_string())?;

        let mut rdr = Reader::from_str(&ws_str);
        let mut rows: Vec<Vec<Value>> = Vec::new();
        let mut cur_row: Vec<Value> = Vec::new();
        let mut cur_type = String::new();
        let mut cur_val = String::new();
        let mut cur_formula = String::new();
        let mut in_v = false;
        let mut in_f = false;
        let mut in_is_t = false;

        loop {
            match rdr.read_event() {
                Ok(Event::Start(e)) => {
                    let ln = local_name(e.name().as_ref());
                    match ln.as_str() {
                        "row" => cur_row = Vec::new(),
                        "c" => {
                            cur_type = attr_val(&e, "t").unwrap_or_default();
                            cur_val.clear();
                            cur_formula.clear();
                        }
                        "v" => in_v = true,
                        "f" => in_f = true,
                        "t" if cur_type == "inlineStr" => in_is_t = true,
                        _ => {}
                    }
                }
                Ok(Event::Text(t)) => {
                    if let Ok(u) = t.unescape() {
                        if in_v || in_is_t {
                            cur_val.push_str(&u);
                        } else if in_f {
                            cur_formula.push_str(&u);
                        }
                    }
                }
                Ok(Event::End(e)) => {
                    let ln = local_name(e.name().as_ref());
                    match ln.as_str() {
                        "v" => in_v = false,
                        "f" => in_f = false,
                        "t" => in_is_t = false,
                        "c" => {
                            if !cur_formula.is_empty() {
                                cur_row.push(json!(format!("={}", cur_formula)));
                            } else if cur_type == "s" {
                                let resolved = cur_val
                                    .trim()
                                    .parse::<usize>()
                                    .ok()
                                    .and_then(|i| sst.get(i))
                                    .cloned()
                                    .unwrap_or_else(|| cur_val.clone());
                                cur_row.push(json!(resolved));
                            } else if cur_type == "b" {
                                cur_row.push(json!(cur_val.trim() == "1"));
                            } else if cur_type == "inlineStr" || cur_type == "str" {
                                cur_row.push(json!(cur_val));
                            } else if let Ok(num) = cur_val.trim().parse::<f64>() {
                                cur_row.push(json!(num));
                            } else if cur_val.is_empty() {
                                cur_row.push(Value::Null);
                            } else {
                                cur_row.push(json!(cur_val));
                            }
                        }
                        "row" => {
                            if rows.len() < max_rows_per_sheet {
                                rows.push(std::mem::take(&mut cur_row));
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Event::Eof) => break,
                _ => {}
            }
        }

        let nm = sheet_names.get(idx).cloned().unwrap_or_else(|| format!("Sheet{}", idx + 1));
        sheets_out.push(json!({
            "name": nm,
            "row_count": rows.len(),
            "rows": rows
        }));
    }

    Ok(json!({
        "ok": true,
        "path": path_str,
        "sheet_count": sheets_out.len(),
        "sheets": sheets_out
    }))
}
