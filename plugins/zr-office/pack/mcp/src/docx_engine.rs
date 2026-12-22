use crate::img::{fit_emu, read_image_meta};
use crate::profiles::{get_profile, twips_to_cm, DocProfile};
use quick_xml::events::{BytesEnd, BytesStart, Event};
use quick_xml::reader::Reader;
use quick_xml::writer::Writer;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

// XML Escape & Inline Markdown (**bold** / *italic*)
pub fn xml_esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 16);
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

#[derive(Debug, Clone)]
struct TextSpan {
    text: String,
    bold: bool,
    italic: bool,
}

fn parse_inline_md(input: &str) -> Vec<TextSpan> {
    let mut spans = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let n = chars.len();
    let mut i = 0;
    let mut bold = false;
    let mut italic = false;
    let mut buf = String::new();

    while i < n {
        if i + 1 < n && chars[i] == '*' && chars[i + 1] == '*' {
            if !buf.is_empty() {
                spans.push(TextSpan { text: std::mem::take(&mut buf), bold, italic });
            }
            bold = !bold;
            i += 2;
        } else if chars[i] == '*' {
            if !buf.is_empty() {
                spans.push(TextSpan { text: std::mem::take(&mut buf), bold, italic });
            }
            italic = !italic;
            i += 1;
        } else {
            buf.push(chars[i]);
            i += 1;
        }
    }
    if !buf.is_empty() {
        spans.push(TextSpan { text: buf, bold, italic });
    }
    if spans.is_empty() {
        spans.push(TextSpan { text: String::new(), bold: false, italic: false });
    }
    spans
}

fn render_run(text: &str, font: &str, half_pt: u32, bold: bool, italic: bool, color: &str) -> String {
    let mut rpr = format!(
        "<w:rPr><w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\"/><w:sz w:val=\"{sz}\"/><w:szCs w:val=\"{sz}\"/><w:color w:val=\"{c}\"/>",
        f = xml_esc(font),
        sz = half_pt,
        c = color
    );
    if bold {
        rpr.push_str("<w:b/><w:bCs/>");
    } else {
        rpr.push_str("<w:b w:val=\"0\"/><w:bCs w:val=\"0\"/>");
    }
    if italic {
        rpr.push_str("<w:i/><w:iCs/>");
    }
    rpr.push_str("</w:rPr>");
    format!("<w:r>{}<w:t xml:space=\"preserve\">{}</w:t></w:r>", rpr, xml_esc(text))
}

fn render_inline_runs(text: &str, font: &str, half_pt: u32, force_bold: bool, force_italic: bool, color: &str) -> String {
    let mut out = String::new();
    for sp in parse_inline_md(text) {
        out.push_str(&render_run(
            &sp.text,
            font,
            half_pt,
            force_bold || sp.bold,
            force_italic || sp.italic,
            color,
        ));
    }
    out
}

