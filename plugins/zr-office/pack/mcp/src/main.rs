mod docx_engine;
mod img;
mod pdf_engine;
mod pptx_engine;
mod profiles;
mod xlsx_engine;

use docx_engine::{audit_docx, create_docx, normalize_docx, read_docx, DocxCreateSpec};
use pdf_engine::{export_pdf, PdfExportSpec};
use pptx_engine::{create_pptx, edit_pptx_template, read_audit_pptx, PptxCreateSpec, PptxEditTemplateSpec};
use profiles::all_profiles;
use serde_json::{json, Value};
use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use xlsx_engine::{create_xlsx, read_xlsx, XlsxCreateSpec};

const SERVER_NAME: &str = "zr-office";
const SERVER_VERSION: &str = "1.0.1";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Framing {
    ContentLength,
    Newline,
}

fn read_rpc_message<R: BufRead>(reader: &mut R) -> io::Result<Option<(String, Framing)>> {
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Newline-delimited JSON-RPC (NDJSON)
        if trimmed.starts_with('{') {
            return Ok(Some((trimmed.to_string(), Framing::Newline)));
        }
        // Content-Length header framing (LSP / standard stdio MCP)
        if trimmed.to_ascii_lowercase().starts_with("content-length:") {
            let len_str = trimmed.split_once(':').map(|x| x.1.trim()).unwrap_or("0");
            let content_len: usize = len_str.parse().unwrap_or(0);
            // Consume headers until empty line
            loop {
                line.clear();
                let hn = reader.read_line(&mut line)?;
                if hn == 0 || line.trim().is_empty() {
                    break;
                }
            }
            let mut buf = vec![0u8; content_len];
            reader.read_exact(&mut buf)?;
            let body = String::from_utf8_lossy(&buf).to_string();
            return Ok(Some((body, Framing::ContentLength)));
        }
    }
}

fn write_rpc_message<W: Write>(writer: &mut W, msg: &Value, framing: Framing) -> io::Result<()> {
    let serialized = serde_json::to_string(msg).unwrap_or_else(|_| "{}".to_string());
    match framing {
        Framing::ContentLength => {
            write!(writer, "Content-Length: {}\r\n\r\n{}", serialized.len(), serialized)?;
        }
        Framing::Newline => {
            writeln!(writer, "{}", serialized)?;
        }
    }
    writer.flush()
}

