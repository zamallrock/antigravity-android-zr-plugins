use crate::docx_engine::read_docx;
use crate::profiles::get_profile;
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

#[derive(Debug, Deserialize)]
pub struct PdfExportSpec {
    pub output_path: String,
    #[serde(default = "default_profile")]
    pub profile: String,
    /// Either provide `source_docx` (converts an existing .docx) OR `title` + `blocks`
    pub source_docx: Option<String>,
    pub title: Option<String>,
    #[serde(default)]
    pub blocks: Vec<Value>,
    /// Optional path to also save a print-ready HTML preview (ideal for Chromium Headless on Android)
    pub html_preview_path: Option<String>,
}

fn default_profile() -> String {
    "apa7".to_string()
}

/// Encode UTF-8 text (including Spanish áéíóúñÁÉÍÓÚÑ¿¡“”—•) into PDF WinAnsiEncoding literal string bytes.
fn pdf_winansi_escape(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() + 8);
    out.push(b'(');
    for ch in s.chars() {
        let b: u8 = match ch {
            '(' | ')' | '\\' => {
                out.push(b'\\');
                ch as u8
            }
            '\n' | '\r' | '\t' => b' ',
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            '“' => 0x93,
            '”' => 0x94,
            '‘' => 0x91,
            '’' => 0x92,
            '€' => 0x80,
            c if (c as u32) >= 0x20 && (c as u32) <= 0xFF => c as u8,
            _ => b'?',
        };
        out.push(b);
    }
    out.push(b')');
    out
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for raw_line in text.split('\n') {
        let mut cur = String::new();
        for word in raw_line.split_whitespace() {
            if cur.is_empty() {
                cur.push_str(word);
            } else if cur.chars().count() + 1 + word.chars().count() <= max_chars {
                cur.push(' ');
                cur.push_str(word);
            } else {
                lines.push(cur);
                cur = word.to_string();
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Zero-dependency pure-Rust PDF 1.4 vector generator (Letter/A4, exact margins, Times-Roman/Helvetica,
/// headings, wrapped paragraphs, APA horizontal-rule tables, and page numbers).
pub fn export_pdf(spec: &PdfExportSpec) -> Result<Value, String> {
    let prof = get_profile(&spec.profile);
    let page_w_pt = (prof.page_w_twips as f64) / 20.0; // Letter = 612.0 pt, A4 = 595.3 pt
    let page_h_pt = (prof.page_h_twips as f64) / 20.0; // Letter = 792.0 pt, A4 = 841.9 pt
    let ml = (prof.margin_left as f64) / 20.0;
    let mr = (prof.margin_right as f64) / 20.0;
    let mt = (prof.margin_top as f64) / 20.0;
    let mb = (prof.margin_bottom as f64) / 20.0;
    let body_pt = (prof.font_size_half_pt as f64) / 2.0;
    let leading = body_pt * ((prof.line_spacing as f64) / 240.0).clamp(1.15, 1.85);
    let usable_w = page_w_pt - ml - mr;
    let max_chars = ((usable_w / (body_pt * 0.48)) as usize).clamp(45, 95);

    let (font_reg, font_bold) = if prof.font_family.eq_ignore_ascii_case("Times New Roman") {
        ("Times-Roman", "Times-Bold")
    } else {
        ("Helvetica", "Helvetica-Bold")
    };

    // Gather blocks either from source_docx or spec.blocks
    let mut blocks = spec.blocks.clone();
    if let Some(src_docx) = &spec.source_docx {
        let parsed = read_docx(src_docx, 2000)?;
        if let Some(ps) = parsed.get("paragraphs").and_then(|v| v.as_array()) {
            for p in ps {
                let st = p.get("style").and_then(|v| v.as_str()).unwrap_or("Normal");
                let tx = p.get("text").and_then(|v| v.as_str()).unwrap_or("");
                if st.to_lowercase().contains("heading") {
                    blocks.push(json!({"type": "heading", "level": 1, "text": tx}));
                } else {
                    blocks.push(json!({"type": "paragraph", "text": tx}));
                }
            }
        }
        if let Some(ts) = parsed.get("tables").and_then(|v| v.as_array()) {
            for t in ts {
                if let Some(rows) = t.as_array() {
                    if !rows.is_empty() {
                        blocks.push(json!({
                            "type": "table",
                            "headers": rows[0],
                            "rows": &rows[1..]
                        }));
                    }
                }
            }
        }
    }

    // Layout into PDF page content streams
    let mut pages: Vec<Vec<u8>> = Vec::new();
    let mut cur_stream: Vec<u8> = Vec::new();
    let mut y = page_h_pt - mt;

    let flush_page = |pages: &mut Vec<Vec<u8>>, cur: &mut Vec<u8>, page_w: f64, mr_pt: f64, mb_pt: f64| {
        let pnum = pages.len() + 1;
        let footer_cmd = format!(
            "BT /F1 10 Tf {:.2} {:.2} Td ({}) Tj ET\n",
            page_w - mr_pt - 18.0,
            mb_pt * 0.55,
            pnum
        );
        cur.extend_from_slice(footer_cmd.as_bytes());
        pages.push(std::mem::take(cur));
    };

    let ensure_space = |need: f64, y: &mut f64, pages: &mut Vec<Vec<u8>>, cur: &mut Vec<u8>| {
        if *y - need < mb {
            flush_page(pages, cur, page_w_pt, mr, mb);
            *y = page_h_pt - mt;
        }
    };

    let draw_line_text = |cur: &mut Vec<u8>, font_key: &str, sz: f64, x: f64, ypos: f64, txt: &str| {
        cur.extend_from_slice(format!("BT /{} {:.1} Tf {:.2} {:.2} Td ", font_key, sz, x, ypos).as_bytes());
        cur.extend_from_slice(&pdf_winansi_escape(txt));
        cur.extend_from_slice(b" Tj ET\n");
    };

    if let Some(title) = &spec.title {
        ensure_space(body_pt * 2.5, &mut y, &mut pages, &mut cur_stream);
        for ln in wrap_text(title, (max_chars as f64 * 0.8) as usize) {
            draw_line_text(&mut cur_stream, "F2", body_pt + 4.0, ml, y, &ln);
            y -= (body_pt + 4.0) * 1.35;
        }
        y -= 8.0;
    }

    let mut html_body = String::new();
    if let Some(t) = &spec.title {
        html_body.push_str(&format!("<h1>{}</h1>\n", html_esc(t)));
    }

    for blk in &blocks {
        let btype = blk.get("type").and_then(|v| v.as_str()).unwrap_or("paragraph");
        match btype {
            "heading" => {
                let txt = blk.get("text").and_then(|v| v.as_str()).unwrap_or("");
                let lvl = blk.get("level").and_then(|v| v.as_u64()).unwrap_or(1).clamp(1, 4);
                let sz = if lvl == 1 { body_pt + 2.0 } else { body_pt };
                ensure_space(sz * 2.4, &mut y, &mut pages, &mut cur_stream);
                y -= 6.0;
                for ln in wrap_text(txt, max_chars) {
                    draw_line_text(&mut cur_stream, "F2", sz, ml, y, &ln);
                    y -= sz * 1.4;
                }
                y -= 4.0;
                html_body.push_str(&format!("<h{}>{}</h{}>\n", lvl, html_esc(txt), lvl));
            }
            "paragraph" => {
                let txt = blk.get("text").and_then(|v| v.as_str()).unwrap_or("").replace("**", "").replace('*', "");
                let lines = wrap_text(&txt, max_chars);
                for (li, ln) in lines.iter().enumerate() {
                    ensure_space(leading, &mut y, &mut pages, &mut cur_stream);
                    let x = if li == 0 && prof.first_line_indent > 0 { ml + 28.0 } else { ml };
                    draw_line_text(&mut cur_stream, "F1", body_pt, x, y, ln);
                    y -= leading;
                }
                y -= 4.0;
                html_body.push_str(&format!("<p>{}</p>\n", html_esc(&txt)));
            }
            "list" | "bullets" | "numbered_list" => {
                let ordered = btype == "numbered_list" || blk.get("ordered").and_then(|v| v.as_bool()).unwrap_or(false);
                html_body.push_str(if ordered { "<ol>\n" } else { "<ul>\n" });
                if let Some(items) = blk.get("items").and_then(|v| v.as_array()) {
                    for (idx, it) in items.iter().enumerate() {
                        if let Some(raw) = it.as_str() {
                            let clean = raw.replace("**", "").replace('*', "");
                            let prefix = if ordered { format!("{}. ", idx + 1) } else { "• ".to_string() };
                            let lines = wrap_text(&format!("{}{}", prefix, clean), max_chars.saturating_sub(4));
                            for ln in lines {
                                ensure_space(leading, &mut y, &mut pages, &mut cur_stream);
                                draw_line_text(&mut cur_stream, "F1", body_pt, ml + 16.0, y, &ln);
                                y -= leading;
                            }
                            html_body.push_str(&format!("<li>{}</li>\n", html_esc(&clean)));
                        }
                    }
                }
                html_body.push_str(if ordered { "</ol>\n" } else { "</ul>\n" });
                y -= 4.0;
            }
            "table" => {
                let hdrs: Vec<String> = blk
                    .get("headers")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().map(|x| x.as_str().map(|s| s.to_string()).unwrap_or_else(|| x.to_string())).collect())
                    .unwrap_or_default();
                let rows: Vec<Vec<String>> = blk
                    .get("rows")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|r| r.as_array())
                            .map(|r| r.iter().map(|x| x.as_str().map(|s| s.to_string()).unwrap_or_else(|| x.to_string())).collect())
                            .collect()
                    })
                    .unwrap_or_default();
                let ncols = hdrs.len().max(rows.iter().map(|r| r.len()).max().unwrap_or(1)).max(1);
                let col_w = usable_w / (ncols as f64);
                let row_h = 18.0;

                ensure_space(row_h * 3.0, &mut y, &mut pages, &mut cur_stream);
                // Top APA horizontal black rule
                cur_stream.extend_from_slice(format!("0.75 w {:.2} {:.2} m {:.2} {:.2} l S\n", ml, y + 4.0, ml + usable_w, y + 4.0).as_bytes());
                if !hdrs.is_empty() {
                    y -= row_h - 4.0;
                    for (ci, h) in hdrs.iter().enumerate() {
                        let trunc: String = h.chars().take(((col_w / 5.6) as usize).max(6)).collect();
                        draw_line_text(&mut cur_stream, "F2", (body_pt - 1.5).max(9.0), ml + (ci as f64) * col_w + 3.0, y, &trunc);
                    }
                    cur_stream.extend_from_slice(format!("0.75 w {:.2} {:.2} m {:.2} {:.2} l S\n", ml, y - 5.0, ml + usable_w, y - 5.0).as_bytes());
                    y -= 6.0;
                }
                for r in &rows {
                    ensure_space(row_h, &mut y, &mut pages, &mut cur_stream);
                    y -= row_h - 3.0;
                    for (ci, c) in r.iter().enumerate() {
                        let trunc: String = c.chars().take(((col_w / 5.4) as usize).max(6)).collect();
                        draw_line_text(&mut cur_stream, "F1", (body_pt - 1.5).max(9.0), ml + (ci as f64) * col_w + 3.0, y, &trunc);
                    }
                }
                // Bottom APA horizontal rule
                cur_stream.extend_from_slice(format!("0.75 w {:.2} {:.2} m {:.2} {:.2} l S\n", ml, y - 6.0, ml + usable_w, y - 6.0).as_bytes());
                y -= 16.0;

                // Mirror to HTML preview
                html_body.push_str("<table class=\"apa\"><thead><tr>");
                for h in &hdrs {
                    html_body.push_str(&format!("<th>{}</th>", html_esc(h)));
                }
                html_body.push_str("</tr></thead><tbody>");
                for r in &rows {
                    html_body.push_str("<tr>");
                    for c in r {
                        html_body.push_str(&format!("<td>{}</td>", html_esc(c)));
                    }
                    html_body.push_str("</tr>");
                }
                html_body.push_str("</tbody></table>\n");
            }
            "page_break" => {
                flush_page(&mut pages, &mut cur_stream, page_w_pt, mr, mb);
                y = page_h_pt - mt;
            }
            _ => {}
        }
    }

    if !cur_stream.is_empty() || pages.is_empty() {
        flush_page(&mut pages, &mut cur_stream, page_w_pt, mr, mb);
    }

    // Assemble valid PDF 1.4 binary with exact xref byte offsets
    let pdf_bytes = build_pdf_binary(&pages, page_w_pt, page_h_pt, font_reg, font_bold);
    let out_p = Path::new(&spec.output_path);
    if let Some(parent) = out_p.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let mut f = File::create(out_p).map_err(|e| format!("No se pudo crear PDF {:?}: {}", out_p, e))?;
    f.write_all(&pdf_bytes).map_err(|e| e.to_string())?;

    if let Some(hp) = &spec.html_preview_path {
        let html = format!(
            "<!DOCTYPE html><html lang=\"es\"><head><meta charset=\"utf-8\"><style>\
            @page {{ size: {} {}; margin: 2.54cm; }}\
            body {{ font-family: '{}', serif; font-size: {}pt; line-height: {:.2}; color: #000; max-width: 16.5cm; margin: 1cm auto; }}\
            table.apa {{ width: 100%; border-collapse: collapse; margin: 12pt 0; border-top: 1px solid #000; border-bottom: 1px solid #000; }}\
            table.apa th {{ border-bottom: 1px solid #000; padding: 4pt 6pt; text-align: left; }}\
            table.apa td {{ padding: 4pt 6pt; }}\
            </style></head><body>{}</body></html>",
            if prof.page_name == "A4" { "A4" } else { "letter" },
            "portrait",
            prof.font_family,
            body_pt,
            (prof.line_spacing as f64) / 240.0,
            html_body
        );
        fs::write(hp, html).map_err(|e| format!("Error guardando HTML preview: {}", e))?;
    }

    Ok(json!({
        "ok": true,
        "output_path": spec.output_path,
        "bytes": pdf_bytes.len(),
        "page_count": pages.len(),
        "profile": prof.id,
        "html_preview_path": spec.html_preview_path
    }))
}