// Input Spec for docx_create
#[derive(Debug, Deserialize)]
pub struct CoverSpec {
    pub institution: Option<String>,
    pub faculty: Option<String>,
    pub career: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub author: Option<String>,
    pub advisor: Option<String>,
    pub location_date: Option<String>,
    pub logo_path: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DocxCreateSpec {
    pub output_path: String,
    #[serde(default = "default_profile")]
    pub profile: String,
    pub running_header: Option<String>,
    #[serde(default = "default_true")]
    pub page_numbers: bool,
    pub cover: Option<CoverSpec>,
    #[serde(default)]
    pub include_toc: bool,
    #[serde(default)]
    pub blocks: Vec<Value>,
}

fn default_profile() -> String {
    "apa7".to_string()
}
fn default_true() -> bool {
    true
}

#[allow(dead_code)]
struct MediaEntry {
    rid: String,
    filename: String,
    content_type: &'static str,
    bytes: Vec<u8>,
}

pub fn create_docx(spec: &DocxCreateSpec) -> Result<Value, String> {
    let prof = get_profile(&spec.profile);
    let mut media: Vec<MediaEntry> = Vec::new();
    let mut next_rid: u32 = 10;
    let mut next_docpr_id: u32 = 1;
    let mut body_xml = String::with_capacity(16384);
    let mut table_counter: u32 = 0;
    let mut figure_counter: u32 = 0;
    let mut heading_count: u32 = 0;
    let mut para_count: u32 = 0;

    let printable_w_twips = prof.page_w_twips.saturating_sub(prof.margin_left + prof.margin_right);
    let printable_w_emu = (printable_w_twips as i64) * 635;

    let add_media = |media: &mut Vec<MediaEntry>, next_rid: &mut u32, path_str: &str| -> Result<(String, u32, u32), String> {
        let meta = read_image_meta(Path::new(path_str))?;
        let rid = format!("rId{}", *next_rid);
        *next_rid += 1;
        let fname = format!("image{}.{}", media.len() + 1, meta.ext);
        let (w, h) = (meta.width_px, meta.height_px);
        media.push(MediaEntry {
            rid: rid.clone(),
            filename: fname,
            content_type: meta.content_type,
            bytes: meta.bytes,
        });
        Ok((rid, w, h))
    };

    // 1. Optional Cover Page (Portada)
    if let Some(cov) = &spec.cover {
        let add_cover_line = |buf: &mut String, txt: &str, bold: bool, sz: u32, space_before: u32, space_after: u32| {
            buf.push_str(&format!(
                "<w:p><w:pPr><w:jc w:val=\"center\"/><w:spacing w:before=\"{}\" w:after=\"{}\" w:line=\"360\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
                space_before,
                space_after,
                render_run(txt, prof.font_family, sz, bold, false, prof.accent_hex)
            ));
        };
        if let Some(inst) = &cov.institution {
            add_cover_line(&mut body_xml, inst, true, prof.font_size_half_pt + 4, 120, 60);
        }
        if let Some(fac) = &cov.faculty {
            add_cover_line(&mut body_xml, fac, true, prof.font_size_half_pt + 2, 0, 60);
        }
        if let Some(car) = &cov.career {
            add_cover_line(&mut body_xml, car, true, prof.font_size_half_pt, 0, 240);
        }
        if let Some(lp) = &cov.logo_path {
            if Path::new(lp).exists() {
                let (rid, iw, ih) = add_media(&mut media, &mut next_rid, lp)?;
                let (ew, eh) = fit_emu(iw, ih, 1_800_000, 1_800_000);
                let did = next_docpr_id;
                next_docpr_id += 1;
                body_xml.push_str(&format!(
                    "<w:p><w:pPr><w:jc w:val=\"center\"/><w:spacing w:before=\"120\" w:after=\"240\"/></w:pPr>{}</w:p>",
                    build_drawing_xml(&rid, did, ew, eh, "Logo")
                ));
            }
        }
        add_cover_line(&mut body_xml, &cov.title, true, prof.font_size_half_pt + 6, 600, 160);
        if let Some(sub) = &cov.subtitle {
            add_cover_line(&mut body_xml, sub, false, prof.font_size_half_pt, 0, 360);
        }
        if let Some(auth) = &cov.author {
            add_cover_line(&mut body_xml, auth, false, prof.font_size_half_pt, 720, 80);
        }
        if let Some(adv) = &cov.advisor {
            add_cover_line(&mut body_xml, adv, false, prof.font_size_half_pt, 0, 240);
        }
        if let Some(loc) = &cov.location_date {
            add_cover_line(&mut body_xml, loc, false, prof.font_size_half_pt, 960, 0);
        }
        // Page break after cover
        body_xml.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");
    }

    // 2. Optional Table of Contents
    if spec.include_toc {
        body_xml.push_str(&format!(
            "<w:p><w:pPr><w:jc w:val=\"center\"/><w:spacing w:before=\"0\" w:after=\"240\" w:line=\"{}\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
            prof.line_spacing,
            render_run("ÍNDICE GENERAL", prof.font_family, prof.font_size_half_pt, true, false, prof.accent_hex)
        ));
        body_xml.push_str(&format!(
            "<w:p><w:pPr><w:spacing w:after=\"240\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr>\
            <w:r><w:fldChar w:fldCharType=\"begin\"/></w:r>\
            <w:r><w:instrText xml:space=\"preserve\"> TOC \\o \"1-3\" \\h \\z \\u </w:instrText></w:r>\
            <w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>\
            {}\
            <w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p>",
            render_run("(Actualice campos en Word para refrescar la numeración de páginas)", prof.font_family, prof.font_size_half_pt, false, true, "555555")
        ));
        body_xml.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");
    }

    // 3. Body Blocks
    for blk in &spec.blocks {
        let btype = blk.get("type").and_then(|v| v.as_str()).unwrap_or("paragraph");
        match btype {
            "heading" => {
                heading_count += 1;
                let level = blk.get("level").and_then(|v| v.as_u64()).unwrap_or(1).clamp(1, 4) as u32;
                let text = blk.get("text").and_then(|v| v.as_str()).unwrap_or("");
                let page_break = blk.get("page_break_before").and_then(|v| v.as_bool()).unwrap_or(false);
                let align = if level == 1 && prof.id.starts_with("apa7") {
                    "center"
                } else {
                    "left"
                };
                let italic = level == 3 && prof.id.starts_with("apa7");
                let pbb = if page_break { "<w:pageBreakBefore/>" } else { "" };
                let color = if prof.id.starts_with("apa7") || prof.id == "ieee" || prof.id == "vancouver" {
                    "000000"
                } else {
                    prof.accent_hex
                };
                let sz = if level == 1 && !prof.id.starts_with("apa7") {
                    prof.font_size_half_pt + 4
                } else {
                    prof.font_size_half_pt
                };
                body_xml.push_str(&format!(
                    "<w:p><w:pPr><w:pStyle w:val=\"Heading{lvl}\"/>{pbb}<w:keepNext/><w:keepLines/><w:jc w:val=\"{al}\"/><w:spacing w:before=\"240\" w:after=\"120\" w:line=\"{ln}\" w:lineRule=\"auto\"/></w:pPr>{runs}</w:p>",
                    lvl = level,
                    pbb = pbb,
                    al = align,
                    ln = prof.line_spacing,
                    runs = render_run(text, prof.font_family, sz, true, italic, color)
                ));
            }
            "paragraph" => {
                para_count += 1;
                let text = blk.get("text").and_then(|v| v.as_str()).unwrap_or("");
                let no_indent = blk.get("no_indent").and_then(|v| v.as_bool()).unwrap_or(false);
                let align = blk.get("align").and_then(|v| v.as_str()).unwrap_or(prof.body_align);
                let indent_xml = if !no_indent && prof.first_line_indent > 0 {
                    format!("<w:ind w:firstLine=\"{}\"/>", prof.first_line_indent)
                } else {
                    String::new()
                };
                body_xml.push_str(&format!(
                    "<w:p><w:pPr><w:jc w:val=\"{al}\"/>{ind}<w:spacing w:before=\"0\" w:after=\"120\" w:line=\"{ln}\" w:lineRule=\"auto\"/></w:pPr>{runs}</w:p>",
                    al = align,
                    ind = indent_xml,
                    ln = prof.line_spacing,
                    runs = render_inline_runs(text, prof.font_family, prof.font_size_half_pt, false, false, "000000")
                ));
            }
            "list" | "bullets" | "numbered_list" => {
                let ordered = btype == "numbered_list"
                    || blk.get("ordered").and_then(|v| v.as_bool()).unwrap_or(false);
                let num_id = if ordered { 2 } else { 1 };
                if let Some(items) = blk.get("items").and_then(|v| v.as_array()) {
                    for it in items {
                        if let Some(txt) = it.as_str() {
                            para_count += 1;
                            body_xml.push_str(&format!(
                                "<w:p><w:pPr><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"{nid}\"/></w:numPr><w:jc w:val=\"{al}\"/><w:spacing w:before=\"0\" w:after=\"80\" w:line=\"{ln}\" w:lineRule=\"auto\"/></w:pPr>{runs}</w:p>",
                                nid = num_id,
                                al = prof.body_align,
                                ln = prof.line_spacing,
                                runs = render_inline_runs(txt, prof.font_family, prof.font_size_half_pt, false, false, "000000")
                            ));
                        }
                    }
                }
            }
            "table" => {
                table_counter += 1;
                let caption = blk.get("title").and_then(|v| v.as_str());
                let label = blk
                    .get("label")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("Tabla {}", table_counter));
                let headers: Vec<String> = blk
                    .get("headers")
                    .and_then(|v| v.as_array())
                    .map(|a| a.iter().map(|x| val_to_str(x)).collect())
                    .unwrap_or_default();
                let rows: Vec<Vec<String>> = blk
                    .get("rows")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|r| r.as_array())
                            .map(|r| r.iter().map(|x| val_to_str(x)).collect())
                            .collect()
                    })
                    .unwrap_or_default();
                let note = blk.get("note").and_then(|v| v.as_str());
                let bold_last_row = blk.get("bold_last_row").and_then(|v| v.as_bool()).unwrap_or(false);

                if let Some(cap) = caption {
                    // Tabla N (bold, keepNext) + italic subtitle (no bold, keepNext)
                    body_xml.push_str(&format!(
                        "<w:p><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before=\"180\" w:after=\"40\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
                        render_run(&label, prof.font_family, prof.font_size_half_pt, true, false, "000000")
                    ));
                    body_xml.push_str(&format!(
                        "<w:p><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before=\"0\" w:after=\"100\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
                        render_run(cap, prof.font_family, prof.font_size_half_pt, false, true, "000000")
                    ));
                }

                body_xml.push_str(&build_table_xml(
                    &prof,
                    &headers,
                    &rows,
                    printable_w_twips,
                    bold_last_row,
                    note.is_some(),
                ));