fn build_tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "office_status",
                "description": "Diagnose ZR Office Rust ARM64 engine status, platform architecture, supported Office formats (DOCX, XLSX, PPTX, PDF), and available templates.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "office_list_templates",
                "description": "List all built-in Office document profiles/templates (apa7, apa7_a4, ieee, vancouver, docente, corporativo) with exact page sizes, margins, fonts, line spacing, and table styles.",
                "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
            },
            {
                "name": "docx_create",
                "description": "Create a complete publication-ready Microsoft Word (.docx) document natively in Rust using any template profile (apa7, apa7_a4, ieee, vancouver, docente, corporativo). Supports cover pages, TOC fields, headings, inline **bold**/*italic*, real Word lists, APA Formato 7 white tables (tblHeader + cantSplit), embedded PNG/JPEG figures with keepNext + Nota., references with hanging indent, headers, and page numbers.",
                "inputSchema": {
                    "type": "object",
                    "required": ["output_path", "blocks"],
                    "properties": {
                        "output_path": { "type": "string", "description": "Destination .docx file path" },
                        "profile": { "type": "string", "enum": ["apa7", "apa7_a4", "ieee", "vancouver", "docente", "corporativo"], "default": "apa7" },
                        "running_header": { "type": "string", "description": "Optional running header text" },
                        "page_numbers": { "type": "boolean", "default": true },
                        "include_toc": { "type": "boolean", "default": false },
                        "cover": {
                            "type": "object",
                            "properties": {
                                "institution": { "type": "string" },
                                "faculty": { "type": "string" },
                                "career": { "type": "string" },
                                "title": { "type": "string" },
                                "subtitle": { "type": "string" },
                                "author": { "type": "string" },
                                "advisor": { "type": "string" },
                                "location_date": { "type": "string" },
                                "logo_path": { "type": "string" }
                            },
                            "required": ["title"]
                        },
                        "blocks": {
                            "type": "array",
                            "description": "Ordered blocks: heading, paragraph, bullets/numbered_list, table (headers, rows, title, note, bold_last_row), figure (image_path, title, note, max_width_cm, max_height_cm), references (items), page_break.",
                            "items": { "type": "object" }
                        }
                    }
                }
            },
            {
                "name": "docx_read",
                "description": "Read and extract structured text, styles, tables, word count, and embedded media from any existing .docx document.",
                "inputSchema": {
                    "type": "object",
                    "required": ["path"],
                    "properties": {
                        "path": { "type": "string" },
                        "max_paragraphs": { "type": "integer", "default": 300 }
                    }
                }
            },
            {
                "name": "docx_audit",
                "description": "Run a comprehensive academic & typographic QA audit on any .docx file: checks Letter/A4 page size, exact margins (2.54 cm), font family/size uniformity, line spacing, Tabla/Figura sequential numbering, keepNext/cantSplit/tblHeader protection, dark AI table fills, empty spacer blocks, and Word updateFields popups.",
                "inputSchema": {
                    "type": "object",
                    "required": ["path"],
                    "properties": {
                        "path": { "type": "string" },
                        "profile": { "type": "string", "enum": ["apa7", "apa7_a4", "ieee", "vancouver", "docente", "corporativo"], "default": "apa7" }
                    }
                }
            },
            {
                "name": "docx_normalize",
                "description": "Automatically normalize and repair an existing .docx file to match a target profile (Letter/A4, margins, unified font & size, cantSplit rows, optional pure-white APA Formato 7 table cleanup, removing updateFields popup) and return a post-audit score.",
                "inputSchema": {
                    "type": "object",
                    "required": ["input_path", "output_path"],
                    "properties": {
                        "input_path": { "type": "string" },
                        "output_path": { "type": "string" },
                        "profile": { "type": "string", "enum": ["apa7", "apa7_a4", "ieee", "vancouver", "docente", "corporativo"], "default": "apa7" },
                        "apa_tables": { "type": "boolean", "default": true }
                    }
                }
            },
            {
                "name": "xlsx_create",
                "description": "Create a real multi-sheet Microsoft Excel (.xlsx) workbook with live Excel formulas (=SUM, =AVERAGE, =IF, etc.), currency/decimal/percent formats, styled headers, bold total rows, freeze panes, auto-filters, and auto-fit column widths.",
                "inputSchema": {
                    "type": "object",
                    "required": ["output_path", "sheets"],
                    "properties": {
                        "output_path": { "type": "string" },
                        "style": { "type": "string", "enum": ["clean", "apa7"], "default": "clean" },
                        "sheets": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "required": ["name", "rows"],
                                "properties": {
                                    "name": { "type": "string" },
                                    "headers": { "type": "array", "items": { "type": "string" } },
                                    "rows": { "type": "array", "items": { "type": "array" } },
                                    "freeze_header": { "type": "boolean", "default": true },
                                    "auto_filter": { "type": "boolean", "default": false },
                                    "bold_last_row": { "type": "boolean", "default": false },
                                    "col_formats": { "type": "array", "items": { "type": "string" } }
                                }
                            }
                        }
                    }
                }
            },
            {
                "name": "xlsx_read",
                "description": "Read sheets, resolved shared strings, numeric values, and raw formulas from any existing Excel (.xlsx) workbook.",
                "inputSchema": {
                    "type": "object",
                    "required": ["path"],
                    "properties": {
                        "path": { "type": "string" },
                        "max_rows_per_sheet": { "type": "integer", "default": 200 }
                    }
                }
            },
            {
                "name": "pptx_create",
                "description": "Create a clean 16:9 PowerPoint (.pptx) presentation with non-AI academic/executive themes (academico_verde, clasico_blanco, ejecutivo_azul, docente_claro), pure-white APA 7 tables, bullets, and aspect-ratio-fitted PNG/JPEG images.",
                "inputSchema": {
                    "type": "object",
                    "required": ["output_path", "slides"],
                    "properties": {
                        "output_path": { "type": "string" },
                        "theme": { "type": "string", "enum": ["academico_verde", "clasico_blanco", "ejecutivo_azul", "docente_claro"], "default": "academico_verde" },
                        "slides": { "type": "array", "items": { "type": "object" } }
                    }
                }
            },
            {
                "name": "pptx_edit_template",
                "description": "Surgically edit an existing university or corporate PowerPoint (.pptx) template while preserving 100% of original slide masters, crests, backgrounds, and untouched slides. Supports targeted text replacement, pure-white APA table injection, and aspect-fit image injection.",
                "inputSchema": {
                    "type": "object",
                    "required": ["template_path", "output_path"],
                    "properties": {
                        "template_path": { "type": "string" },
                        "output_path": { "type": "string" },
                        "replacements": { "type": "array", "items": { "type": "object" } },
                        "inject_tables": { "type": "array", "items": { "type": "object" } },
                        "inject_images": { "type": "array", "items": { "type": "object" } }
                    }
                }
            },
            {
                "name": "pptx_read_audit",
                "description": "Read and audit any PowerPoint (.pptx) deck: reports slide count, text preview, images, tables, empty slides, and leftover default license watermarks (e.g. CC BY-NC).",
                "inputSchema": {
                    "type": "object",
                    "required": ["path"],
                    "properties": {
                        "path": { "type": "string" }
                    }
                }
            },
            {
                "name": "pdf_export",
                "description": "Export a structured document spec or existing .docx file directly to a standalone PDF 1.4 file in pure Rust (zero LibreOffice/Chromium dependency) with Spanish WinAnsi accents, exact Carta/A4 margins, APA tables, and optional print-ready HTML preview.",
                "inputSchema": {
                    "type": "object",
                    "required": ["output_path"],
                    "properties": {
                        "output_path": { "type": "string" },
                        "profile": { "type": "string", "enum": ["apa7", "apa7_a4", "ieee", "vancouver", "docente", "corporativo"], "default": "apa7" },
                        "source_docx": { "type": "string", "description": "Optional existing .docx path to convert to PDF" },
                        "title": { "type": "string" },
                        "blocks": { "type": "array", "items": { "type": "object" } },
                        "html_preview_path": { "type": "string", "description": "Optional path to also write print-ready HTML preview" }
                    }
                }
            }
        ]
    })
}