fn build_pdf_binary(pages: &[Vec<u8>], w: f64, h: f64, font_reg: &str, font_bold: &str) -> Vec<u8> {
    // Object layout:
    // 1 = Catalog, 2 = Pages, 3 = Font F1 (Regular), 4 = Font F2 (Bold)
    // For each page i (0..N): obj (5 + 2*i) = Page, obj (6 + 2*i) = Content stream
    let n = pages.len();
    let mut out: Vec<u8> = Vec::with_capacity(4096);
    let mut offsets: Vec<usize> = vec![0]; // 1-indexed dummy

    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let push_obj = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", id).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };

    push_obj(&mut out, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");

    let kids: String = (0..n).map(|i| format!("{} 0 R ", 5 + 2 * i)).collect();
    push_obj(
        &mut out,
        &mut offsets,
        2,
        format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.trim(), n).as_bytes(),
    );
    push_obj(
        &mut out,
        &mut offsets,
        3,
        format!("<< /Type /Font /Subtype /Type1 /BaseFont /{} /Encoding /WinAnsiEncoding >>", font_reg).as_bytes(),
    );
    push_obj(
        &mut out,
        &mut offsets,
        4,
        format!("<< /Type /Font /Subtype /Type1 /BaseFont /{} /Encoding /WinAnsiEncoding >>", font_bold).as_bytes(),
    );

    for (i, stream) in pages.iter().enumerate() {
        let page_id = 5 + 2 * i;
        let cont_id = 6 + 2 * i;
        let page_dict = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
            w, h, cont_id
        );
        push_obj(&mut out, &mut offsets, page_id, page_dict.as_bytes());

        let mut cont_body = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
        cont_body.extend_from_slice(stream);
        cont_body.extend_from_slice(b"endstream");
        push_obj(&mut out, &mut offsets, cont_id, &cont_body);
    }

    let xref_pos = out.len();
    let total_objs = offsets.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", total_objs).as_bytes());
    for &off in &offsets[1..] {
        out.extend_from_slice(format!("{:010} 00000 n \n", off).as_bytes());
    }
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            total_objs, xref_pos
        )
        .as_bytes(),
    );
    out
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