                if let Some(nt) = note {
                    body_xml.push_str(&build_nota_xml(nt, &prof));
                } else {
                    body_xml.push_str("<w:p><w:pPr><w:spacing w:before=\"0\" w:after=\"120\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr></w:p>");
                }
            }
            "figure" => {
                figure_counter += 1;
                let path_str = blk.get("image_path").and_then(|v| v.as_str()).unwrap_or("");
                let title = blk.get("title").and_then(|v| v.as_str()).unwrap_or("");
                let label = blk
                    .get("label")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("Figura {}", figure_counter));
                let note = blk.get("note").and_then(|v| v.as_str());
                let max_w_cm = blk.get("max_width_cm").and_then(|v| v.as_f64()).unwrap_or(14.5);
                let max_h_cm = blk.get("max_height_cm").and_then(|v| v.as_f64()).unwrap_or(12.5);

                // Figura N (bold, keepNext) + italic subtitle (no bold, keepNext)
                body_xml.push_str(&format!(
                    "<w:p><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before=\"180\" w:after=\"40\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
                    render_run(&label, prof.font_family, prof.font_size_half_pt, true, false, "000000")
                ));
                if !title.is_empty() {
                    body_xml.push_str(&format!(
                        "<w:p><w:pPr><w:keepNext/><w:keepLines/><w:spacing w:before=\"0\" w:after=\"100\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
                        render_run(title, prof.font_family, prof.font_size_half_pt, false, true, "000000")
                    ));
                }

                let (rid, iw, ih) = add_media(&mut media, &mut next_rid, path_str)?;
                let req_w_emu = (max_w_cm * 360_000.0).round() as i64;
                let req_h_emu = (max_h_cm * 360_000.0).round() as i64;
                let (ew, eh) = fit_emu(iw, ih, req_w_emu.min(printable_w_emu), req_h_emu);
                let did = next_docpr_id;
                next_docpr_id += 1;
                let kn = if note.is_some() { "<w:keepNext/>" } else { "" };
                body_xml.push_str(&format!(
                    "<w:p><w:pPr>{kn}<w:jc w:val=\"center\"/><w:spacing w:before=\"60\" w:after=\"80\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
                    build_drawing_xml(&rid, did, ew, eh, &label)
                ));

                if let Some(nt) = note {
                    body_xml.push_str(&build_nota_xml(nt, &prof));
                }
            }
            "references" => {
                let heading = blk.get("title").and_then(|v| v.as_str()).unwrap_or("REFERENCIAS BIBLIOGRÁFICAS");
                body_xml.push_str(&format!(
                    "<w:p><w:pPr><w:pStyle w:val=\"Heading1\"/><w:pageBreakBefore/><w:keepNext/><w:jc w:val=\"center\"/><w:spacing w:before=\"0\" w:after=\"240\" w:line=\"{ln}\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
                    render_run(heading, prof.font_family, prof.font_size_half_pt, true, false, prof.accent_hex),
                    ln = prof.line_spacing
                ));
                if let Some(items) = blk.get("items").and_then(|v| v.as_array()) {
                    for it in items {
                        if let Some(txt) = it.as_str() {
                            // True APA 7 hanging indent (1.27 cm = 720 twips)
                            body_xml.push_str(&format!(
                                "<w:p><w:pPr><w:jc w:val=\"left\"/><w:ind w:left=\"720\" w:hanging=\"720\"/><w:spacing w:before=\"0\" w:after=\"120\" w:line=\"{ln}\" w:lineRule=\"auto\"/></w:pPr>{runs}</w:p>",
                                ln = prof.line_spacing,
                                runs = render_inline_runs(txt, prof.font_family, prof.font_size_half_pt, false, false, "000000")
                            ));
                        }
                    }
                }
            }
            "page_break" => {
                body_xml.push_str("<w:p><w:r><w:br w:type=\"page\"/></w:r></w:p>");
            }
            _ => {}
        }
    }

    // Section Properties (Carta / A4 + exact margins + header/footer refs)
    let title_pg = if spec.cover.is_some() { "<w:titlePg/>" } else { "" };
    let sect_pr = format!(
        "<w:sectPr>\
        <w:headerReference w:type=\"default\" r:id=\"rId4\"/>\
        <w:footerReference w:type=\"default\" r:id=\"rId5\"/>\
        {title_pg}\
        <w:pgSz w:w=\"{w}\" w:h=\"{h}\"/>\
        <w:pgMar w:top=\"{mt}\" w:right=\"{mr}\" w:bottom=\"{mb}\" w:left=\"{ml}\" w:header=\"708\" w:footer=\"708\" w:gutter=\"0\"/>\
        </w:sectPr>",
        title_pg = title_pg,
        w = prof.page_w_twips,
        h = prof.page_h_twips,
        mt = prof.margin_top,
        mr = prof.margin_right,
        mb = prof.margin_bottom,
        ml = prof.margin_left
    );

    let document_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" \
        xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
        xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" \
        xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
        xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
        <w:body>{body}{sect}</w:body></w:document>",
        body = body_xml,
        sect = sect_pr
    );

    // Relationships
    let mut doc_rels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>\
        <Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering\" Target=\"numbering.xml\"/>\
        <Relationship Id=\"rId3\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings\" Target=\"settings.xml\"/>\
        <Relationship Id=\"rId4\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/header\" Target=\"header1.xml\"/>\
        <Relationship Id=\"rId5\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer\" Target=\"footer1.xml\"/>",
    );
    for m in &media {
        doc_rels.push_str(&format!(
            "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"media/{}\"/>",
            m.rid, m.filename
        ));
    }
    doc_rels.push_str("</Relationships>");

    let header_text = spec.running_header.as_deref().unwrap_or("");
    let header_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <w:hdr xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
        <w:p><w:pPr><w:jc w:val=\"right\"/></w:pPr>{}</w:p></w:hdr>",
        if header_text.is_empty() {
            String::new()
        } else {
            render_run(header_text, prof.font_family, 20, false, false, "555555")
        }
    );

    let footer_xml = if spec.page_numbers {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
            <w:ftr xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
            <w:p><w:pPr><w:jc w:val=\"right\"/></w:pPr>\
            <w:r><w:rPr><w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\"/><w:sz w:val=\"20\"/></w:rPr><w:fldChar w:fldCharType=\"begin\"/></w:r>\
            <w:r><w:instrText xml:space=\"preserve\"> PAGE </w:instrText></w:r>\
            <w:r><w:fldChar w:fldCharType=\"separate\"/></w:r>\
            <w:r><w:rPr><w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\"/><w:sz w:val=\"20\"/></w:rPr><w:t>1</w:t></w:r>\
            <w:r><w:fldChar w:fldCharType=\"end\"/></w:r></w:p></w:ftr>",
            f = xml_esc(prof.font_family)
        )
    } else {
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><w:ftr xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:p/></w:ftr>".to_string()
    };

    // Write DOCX ZIP
    let out_path = Path::new(&spec.output_path);
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("Error creando carpeta: {}", e))?;
        }
    }
    let file = File::create(out_path).map_err(|e| format!("No se pudo crear {:?}: {}", out_path, e))?;
    let mut zw = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let mut write_part = |name: &str, data: &[u8]| -> Result<(), String> {
        zw.start_file(name, opts).map_err(|e| e.to_string())?;
        zw.write_all(data).map_err(|e| e.to_string())
    };

    write_part("[Content_Types].xml", build_content_types_xml().as_bytes())?;
    write_part("_rels/.rels", ROOT_RELS_XML.as_bytes())?;
    write_part("word/_rels/document.xml.rels", doc_rels.as_bytes())?;
    write_part("word/styles.xml", build_styles_xml(&prof).as_bytes())?;
    write_part("word/numbering.xml", NUMBERING_XML.as_bytes())?;
    write_part("word/settings.xml", SETTINGS_XML.as_bytes())?;
    write_part("word/header1.xml", header_xml.as_bytes())?;
    write_part("word/footer1.xml", footer_xml.as_bytes())?;
    write_part("word/document.xml", document_xml.as_bytes())?;
    for m in &media {
        write_part(&format!("word/media/{}", m.filename), &m.bytes)?;
    }

    zw.finish().map_err(|e| e.to_string())?;
    let fsize = fs::metadata(out_path).map(|m| m.len()).unwrap_or(0);

    Ok(json!({
        "ok": true,
        "output_path": spec.output_path,
        "bytes": fsize,
        "profile": prof.id,
        "page": format!("{} ({}x{} cm)", prof.page_name, twips_to_cm(prof.page_w_twips), twips_to_cm(prof.page_h_twips)),
        "margins_cm": [twips_to_cm(prof.margin_top), twips_to_cm(prof.margin_bottom), twips_to_cm(prof.margin_left), twips_to_cm(prof.margin_right)],
        "font": format!("{} {} pt", prof.font_family, prof.font_size_half_pt as f64 / 2.0),
        "stats": {
            "headings": heading_count,
            "paragraphs": para_count,
            "tables": table_counter,
            "figures": figure_counter,
            "embedded_images": media.len()
        }
    }))
}