fn tool_status() -> Value {
    let arch = env::consts::ARCH;
    let os = env::consts::OS;
    let home = env::var("HOME").or_else(|_| env::var("USERPROFILE")).unwrap_or_default();
    let chromium_candidates = [
        format!("{}/usr/bin/chromium", home),
        format!("{}/usr/bin/chromium-browser", home),
        "/usr/bin/chromium".to_string(),
    ];
    let chromium_found = chromium_candidates.iter().find(|p| Path::new(p).exists()).cloned();

    json!({
        "ok": true,
        "server": SERVER_NAME,
        "version": SERVER_VERSION,
        "runtime": "Native Rust (Zero Python / Zero LibreOffice / Zero C-FFI)",
        "arch": arch,
        "os": os,
        "formats": ["docx", "xlsx", "pptx", "pdf", "html-preview"],
        "profiles": all_profiles().iter().map(|p| p.id).collect::<Vec<_>>(),
        "tool_count": 12,
        "chromium_optional_preview": chromium_found
    })
}

fn dispatch_tool(name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "office_status" => Ok(tool_status()),
        "office_list_templates" => Ok(json!({
            "ok": true,
            "templates": all_profiles()
        })),
        "docx_create" => {
            let spec: DocxCreateSpec = serde_json::from_value(args.clone())
                .map_err(|e| format!("Parámetros inválidos en docx_create: {}", e))?;
            create_docx(&spec)
        }
        "docx_read" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or("Falta 'path'")?;
            let max_p = args.get("max_paragraphs").and_then(|v| v.as_u64()).unwrap_or(300) as usize;
            read_docx(path, max_p)
        }
        "docx_audit" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or("Falta 'path'")?;
            let prof = args.get("profile").and_then(|v| v.as_str()).unwrap_or("apa7");
            audit_docx(path, prof)
        }
        "docx_normalize" => {
            let inp = args.get("input_path").and_then(|v| v.as_str()).ok_or("Falta 'input_path'")?;
            let out = args.get("output_path").and_then(|v| v.as_str()).ok_or("Falta 'output_path'")?;
            let prof = args.get("profile").and_then(|v| v.as_str()).unwrap_or("apa7");
            let apa_t = args.get("apa_tables").and_then(|v| v.as_bool()).unwrap_or(true);
            normalize_docx(inp, out, prof, apa_t)
        }
        "xlsx_create" => {
            let spec: XlsxCreateSpec = serde_json::from_value(args.clone())
                .map_err(|e| format!("Parámetros inválidos en xlsx_create: {}", e))?;
            create_xlsx(&spec)
        }
        "xlsx_read" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or("Falta 'path'")?;
            let max_r = args.get("max_rows_per_sheet").and_then(|v| v.as_u64()).unwrap_or(200) as usize;
            read_xlsx(path, max_r)
        }
        "pptx_create" => {
            let spec: PptxCreateSpec = serde_json::from_value(args.clone())
                .map_err(|e| format!("Parámetros inválidos en pptx_create: {}", e))?;
            create_pptx(&spec)
        }
        "pptx_edit_template" => {
            let spec: PptxEditTemplateSpec = serde_json::from_value(args.clone())
                .map_err(|e| format!("Parámetros inválidos en pptx_edit_template: {}", e))?;
            edit_pptx_template(&spec)
        }
        "pptx_read_audit" => {
            let path = args.get("path").and_then(|v| v.as_str()).ok_or("Falta 'path'")?;
            read_audit_pptx(path)
        }
        "pdf_export" => {
            let spec: PdfExportSpec = serde_json::from_value(args.clone())
                .map_err(|e| format!("Parámetros inválidos en pdf_export: {}", e))?;
            export_pdf(&spec)
        }
        _ => Err(format!("Herramienta desconocida: {}", name)),
    }
}