fn val_to_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => if *b { "Sí".into() } else { "No".into() },
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn build_nota_xml(note: &str, prof: &DocProfile) -> String {
    let trimmed = note.trim();
    let body = trimmed
        .strip_prefix("Nota.")
        .or_else(|| trimmed.strip_prefix("Nota:"))
        .unwrap_or(trimmed)
        .trim();
    format!(
        "<w:p><w:pPr><w:jc w:val=\"left\"/><w:spacing w:before=\"60\" w:after=\"180\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{}{}</w:p>",
        render_run("Nota.", prof.font_family, prof.font_size_half_pt, false, true, "000000"),
        render_run(&format!(" {}", body), prof.font_family, prof.font_size_half_pt, false, false, "000000")
    )
}

fn build_table_xml(
    prof: &DocProfile,
    headers: &[String],
    rows: &[Vec<String>],
    total_w_twips: u32,
    bold_last_row: bool,
    keep_with_nota: bool,
) -> String {
    let ncols = headers
        .len()
        .max(rows.iter().map(|r| r.len()).max().unwrap_or(1))
        .max(1);
    let col_w = total_w_twips / (ncols as u32);
    let is_apa = prof.table_style == "apa7_formato7";

    let tbl_borders = if is_apa {
        "<w:tblBorders>\
         <w:top w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"000000\"/>\
         <w:left w:val=\"none\"/>\
         <w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"000000\"/>\
         <w:right w:val=\"none\"/>\
         <w:insideH w:val=\"none\"/>\
         <w:insideV w:val=\"none\"/>\
         </w:tblBorders>"
    } else {
        "<w:tblBorders>\
         <w:top w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"4A5568\"/>\
         <w:left w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"CBD5E0\"/>\
         <w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"4A5568\"/>\
         <w:right w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"CBD5E0\"/>\
         <w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"CBD5E0\"/>\
         <w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"CBD5E0\"/>\
         </w:tblBorders>"
    };

    let mut xml = format!(
        "<w:tbl><w:tblPr><w:tblW w:w=\"{}\" w:type=\"dxa\"/><w:jc w:val=\"center\"/>{}\
        <w:tblCellMar><w:top w:w=\"70\" w:type=\"dxa\"/><w:left w:w=\"100\" w:type=\"dxa\"/><w:bottom w:w=\"70\" w:type=\"dxa\"/><w:right w:w=\"100\" w:type=\"dxa\"/></w:tblCellMar>\
        </w:tblPr><w:tblGrid>{}</w:tblGrid>",
        total_w_twips,
        tbl_borders,
        (0..ncols).map(|_| format!("<w:gridCol w:w=\"{}\"/>", col_w)).collect::<String>()
    );

    let total_rows = rows.len() + if headers.is_empty() { 0 } else { 1 };
    let keep_all_rows = keep_with_nota && total_rows <= 14;

    if !headers.is_empty() {
        xml.push_str("<w:tr><w:trPr><w:tblHeader/><w:cantSplit/></w:trPr>");
        for ci in 0..ncols {
            let txt = headers.get(ci).map(|s| s.as_str()).unwrap_or("");
            let shd = match prof.table_header_fill {
                Some(hex) => format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", hex),
                None => String::new(),
            };
            let bdr = if is_apa {
                "<w:tcBorders><w:top w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"000000\"/><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"000000\"/><w:left w:val=\"none\"/><w:right w:val=\"none\"/></w:tcBorders>"
            } else {
                ""
            };
            xml.push_str(&format!(
                "<w:tc><w:tcPr><w:tcW w:w=\"{cw}\" w:type=\"dxa\"/>{bdr}{shd}<w:vAlign w:val=\"center\"/></w:tcPr>\
                <w:p><w:pPr><w:keepNext/><w:jc w:val=\"center\"/><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{r}</w:p></w:tc>",
                cw = col_w,
                bdr = bdr,
                shd = shd,
                r = render_run(txt, prof.font_family, prof.font_size_half_pt, true, false, "000000")
            ));
        }
        xml.push_str("</w:tr>");
    }

    for (ri, row) in rows.iter().enumerate() {
        let is_last = ri + 1 == rows.len();
        let bold_row = bold_last_row && is_last;
        let kn = if keep_all_rows || (keep_with_nota && is_last) {
            "<w:keepNext/>"
        } else {
            ""
        };
        xml.push_str("<w:tr><w:trPr><w:cantSplit/></w:trPr>");
        for ci in 0..ncols {
            let txt = row.get(ci).map(|s| s.as_str()).unwrap_or("");
            let bdr = if is_apa && (is_last || bold_row) {
                let top_b = if bold_row {
                    "<w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"000000\"/>"
                } else {
                    "<w:top w:val=\"none\"/>"
                };
                let bot_b = if is_last {
                    "<w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"0\" w:color=\"000000\"/>"
                } else {
                    "<w:bottom w:val=\"none\"/>"
                };
                format!("<w:tcBorders>{}{}<w:left w:val=\"none\"/><w:right w:val=\"none\"/></w:tcBorders>", top_b, bot_b)
            } else {
                String::new()
            };
            xml.push_str(&format!(
                "<w:tc><w:tcPr><w:tcW w:w=\"{cw}\" w:type=\"dxa\"/>{bdr}<w:vAlign w:val=\"center\"/></w:tcPr>\
                <w:p><w:pPr>{kn}<w:jc w:val=\"left\"/><w:spacing w:before=\"0\" w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>{r}</w:p></w:tc>",
                cw = col_w,
                bdr = bdr,
                kn = kn,
                r = render_inline_runs(txt, prof.font_family, prof.font_size_half_pt, bold_row, false, "000000")
            ));
        }
        xml.push_str("</w:tr>");
    }

    xml.push_str("</w:tbl>");
    xml
}

fn build_drawing_xml(rid: &str, id: u32, cx: i64, cy: i64, name: &str) -> String {
    format!(
        "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">\
        <wp:extent cx=\"{cx}\" cy=\"{cy}\"/>\
        <wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/>\
        <wp:docPr id=\"{id}\" name=\"{nm}\"/>\
        <wp:cNvGraphicFramePr><a:graphicFrameLocks xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" noChangeAspect=\"1\"/></wp:cNvGraphicFramePr>\
        <a:graphic xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\">\
        <a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
        <pic:pic xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
        <pic:nvPicPr><pic:cNvPr id=\"{id}\" name=\"{nm}\"/><pic:cNvPicPr/></pic:nvPicPr>\
        <pic:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
        <pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr>\
        </pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>",
        cx = cx,
        cy = cy,
        id = id,
        nm = xml_esc(name),
        rid = rid
    )
}

fn build_content_types_xml() -> String {
    "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
    <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
    <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
    <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
    <Default Extension=\"png\" ContentType=\"image/png\"/>\
    <Default Extension=\"jpeg\" ContentType=\"image/jpeg\"/>\
    <Default Extension=\"jpg\" ContentType=\"image/jpeg\"/>\
    <Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
    <Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/>\
    <Override PartName=\"/word/numbering.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml\"/>\
    <Override PartName=\"/word/settings.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml\"/>\
    <Override PartName=\"/word/header1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml\"/>\
    <Override PartName=\"/word/footer1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml\"/>\
    </Types>".to_string()
}

const ROOT_RELS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
</Relationships>";

const SETTINGS_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<w:settings xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
<w:defaultTabStop w:val=\"708\"/>\
</w:settings>";

const NUMBERING_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<w:numbering xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
<w:abstractNum w:abstractNumId=\"0\">\
<w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"bullet\"/><w:lvlText w:val=\"•\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"720\" w:hanging=\"360\"/></w:pPr><w:rPr><w:rFonts w:ascii=\"Symbol\" w:hAnsi=\"Symbol\" w:hint=\"default\"/></w:rPr></w:lvl>\
</w:abstractNum>\
<w:abstractNum w:abstractNumId=\"1\">\
<w:lvl w:ilvl=\"0\"><w:start w:val=\"1\"/><w:numFmt w:val=\"decimal\"/><w:lvlText w:val=\"%1.\"/><w:lvlJc w:val=\"left\"/><w:pPr><w:ind w:left=\"720\" w:hanging=\"360\"/></w:pPr></w:lvl>\
</w:abstractNum>\
<w:num w:numId=\"1\"><w:abstractNumId w:val=\"0\"/></w:num>\
<w:num w:numId=\"2\"><w:abstractNumId w:val=\"1\"/></w:num>\
</w:numbering>";

fn build_styles_xml(prof: &DocProfile) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
        <w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii=\"{f}\" w:hAnsi=\"{f}\" w:cs=\"{f}\"/><w:sz w:val=\"{sz}\"/><w:szCs w:val=\"{sz}\"/><w:color w:val=\"000000\"/></w:rPr></w:rPrDefault>\
        <w:pPrDefault><w:pPr><w:spacing w:after=\"120\" w:line=\"{ln}\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault></w:docDefaults>\
        <w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:keepNext/><w:outlineLvl w:val=\"0\"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Heading2\"><w:name w:val=\"heading 2\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:keepNext/><w:outlineLvl w:val=\"1\"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Heading3\"><w:name w:val=\"heading 3\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:keepNext/><w:outlineLvl w:val=\"2\"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>\
        <w:style w:type=\"paragraph\" w:styleId=\"Heading4\"><w:name w:val=\"heading 4\"/><w:basedOn w:val=\"Normal\"/><w:pPr><w:keepNext/><w:outlineLvl w:val=\"3\"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>\
        </w:styles>",
        f = xml_esc(prof.font_family),
        sz = prof.font_size_half_pt,
        ln = prof.line_spacing
    )
}

// DOCX Reader & Full Typographic Auditor (Paper, Margins, Fonts, Sizes, Spacing, Captions, Tables)
#[derive(Debug, Serialize)]
pub struct SectionInfo {
    pub index: usize,
    pub width_cm: f64,
    pub height_cm: f64,
    pub is_carta: bool,
    pub is_a4: bool,
    pub margins_cm: [f64; 4], // top, bottom, left, right
}

pub fn read_docx(path_str: &str, max_paragraphs: usize) -> Result<Value, String> {
    let f = File::open(path_str).map_err(|e| format!("No se pudo abrir {:?}: {}", path_str, e))?;
    let mut za = ZipArchive::new(f).map_err(|e| format!("DOCX/ZIP inválido: {}", e))?;

    let mut media_files = Vec::new();
    for i in 0..za.len() {
        if let Ok(entry) = za.by_index(i) {
            if entry.name().starts_with("word/media/") {
                media_files.push(entry.name().to_string());
            }
        }
    }

    let mut doc_xml = String::new();
    za.by_name("word/document.xml")
        .map_err(|_| "Falta word/document.xml".to_string())?
        .read_to_string(&mut doc_xml)
        .map_err(|e| e.to_string())?;

    let mut reader = Reader::from_str(&doc_xml);
    let mut paragraphs: Vec<Value> = Vec::new();
    let mut tables: Vec<Vec<Vec<String>>> = Vec::new();
    let mut in_p = false;
    let mut in_t = false;
    let mut in_tbl = false;
    let mut cur_p_text = String::new();
    let mut cur_p_style = String::new();
    let mut cur_tbl: Vec<Vec<String>> = Vec::new();
    let mut cur_row: Vec<String> = Vec::new();
    let mut cur_cell = String::new();
    let mut in_tc = false;
    let mut total_words: usize = 0;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let lname = local_name(e.name().as_ref());
                match lname.as_str() {
                    "tbl" => {
                        in_tbl = true;
                        cur_tbl = Vec::new();
                    }
                    "tr" if in_tbl => cur_row = Vec::new(),
                    "tc" if in_tbl => {
                        in_tc = true;
                        cur_cell.clear();
                    }
                    "p" => {
                        in_p = true;
                        cur_p_text.clear();
                        cur_p_style.clear();
                    }
                    "t" if in_p => in_t = true,
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                let lname = local_name(e.name().as_ref());
                if lname == "pStyle" && in_p {
                    if let Some(val) = attr_val(&e, "val") {
                        cur_p_style = val;
                    }
                } else if (lname == "br" || lname == "cr") && in_p {
                    cur_p_text.push('\n');
                }
            }
            Ok(Event::Text(t)) => {
                if in_t {
                    if let Ok(s) = t.unescape() {
                        cur_p_text.push_str(&s);
                    }
                }
            }
            Ok(Event::End(e)) => {
                let lname = local_name(e.name().as_ref());
                match lname.as_str() {
                    "t" => in_t = false,
                    "p" => {
                        in_p = false;
                        let trimmed = cur_p_text.trim();
                        if !trimmed.is_empty() {
                            total_words += trimmed.split_whitespace().count();
                            if in_tc {
                                if !cur_cell.is_empty() {
                                    cur_cell.push(' ');
                                }
                                cur_cell.push_str(trimmed);
                            } else if paragraphs.len() < max_paragraphs {
                                paragraphs.push(json!({
                                    "style": if cur_p_style.is_empty() { "Normal" } else { &cur_p_style },
                                    "text": trimmed
                                }));
                            }
                        }
                    }
                    "tc" if in_tbl => {
                        in_tc = false;
                        cur_row.push(cur_cell.trim().to_string());
                    }
                    "tr" if in_tbl => cur_tbl.push(std::mem::take(&mut cur_row)),
                    "tbl" => {
                        in_tbl = false;
                        tables.push(std::mem::take(&mut cur_tbl));
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("Error XML en document.xml: {}", e)),
            _ => {}
        }
    }

    Ok(json!({
        "ok": true,
        "path": path_str,
        "total_words": total_words,
        "paragraph_count_returned": paragraphs.len(),
        "table_count": tables.len(),
        "media_count": media_files.len(),
        "media_files": media_files,
        "paragraphs": paragraphs,
        "tables": tables.into_iter().take(20).collect::<Vec<_>>()
    }))
}