fn handle_rpc_request(req: &Value) -> Option<Value> {
    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let id = req.get("id").cloned();

    // JSON-RPC notifications (no id) require no response
    if id.is_none() && (method == "notifications/initialized" || method.starts_with("notifications/")) {
        return None;
    }

    let id_val = id.unwrap_or(Value::Null);
    match method {
        "initialize" => {
            let proto = req
                .get("params")
                .and_then(|p| p.get("protocolVersion"))
                .and_then(|v| v.as_str())
                .unwrap_or("2024-11-05");
            Some(json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": {
                    "protocolVersion": proto,
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": SERVER_NAME, "version": SERVER_VERSION }
                }
            }))
        }
        "ping" => Some(json!({ "jsonrpc": "2.0", "id": id_val, "result": {} })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": build_tools_list()
        })),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let tname = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let targs = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            match dispatch_tool(tname, &targs) {
                Ok(val) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "content": [{ "type": "text", "text": serde_json::to_string_pretty(&val).unwrap_or_default() }]
                    }
                })),
                Err(err_msg) => Some(json!({
                    "jsonrpc": "2.0",
                    "id": id_val,
                    "result": {
                        "isError": true,
                        "content": [{ "type": "text", "text": json!({"ok": false, "error": err_msg}).to_string() }]
                    }
                })),
            }
        }
        _ => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "error": { "code": -32601, "message": format!("Method not found: {}", method) }
        })),
    }
}

fn print_cli(res: Result<Value, String>) {
    match res {
        Ok(v) => println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default()),
        Err(e) => {
            eprintln!("{}", json!({"ok": false, "error": e}));
            std::process::exit(1);
        }
    }
}

fn main() {
    let argv: Vec<String> = env::args().collect();
    if argv.len() > 1 {
        let mut idx = 1usize;
        if argv.get(1).map(|s| s.as_str()) == Some("cli") {
            idx = 2;
        }
        match argv.get(idx).map(|s| s.as_str()).unwrap_or("help") {
            "status" => print_cli(Ok(tool_status())),
            "templates" => print_cli(dispatch_tool("office_list_templates", &json!({}))),
            "audit-docx" => {
                let p = argv.get(idx + 1).cloned().unwrap_or_default();
                let prof = argv.get(idx + 2).cloned().unwrap_or_else(|| "apa7".into());
                print_cli(dispatch_tool("docx_audit", &json!({"path": p, "profile": prof})));
            }
            "read-docx" => {
                let p = argv.get(idx + 1).cloned().unwrap_or_default();
                print_cli(dispatch_tool("docx_read", &json!({"path": p})));
            }
            "read-xlsx" => {
                let p = argv.get(idx + 1).cloned().unwrap_or_default();
                print_cli(dispatch_tool("xlsx_read", &json!({"path": p})));
            }
            "audit-pptx" => {
                let p = argv.get(idx + 1).cloned().unwrap_or_default();
                print_cli(dispatch_tool("pptx_read_audit", &json!({"path": p})));
            }
            "call" => {
                let tname = argv.get(idx + 1).cloned().unwrap_or_default();
                let raw_json = argv.get(idx + 2).cloned().unwrap_or_else(|| "{}".into());
                let parsed: Value = serde_json::from_str(&raw_json).unwrap_or_else(|_| json!({}));
                print_cli(dispatch_tool(&tname, &parsed));
            }
            "--version" | "-v" => println!("{} {}", SERVER_NAME, SERVER_VERSION),
            _ => {
                println!(
                    "ZR Office {} (Rust ARM64)\n\
                     Usage: zr-office [status | templates | audit-docx <file> [profile] | read-docx <file> | read-xlsx <file> | audit-pptx <file> | call <tool> '<json>']\n\
                     Run without arguments to start MCP stdio JSON-RPC 2.0 server.",
                    SERVER_VERSION
                );
            }
        }
        return;
    }

    // MCP JSON-RPC 2.0 stdio server loop
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = BufReader::new(stdin.lock());
    let mut writer = stdout.lock();

    while let Ok(Some((raw, framing))) = read_rpc_message(&mut reader) {
        if let Ok(req) = serde_json::from_str::<Value>(&raw) {
            if let Some(resp) = handle_rpc_request(&req) {
                if write_rpc_message(&mut writer, &resp, framing).is_err() {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn make_tiny_png(path: &Path) {
        // Valid 1x1 red PNG
        let png: [u8; 69] = [
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xDE, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x08,
            0xD7, 0x63, 0xF8, 0xCF, 0xC0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xDD, 0x8D,
            0xB0, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE, 0x42, 0x60, 0x82,
        ];
        fs::write(path, png).unwrap();
    }

    #[test]
    fn test_full_office_suite_roundtrip() {
        let tmp = env::temp_dir().join("zr_office_unit_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let png_path = tmp.join("sample.png");
        make_tiny_png(&png_path);

        // 1. Create APA 7 DOCX with cover, TOC, table, figure, references
        let docx_path = tmp.join("tesis_apa7.docx");
        let r_docx = dispatch_tool(
            "docx_create",
            &json!({
                "output_path": docx_path.to_str().unwrap(),
                "profile": "apa7",
                "running_header": "Estudio Académico APA 7",
                "include_toc": true,
                "cover": {
                    "institution": "UNIVERSIDAD DE EJEMPLO",
                    "title": "Documento Académico de Prueba",
                    "author": "Estudiante de Prueba",
                    "location_date": "Ciudad, País - 2026"
                },
                "blocks": [
                    { "type": "heading", "level": 1, "text": "CAPÍTULO I. INTRODUCCIÓN" },
                    { "type": "paragraph", "text": "Este documento usa **negrita** y *cursiva* bajo normas APA 7." },
                    { "type": "bullets", "items": ["Hoja Carta 21,59 x 27,94 cm", "Márgenes 2,54 cm y Times New Roman 12 pt"] },
                    {
                        "type": "table",
                        "title": "Presupuesto de prueba",
                        "headers": ["Rubro", "Cantidad", "Total"],
                        "rows": [["Desarrollo", "10", "$2,000"], ["TOTAL", "10", "$2,000"]],
                        "bold_last_row": true,
                        "note": "Elaboración propia."
                    },
                    {
                        "type": "figure",
                        "image_path": png_path.to_str().unwrap(),
                        "title": "Imagen de prueba",
                        "note": "Elaboración propia."
                    },
                    { "type": "references", "items": ["American Psychological Association. (2020). Publication manual (7th ed.)."] }
                ]
            }),
        )
        .unwrap();
        assert_eq!(r_docx["ok"], true);
        assert_eq!(r_docx["stats"]["tables"], 1);
        assert_eq!(r_docx["stats"]["figures"], 1);

        // 2. Audit DOCX -> must score 100 and pass!
        let r_audit = dispatch_tool(
            "docx_audit",
            &json!({ "path": docx_path.to_str().unwrap(), "profile": "apa7" }),
        )
        .unwrap();
        assert_eq!(r_audit["passed"], true, "Audit issues: {:?}", r_audit["issues"]);
        assert_eq!(r_audit["score"], 100);

        // 3. Read DOCX back
        let r_read = dispatch_tool("docx_read", &json!({ "path": docx_path.to_str().unwrap() })).unwrap();
        assert_eq!(r_read["table_count"], 1);
        assert_eq!(r_read["media_count"], 1);

        // 4. Create Excel XLSX with live formulas & read back
        let xlsx_path = tmp.join("planilla.xlsx");
        let r_xlsx = dispatch_tool(
            "xlsx_create",
            &json!({
                "output_path": xlsx_path.to_str().unwrap(),
                "style": "clean",
                "sheets": [{
                    "name": "Notas",
                    "headers": ["Estudiante", "Parcial 1", "Parcial 2", "Promedio"],
                    "col_formats": ["text", "decimal", "decimal", "decimal"],
                    "bold_last_row": true,
                    "rows": [
                        ["Ana López", 85, 91, "=AVERAGE(B2:C2)"],
                        ["Carlos Ruiz", 78, 84, "=AVERAGE(B3:C3)"],
                        ["Promedio General", "=AVERAGE(B2:B3)", "=AVERAGE(C2:C3)", "=AVERAGE(D2:D3)"]
                    ]
                }]
            }),
        )
        .unwrap();
        assert_eq!(r_xlsx["ok"], true);
        assert_eq!(r_xlsx["formula_count"], 5);

        let r_xread = dispatch_tool("xlsx_read", &json!({ "path": xlsx_path.to_str().unwrap() })).unwrap();
        assert_eq!(r_xread["sheet_count"], 1);
        assert_eq!(r_xread["sheets"][0]["rows"][1][0], "Ana López");
        assert_eq!(r_xread["sheets"][0]["rows"][1][3], "=AVERAGE(B2:C2)");

        // 5. Create PPTX + template surgical edit + audit
        let pptx_path = tmp.join("defensa.pptx");
        let r_pptx = dispatch_tool(
            "pptx_create",
            &json!({
                "output_path": pptx_path.to_str().unwrap(),
                "theme": "academico_verde",
                "slides": [
                    { "is_cover": true, "title": "Presentación de Prueba", "subtitle": "Universidad 2026" },
                    {
                        "title": "Resultados",
                        "subtitle": "Tabla APA y gráfico limpio",
                        "table": {
                            "headers": ["Indicador", "Valor"],
                            "rows": [["Cobertura", "100%"]],
                            "apa_white": true
                        }
                    }
                ]
            }),
        )
        .unwrap();
        assert_eq!(r_pptx["slide_count"], 2);

        let pptx_edited = tmp.join("defensa_editada.pptx");
        let r_pedit = dispatch_tool(
            "pptx_edit_template",
            &json!({
                "template_path": pptx_path.to_str().unwrap(),
                "output_path": pptx_edited.to_str().unwrap(),
                "replacements": [{ "slide": 1, "find": "Universidad 2026", "replace": "Institución 2026" }],
                "inject_images": [{ "slide": 2, "image": { "path": png_path.to_str().unwrap(), "left_in": 7.5, "top_in": 2.0, "width_in": 1.8, "height_in": 1.8 } }]
            }),
        )
        .unwrap();
        assert_eq!(r_pedit["replacements_applied"], 1);
        assert_eq!(r_pedit["images_injected"], 1);

        let r_paudit = dispatch_tool("pptx_read_audit", &json!({ "path": pptx_edited.to_str().unwrap() })).unwrap();
        assert_eq!(r_paudit["passed"], true);
        assert_eq!(r_paudit["slide_count"], 2);

        // 6. Export native pure-Rust PDF from the DOCX
        let pdf_path = tmp.join("tesis_apa7.pdf");
        let html_path = tmp.join("tesis_apa7.html");
        let r_pdf = dispatch_tool(
            "pdf_export",
            &json!({
                "output_path": pdf_path.to_str().unwrap(),
                "profile": "apa7",
                "source_docx": docx_path.to_str().unwrap(),
                "title": "Documento Académico de Prueba",
                "html_preview_path": html_path.to_str().unwrap()
            }),
        )
        .unwrap();
        assert_eq!(r_pdf["ok"], true);
        let pdf_bytes = fs::read(&pdf_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
        assert!(html_path.exists());

        // 7. MCP JSON-RPC 2.0 protocol smoke test
        let init_resp = handle_rpc_request(&json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2024-11-05"}})).unwrap();
        assert_eq!(init_resp["result"]["serverInfo"]["name"], SERVER_NAME);
        let list_resp = handle_rpc_request(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"})).unwrap();
        assert_eq!(list_resp["result"]["tools"].as_array().unwrap().len(), 12);

        let _ = fs::remove_dir_all(&tmp);
    }
}