pub fn audit_docx(path_str: &str, profile_id: &str) -> Result<Value, String> {
    let target = get_profile(profile_id);
    let f = File::open(path_str).map_err(|e| format!("No se pudo abrir {:?}: {}", path_str, e))?;
    let mut za = ZipArchive::new(f).map_err(|e| format!("DOCX/ZIP corrupto: {}", e))?;

    let mut doc_xml = String::new();
    za.by_name("word/document.xml")
        .map_err(|_| "Falta word/document.xml".to_string())?
        .read_to_string(&mut doc_xml)
        .map_err(|e| e.to_string())?;

    let mut settings_xml = String::new();
    if let Ok(mut sf) = za.by_name("word/settings.xml") {
        let _ = sf.read_to_string(&mut settings_xml);
    }
    let has_update_fields_popup = settings_xml.contains("updateFields");

    // Parse default font/size from styles.xml
    let mut default_font = target.font_family.to_string();
    let mut default_sz = target.font_size_half_pt;
    if let Ok(mut stf) = za.by_name("word/styles.xml") {
        let mut st_xml = String::new();
        if stf.read_to_string(&mut st_xml).is_ok() {
            let mut r = Reader::from_str(&st_xml);
            let mut in_defaults = false;
            loop {
                match r.read_event() {
                    Ok(Event::Start(e)) => {
                        if local_name(e.name().as_ref()) == "docDefaults" {
                            in_defaults = true;
                        }
                    }
                    Ok(Event::End(e)) => {
                        if local_name(e.name().as_ref()) == "docDefaults" {
                            in_defaults = false;
                        }
                    }
                    Ok(Event::Empty(e)) if in_defaults => {
                        let ln = local_name(e.name().as_ref());
                        if ln == "rFonts" {
                            if let Some(a) = attr_val(&e, "ascii") {
                                default_font = a;
                            }
                        } else if ln == "sz" {
                            if let Some(v) = attr_val(&e, "val").and_then(|x| x.parse::<u32>().ok()) {
                                default_sz = v;
                            }
                        }
                    }
                    Ok(Event::Eof) => break,
                    _ => {}
                }
            }
        }
    }

    // Stream audit over word/document.xml
    let mut sections: Vec<SectionInfo> = Vec::new();
    let mut cur_sec_w = 0u32;
    let mut cur_sec_h = 0u32;
    let mut cur_sec_mar = [0u32; 4];
    let mut in_sect_pr = false;

    let mut font_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut size_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut spacing_counts: BTreeMap<String, usize> = BTreeMap::new();

    let mut total_tables = 0usize;
    let mut tables_with_header = 0usize;
    let mut rows_total = 0usize;
    let mut rows_cant_split = 0usize;
    let mut cur_tbl_has_hdr = false;
    let mut dark_fill_cells = 0usize;

    let mut in_p = false;
    let mut in_r = false;
    let mut in_t = false;
    let mut in_tbl = false;
    let mut cur_r_font: Option<String> = None;
    let mut cur_r_sz: Option<u32> = None;
    let mut cur_r_text = String::new();
    let mut cur_p_text = String::new();
    let mut cur_p_keep_next = false;
    let mut cur_p_style = String::new();
    let mut cur_p_has_drawing = false;

    let mut consecutive_empty = 0usize;
    let mut excessive_empty_blocks = 0usize;
    let mut manual_page_breaks = 0usize;
    let mut captions_without_keep_next = 0usize;
    let mut tabla_nums: Vec<u32> = Vec::new();
    let mut figura_nums: Vec<u32> = Vec::new();

    let mut rdr = Reader::from_str(&doc_xml);
    loop {
        match rdr.read_event() {
            Ok(Event::Start(e)) => {
                let ln = local_name(e.name().as_ref());
                match ln.as_str() {
                    "sectPr" => {
                        in_sect_pr = true;
                        cur_sec_w = 0;
                        cur_sec_h = 0;
                        cur_sec_mar = [0; 4];
                    }
                    "tbl" => {
                        in_tbl = true;
                        total_tables += 1;
                        cur_tbl_has_hdr = false;
                    }
                    "tr" if in_tbl => rows_total += 1,
                    "p" => {
                        in_p = true;
                        cur_p_text.clear();
                        cur_p_keep_next = false;
                        cur_p_style.clear();
                        cur_p_has_drawing = false;
                    }
                    "r" => {
                        in_r = true;
                        cur_r_font = None;
                        cur_r_sz = None;
                        cur_r_text.clear();
                    }
                    "t" if in_r => in_t = true,
                    "drawing" if in_p => cur_p_has_drawing = true,
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                let ln = local_name(e.name().as_ref());
                if in_sect_pr {
                    if ln == "pgSz" {
                        cur_sec_w = attr_val(&e, "w").and_then(|x| x.parse().ok()).unwrap_or(0);
                        cur_sec_h = attr_val(&e, "h").and_then(|x| x.parse().ok()).unwrap_or(0);
                    } else if ln == "pgMar" {
                        cur_sec_mar[0] = attr_val(&e, "top").and_then(|x| x.parse().ok()).unwrap_or(0);
                        cur_sec_mar[1] = attr_val(&e, "bottom").and_then(|x| x.parse().ok()).unwrap_or(0);
                        cur_sec_mar[2] = attr_val(&e, "left").and_then(|x| x.parse().ok()).unwrap_or(0);
                        cur_sec_mar[3] = attr_val(&e, "right").and_then(|x| x.parse().ok()).unwrap_or(0);
                    }
                } else if in_r {
                    if ln == "rFonts" {
                        if let Some(a) = attr_val(&e, "ascii").or_else(|| attr_val(&e, "hAnsi")) {
                            cur_r_font = Some(a);
                        }
                    } else if ln == "sz" {
                        cur_r_sz = attr_val(&e, "val").and_then(|x| x.parse().ok());
                    } else if ln == "br" && attr_val(&e, "type").as_deref() == Some("page") {
                        manual_page_breaks += 1;
                    }
                } else if in_p {
                    if ln == "keepNext" {
                        cur_p_keep_next = true;
                    } else if ln == "pStyle" {
                        if let Some(v) = attr_val(&e, "val") {
                            cur_p_style = v;
                        }
                    } else if ln == "spacing" {
                        if let Some(lv) = attr_val(&e, "line") {
                            *spacing_counts.entry(lv).or_insert(0) += 1;
                        }
                    }
                } else if in_tbl {
                    if ln == "tblHeader" {
                        cur_tbl_has_hdr = true;
                    } else if ln == "cantSplit" {
                        rows_cant_split += 1;
                    } else if ln == "shd" {
                        if let Some(fill) = attr_val(&e, "fill") {
                            if is_dark_hex(&fill) {
                                dark_fill_cells += 1;
                            }
                        }
                    }
                }
            }
            Ok(Event::Text(t)) if in_t => {
                if let Ok(s) = t.unescape() {
                    cur_r_text.push_str(&s);
                    cur_p_text.push_str(&s);
                }
            }
            Ok(Event::End(e)) => {
                let ln = local_name(e.name().as_ref());
                match ln.as_str() {
                    "t" => in_t = false,
                    "r" => {
                        in_r = false;
                        if !cur_r_text.trim().is_empty() {
                            let f_name = cur_r_font.clone().unwrap_or_else(|| default_font.clone());
                            let sz_val = cur_r_sz.unwrap_or(default_sz);
                            *font_counts.entry(f_name).or_insert(0) += 1;
                            *size_counts.entry(format!("{:.1}pt", sz_val as f64 / 2.0)).or_insert(0) += 1;
                        }
                    }
                    "p" => {
                        in_p = false;
                        let st = cur_p_text.trim();
                        if st.is_empty() && !cur_p_has_drawing {
                            consecutive_empty += 1;
                            if consecutive_empty == 2 {
                                excessive_empty_blocks += 1;
                            }
                        } else {
                            consecutive_empty = 0;
                            if !in_tbl {
                                if let Some(num) = parse_caption_num(st, "Tabla ") {
                                    tabla_nums.push(num);
                                    if !cur_p_keep_next {
                                        captions_without_keep_next += 1;
                                    }
                                } else if let Some(num) = parse_caption_num(st, "Figura ") {
                                    figura_nums.push(num);
                                    if !cur_p_keep_next {
                                        captions_without_keep_next += 1;
                                    }
                                }
                            }
                        }
                    }
                    "tbl" => {
                        in_tbl = false;
                        if cur_tbl_has_hdr {
                            tables_with_header += 1;
                        }
                    }
                    "sectPr" => {
                        in_sect_pr = false;
                        let wc = twips_to_cm(cur_sec_w);
                        let hc = twips_to_cm(cur_sec_h);
                        let is_carta = ((wc - 21.59).abs() < 0.1 && (hc - 27.94).abs() < 0.1)
                            || ((hc - 21.59).abs() < 0.1 && (wc - 27.94).abs() < 0.1);
                        let is_a4 = ((wc - 21.0).abs() < 0.1 && (hc - 29.7).abs() < 0.1)
                            || ((hc - 21.0).abs() < 0.1 && (wc - 29.7).abs() < 0.1);
                        sections.push(SectionInfo {
                            index: sections.len() + 1,
                            width_cm: wc,
                            height_cm: hc,
                            is_carta,
                            is_a4,
                            margins_cm: [
                                twips_to_cm(cur_sec_mar[0]),
                                twips_to_cm(cur_sec_mar[1]),
                                twips_to_cm(cur_sec_mar[2]),
                                twips_to_cm(cur_sec_mar[3]),
                            ],
                        });
                    }
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("Error XML auditando DOCX: {}", e)),
            _ => {}
        }
    }

    // Score & actionable issues
    let mut issues: Vec<String> = Vec::new();
    let mut score: i32 = 100;

    let want_w = twips_to_cm(target.page_w_twips);
    let want_h = twips_to_cm(target.page_h_twips);
    let want_m = [
        twips_to_cm(target.margin_top),
        twips_to_cm(target.margin_bottom),
        twips_to_cm(target.margin_left),
        twips_to_cm(target.margin_right),
    ];

    for sec in &sections {
        if (sec.width_cm - want_w).abs() > 0.15 || (sec.height_cm - want_h).abs() > 0.15 {
            issues.push(format!(
                "Sección {}: tamaño {}x{} cm difiere del perfil {} ({}x{} cm).",
                sec.index, sec.width_cm, sec.height_cm, target.id, want_w, want_h
            ));
            score -= 10;
        }
        if (0..4).any(|k| (sec.margins_cm[k] - want_m[k]).abs() > 0.15) {
            issues.push(format!(
                "Sección {}: márgenes {:?} cm difieren de {:?} cm.",
                sec.index, sec.margins_cm, want_m
            ));
            score -= 8;
        }
    }

    for (fn_name, cnt) in &font_counts {
        if !fn_name.eq_ignore_ascii_case(target.font_family) && *cnt > 0 {
            issues.push(format!(
                "Fuente mixta detectada: '{}' ({} fragmentos; perfil {} exige '{}').",
                fn_name, cnt, target.id, target.font_family
            ));
            score -= 10;
        }
    }
    let want_sz_label = format!("{:.1}pt", target.font_size_half_pt as f64 / 2.0);
    for (sz_l, cnt) in &size_counts {
        if sz_l != &want_sz_label && *cnt > 5 {
            issues.push(format!(
                "Tamaño distinto al estándar ({}): {} aparece {} veces.",
                want_sz_label, sz_l, cnt
            ));
            score -= 5;
        }
    }
    if captions_without_keep_next > 0 {
        issues.push(format!(
            "{} títulos de Tabla/Figura sin keepNext (pueden separarse de su tabla/imagen).",
            captions_without_keep_next
        ));
        score -= 8;
    }
    if total_tables > 0 && tables_with_header < total_tables {
        issues.push(format!(
            "{}/{} tablas sin encabezado repetible (tblHeader).",
            total_tables - tables_with_header,
            total_tables
        ));
        score -= 5;
    }
    if rows_total > 0 && rows_cant_split < rows_total {
        issues.push(format!(
            "{}/{} filas de tabla sin protección cantSplit.",
            rows_total - rows_cant_split,
            rows_total
        ));
        score -= 5;
    }
    if target.table_style == "apa7_formato7" && dark_fill_cells > 0 {
        issues.push(format!(
            "Detectadas {} celdas con relleno oscuro (en APA 7 Formato 7 las tablas deben ser blancas).",
            dark_fill_cells
        ));
        score -= 8;
    }
    if excessive_empty_blocks > 0 {
        issues.push(format!(
            "Detectados {} bloques de párrafos vacíos consecutivos (riesgo de páginas en blanco).",
            excessive_empty_blocks
        ));
        score -= 4;
    }
    if has_update_fields_popup {
        issues.push("settings.xml tiene updateFields activo (muestra ventana emergente al abrir en Word).".into());
        score -= 3;
    }
    if !is_sequential(&tabla_nums) {
        issues.push(format!("Numeración de Tablas no secuencial: {:?}", tabla_nums));
        score -= 8;
    }
    if !is_sequential(&figura_nums) {
        issues.push(format!("Numeración de Figuras no secuencial: {:?}", figura_nums));
        score -= 8;
    }

    let final_score = score.clamp(0, 100);
    Ok(json!({
        "ok": true,
        "path": path_str,
        "target_profile": target.id,
        "score": final_score,
        "passed": issues.is_empty(),
        "sections": sections,
        "fonts": font_counts,
        "sizes": size_counts,
        "line_spacings_240": spacing_counts,
        "tables": {
            "total": total_tables,
            "with_tblHeader": tables_with_header,
            "rows_total": rows_total,
            "rows_cantSplit": rows_cant_split,
            "dark_fill_cells": dark_fill_cells
        },
        "captions": {
            "tablas": tabla_nums,
            "figuras": figura_nums,
            "missing_keep_next": captions_without_keep_next
        },
        "pagination": {
            "excessive_empty_blocks": excessive_empty_blocks,
            "manual_page_breaks": manual_page_breaks,
            "update_fields_popup": has_update_fields_popup
        },
        "issues": issues
    }))
}

// DOCX Normalizer (Fixes page size, margins, fonts, sizes, line spacing, APA table rules)
pub fn normalize_docx(
    input_path: &str,
    output_path: &str,
    profile_id: &str,
    apa_tables: bool,
) -> Result<Value, String> {
    let prof = get_profile(profile_id);
    let in_file = File::open(input_path).map_err(|e| format!("No se pudo abrir {:?}: {}", input_path, e))?;
    let mut za = ZipArchive::new(in_file).map_err(|e| format!("DOCX/ZIP inválido: {}", e))?;

    let mut parts: HashMap<String, Vec<u8>> = HashMap::new();
    let mut names: Vec<String> = Vec::new();
    for i in 0..za.len() {
        let mut entry = za.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        names.push(name.clone());
        parts.insert(name, buf);
    }

    // Rewrite word/document.xml cleanly with quick-xml Writer
    if let Some(doc_bytes) = parts.get("word/document.xml") {
        let doc_str = String::from_utf8_lossy(doc_bytes);
        let rewritten = rewrite_document_xml(&doc_str, &prof, apa_tables)?;
        parts.insert("word/document.xml".to_string(), rewritten.into_bytes());
    }
    // Strip updateFields popup from settings.xml
    if let Some(set_bytes) = parts.get("word/settings.xml") {
        let s = String::from_utf8_lossy(set_bytes);
        let cleaned = s.replace("<w:updateFields w:val=\"true\"/>", "").replace("<w:updateFields/>", "");
        parts.insert("word/settings.xml".to_string(), cleaned.into_bytes());
    }

    let out_p = Path::new(output_path);
    if let Some(parent) = out_p.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let out_file = File::create(out_p).map_err(|e| format!("No se pudo escribir {:?}: {}", out_p, e))?;
    let mut zw = ZipWriter::new(out_file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for name in names {
        if let Some(data) = parts.get(&name) {
            zw.start_file(&name, opts).map_err(|e| e.to_string())?;
            zw.write_all(data).map_err(|e| e.to_string())?;
        }
    }
    zw.finish().map_err(|e| e.to_string())?;

    // Run audit immediately on the normalized file!
    let audit = audit_docx(output_path, profile_id)?;
    Ok(json!({
        "ok": true,
        "input_path": input_path,
        "output_path": output_path,
        "profile": prof.id,
        "apa_tables_applied": apa_tables,
        "post_audit": audit
    }))
}

fn rewrite_document_xml(xml: &str, prof: &DocProfile, apa_tables: bool) -> Result<String, String> {
    let mut reader = Reader::from_str(xml);
    let mut writer = Writer::new(Cursor::new(Vec::new()));
    let mut in_tr_pr = false;
    let mut tr_has_cant_split = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let ln = local_name(e.name().as_ref());
                if ln == "trPr" {
                    in_tr_pr = true;
                    tr_has_cant_split = false;
                }
                writer.write_event(Event::Start(e)).map_err(|e| e.to_string())?;
            }
            Ok(Event::Empty(e)) => {
                let ln = local_name(e.name().as_ref());
                match ln.as_str() {
                    "pgSz" => {
                        let mut ne = BytesStart::new("w:pgSz");
                        ne.push_attribute(("w:w", prof.page_w_twips.to_string().as_str()));
                        ne.push_attribute(("w:h", prof.page_h_twips.to_string().as_str()));
                        writer.write_event(Event::Empty(ne)).map_err(|e| e.to_string())?;
                    }
                    "pgMar" => {
                        let mut ne = BytesStart::new("w:pgMar");
                        ne.push_attribute(("w:top", prof.margin_top.to_string().as_str()));
                        ne.push_attribute(("w:right", prof.margin_right.to_string().as_str()));
                        ne.push_attribute(("w:bottom", prof.margin_bottom.to_string().as_str()));
                        ne.push_attribute(("w:left", prof.margin_left.to_string().as_str()));
                        ne.push_attribute(("w:header", "708"));
                        ne.push_attribute(("w:footer", "708"));
                        ne.push_attribute(("w:gutter", "0"));
                        writer.write_event(Event::Empty(ne)).map_err(|e| e.to_string())?;
                    }
                    "rFonts" => {
                        let mut ne = BytesStart::new("w:rFonts");
                        ne.push_attribute(("w:ascii", prof.font_family));
                        ne.push_attribute(("w:hAnsi", prof.font_family));
                        ne.push_attribute(("w:cs", prof.font_family));
                        writer.write_event(Event::Empty(ne)).map_err(|e| e.to_string())?;
                    }
                    "sz" => {
                        let mut ne = BytesStart::new("w:sz");
                        ne.push_attribute(("w:val", prof.font_size_half_pt.to_string().as_str()));
                        writer.write_event(Event::Empty(ne)).map_err(|e| e.to_string())?;
                    }
                    "szCs" => {
                        let mut ne = BytesStart::new("w:szCs");
                        ne.push_attribute(("w:val", prof.font_size_half_pt.to_string().as_str()));
                        writer.write_event(Event::Empty(ne)).map_err(|e| e.to_string())?;
                    }
                    "shd" if apa_tables => {
                        // Strip dark/colored shading in APA 7 Formato 7 tables
                        let mut ne = BytesStart::new("w:shd");
                        ne.push_attribute(("w:val", "clear"));
                        ne.push_attribute(("w:color", "auto"));
                        ne.push_attribute(("w:fill", "auto"));
                        writer.write_event(Event::Empty(ne)).map_err(|e| e.to_string())?;
                    }
                    "cantSplit" => {
                        if in_tr_pr {
                            tr_has_cant_split = true;
                        }
                        writer.write_event(Event::Empty(e)).map_err(|e| e.to_string())?;
                    }
                    _ => {
                        writer.write_event(Event::Empty(e)).map_err(|e| e.to_string())?;
                    }
                }
            }
            Ok(Event::End(e)) => {
                let ln = local_name(e.name().as_ref());
                if ln == "trPr" {
                    if !tr_has_cant_split {
                        writer
                            .write_event(Event::Empty(BytesStart::new("w:cantSplit")))
                            .map_err(|e| e.to_string())?;
                    }
                    in_tr_pr = false;
                }
                writer.write_event(Event::End(BytesEnd::new(std::str::from_utf8(e.name().as_ref()).unwrap_or(""))))
                    .map_err(|e| e.to_string())?;
            }
            Ok(Event::Eof) => break,
            Ok(ev) => writer.write_event(ev).map_err(|e| e.to_string())?,
            Err(e) => return Err(format!("Error reescribiendo XML: {}", e)),
        }
    }

    let bytes = writer.into_inner().into_inner();
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

// Helpers
pub fn local_name(qname: &[u8]) -> String {
    let s = std::str::from_utf8(qname).unwrap_or("");
    match s.rsplit_once(':') {
        Some((_, loc)) => loc.to_string(),
        None => s.to_string(),
    }
}

pub fn attr_val(e: &BytesStart, key: &str) -> Option<String> {
    for a in e.attributes().flatten() {
        let k = local_name(a.key.as_ref());
        if k.as_str() == key {
            if let Ok(v) = a.unescape_value() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn parse_caption_num(s: &str, prefix: &str) -> Option<u32> {
    let rest = s.strip_prefix(prefix)?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse::<u32>().ok()
    }
}

fn is_sequential(nums: &[u32]) -> bool {
    if nums.is_empty() {
        return true;
    }
    for (idx, &n) in nums.iter().enumerate() {
        if n != (idx as u32) + 1 {
            return false;
        }
    }
    true
}

fn is_dark_hex(hex: &str) -> bool {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 || h.eq_ignore_ascii_case("auto") || h.eq_ignore_ascii_case("ffffff") {
        return false;
    }
    if let (Ok(r), Ok(g), Ok(b)) = (
        u8::from_str_radix(&h[0..2], 16),
        u8::from_str_radix(&h[2..4], 16),
        u8::from_str_radix(&h[4..6], 16),
    ) {
        let luma = 0.299 * (r as f64) + 0.587 * (g as f64) + 0.114 * (b as f64);
        luma < 110.0
    } else {
        false
    }
}
