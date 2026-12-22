use crate::docx_engine::{local_name, xml_esc};
use crate::img::{fit_emu, read_image_meta};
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

const EMU_PER_INCH: i64 = 914_400;
const SLIDE_W_EMU: i64 = 9_144_000; // 10.00 in (16:9 standard)
const SLIDE_H_EMU: i64 = 5_143_500; // 5.625 in

fn in_to_emu(v: f64) -> i64 {
    (v * (EMU_PER_INCH as f64)).round() as i64
}

#[derive(Debug, Deserialize)]
pub struct PptxTableSpec {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    #[serde(default = "default_true")]
    pub apa_white: bool,
    pub left_in: Option<f64>,
    pub top_in: Option<f64>,
    pub width_in: Option<f64>,
    pub row_height_in: Option<f64>,
    pub font_pt: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct PptxImageSpec {
    pub path: String,
    pub left_in: f64,
    pub top_in: f64,
    pub width_in: f64,
    pub height_in: f64,
}

#[derive(Debug, Deserialize)]
pub struct PptxSlideSpec {
    pub title: String,
    pub subtitle: Option<String>,
    #[serde(default)]
    pub bullets: Vec<String>,
    pub table: Option<PptxTableSpec>,
    pub image: Option<PptxImageSpec>,
    pub note_footer: Option<String>,
    #[serde(default)]
    pub is_cover: bool,
}

#[derive(Debug, Deserialize)]
pub struct PptxCreateSpec {
    pub output_path: String,
    /// "academico_verde" | "clasico_blanco" | "ejecutivo_azul" | "docente_claro"
    #[serde(default = "default_theme")]
    pub theme: String,
    pub slides: Vec<PptxSlideSpec>,
}

fn default_true() -> bool {
    true
}
fn default_theme() -> String {
    "academico_verde".to_string()
}

struct ThemeColors {
    banner_hex: &'static str,
    accent_hex: &'static str,
    title_on_banner_hex: &'static str,
    cover_bg_hex: &'static str,
    cover_text_hex: &'static str,
}

fn resolve_theme(name: &str) -> ThemeColors {
    match name.trim().to_lowercase().as_str() {
        "clasico_blanco" => ThemeColors {
            banner_hex: "FFFFFF",
            accent_hex: "111111",
            title_on_banner_hex: "111111",
            cover_bg_hex: "FFFFFF",
            cover_text_hex: "111111",
        },
        "ejecutivo_azul" => ThemeColors {
            banner_hex: "1B365D",
            accent_hex: "2B6CB0",
            title_on_banner_hex: "FFFFFF",
            cover_bg_hex: "1B365D",
            cover_text_hex: "FFFFFF",
        },
        "docente_claro" => ThemeColors {
            banner_hex: "1F4E79",
            accent_hex: "D97706",
            title_on_banner_hex: "FFFFFF",
            cover_bg_hex: "F7FAFC",
            cover_text_hex: "1F4E79",
        },
        _ => ThemeColors {
            // academico_verde (clean academic green & gold accent)
            banner_hex: "064E3B",
            accent_hex: "D97706",
            title_on_banner_hex: "FFFFFF",
            cover_bg_hex: "064E3B",
            cover_text_hex: "FFFFFF",
        },
    }
}

pub fn create_pptx(spec: &PptxCreateSpec) -> Result<Value, String> {
    if spec.slides.is_empty() {
        return Err("Se requiere al menos una diapositiva en 'slides'.".into());
    }
    let theme = resolve_theme(&spec.theme);
    let mut media_files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut slide_xmls: Vec<(String, String)> = Vec::new(); // (slide_xml, slide_rels_xml)

    for (si, sl) in spec.slides.iter().enumerate() {
        let mut sp_tree = String::from(
            "<p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>\
            <p:grpSpPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"0\" cy=\"0\"/><a:chOff x=\"0\" y=\"0\"/><a:chExt cx=\"0\" cy=\"0\"/></a:xfrm></p:grpSpPr>",
        );
        let mut next_id = 2u32;
        let mut slide_rels = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
            <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
            <Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout\" Target=\"../slideLayouts/slideLayout1.xml\"/>",
        );
        let mut next_rid = 2u32;

        if sl.is_cover {
            // Clean cover background + gold accent line + centered title/subtitle
            sp_tree.push_str(&rect_shape(next_id, 0, 0, SLIDE_W_EMU, SLIDE_H_EMU, theme.cover_bg_hex));
            next_id += 1;
            sp_tree.push_str(&rect_shape(next_id, in_to_emu(1.5), in_to_emu(3.45), in_to_emu(7.0), in_to_emu(0.05), theme.accent_hex));
            next_id += 1;
            sp_tree.push_str(&textbox_shape(
                next_id,
                in_to_emu(0.8),
                in_to_emu(1.5),
                in_to_emu(8.4),
                in_to_emu(1.8),
                &[(&sl.title, "Arial", 36.0, true, theme.cover_text_hex, "ctr")],
            ));
            next_id += 1;
            if let Some(sub) = &sl.subtitle {
                sp_tree.push_str(&textbox_shape(
                    next_id,
                    in_to_emu(1.0),
                    in_to_emu(3.65),
                    in_to_emu(8.0),
                    in_to_emu(1.2),
                    &[(sub, "Arial", 18.0, false, theme.cover_text_hex, "ctr")],
                ));
            }
        } else {
            // Top clean header banner + subtle thin accent bar
            sp_tree.push_str(&rect_shape(next_id, 0, 0, SLIDE_W_EMU, in_to_emu(0.82), theme.banner_hex));
            next_id += 1;
            sp_tree.push_str(&rect_shape(next_id, 0, in_to_emu(0.82), SLIDE_W_EMU, in_to_emu(0.05), theme.accent_hex));
            next_id += 1;
            sp_tree.push_str(&textbox_shape(
                next_id,
                in_to_emu(0.45),
                in_to_emu(0.12),
                in_to_emu(9.10),
                in_to_emu(0.60),
                &[(&sl.title, "Arial", 28.0, true, theme.title_on_banner_hex, "ctr")],
            ));
            next_id += 1;

            let mut content_top = 1.05;
            if let Some(sub) = &sl.subtitle {
                sp_tree.push_str(&textbox_shape(
                    next_id,
                    in_to_emu(0.45),
                    in_to_emu(1.00),
                    in_to_emu(9.10),
                    in_to_emu(0.42),
                    &[(sub, "Arial", 15.0, false, "222222", "ctr")],
                ));
                next_id += 1;
                content_top = 1.50;
            }

            if !sl.bullets.is_empty() {
                let w_in = if sl.image.is_some() { 4.80 } else { 9.00 };
                sp_tree.push_str(&bullets_textbox(
                    next_id,
                    in_to_emu(0.50),
                    in_to_emu(content_top),
                    in_to_emu(w_in),
                    in_to_emu(3.70),
                    &sl.bullets,
                    15.0,
                ));
                next_id += 1;
            }

            if let Some(tbl) = &sl.table {
                let l = tbl.left_in.unwrap_or(0.55);
                let t = tbl.top_in.unwrap_or(content_top + 0.05);
                let w = tbl.width_in.unwrap_or(8.90);
                let rh = tbl.row_height_in.unwrap_or(0.34);
                let fpt = tbl.font_pt.unwrap_or(11.5);
                sp_tree.push_str(&pptx_apa_table_xml(next_id, l, t, w, rh, fpt, &tbl.headers, &tbl.rows, tbl.apa_white));
                next_id += 1;
            }

            if let Some(img) = &sl.image {
                let meta = read_image_meta(Path::new(&img.path))?;
                let media_name = format!("image{}_{}.{}", si + 1, media_files.len() + 1, meta.ext);
                let rid = format!("rId{}", next_rid);
                let _ = next_rid;
                slide_rels.push_str(&format!(
                    "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"../media/{}\"/>",
                    rid, media_name
                ));
                let box_w = in_to_emu(img.width_in);
                let box_h = in_to_emu(img.height_in);
                let (ew, eh) = fit_emu(meta.width_px, meta.height_px, box_w, box_h);
                let px = in_to_emu(img.left_in) + (box_w - ew) / 2;
                let py = in_to_emu(img.top_in) + (box_h - eh) / 2;
                sp_tree.push_str(&pptx_picture_xml(next_id, &rid, px, py, ew, eh, &media_name));
                next_id += 1;
                media_files.push((media_name, meta.bytes));
            }

            if let Some(nf) = &sl.note_footer {
                sp_tree.push_str(&textbox_shape(
                    next_id,
                    in_to_emu(0.55),
                    in_to_emu(5.05),
                    in_to_emu(8.90),
                    in_to_emu(0.45),
                    &[(nf, "Times New Roman", 11.0, false, "333333", "l")],
                ));
            }
        }

        slide_rels.push_str("</Relationships>");
        let slide_xml = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
            <p:sld xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
            xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
            xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\
            <p:cSld><p:spTree>{}</p:spTree></p:cSld>\
            <p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sld>",
            sp_tree
        );
        slide_xmls.push((slide_xml, slide_rels));
    }

    // Build presentation.xml, rels, and Content_Types
    let mut sld_id_lst = String::new();
    let mut pres_rels = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
        <Relationship Id=\"rIdMaster\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster\" Target=\"slideMasters/slideMaster1.xml\"/>",
    );
    let mut ct_slides = String::new();

    for idx in 0..slide_xmls.len() {
        let n = idx + 1;
        sld_id_lst.push_str(&format!("<p:sldId id=\"{}\" r:id=\"rIdSlide{}\"/>", 256 + n, n));
        pres_rels.push_str(&format!(
            "<Relationship Id=\"rIdSlide{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide\" Target=\"slides/slide{}.xml\"/>",
            n, n
        ));
        ct_slides.push_str(&format!(
            "<Override PartName=\"/ppt/slides/slide{}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slide+xml\"/>",
            n
        ));
    }
    pres_rels.push_str("</Relationships>");

    let pres_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <p:presentation xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
        xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
        xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\
        <p:sldMasterIdLst><p:sldMasterId id=\"2147483648\" r:id=\"rIdMaster\"/></p:sldMasterIdLst>\
        <p:sldIdLst>{}</p:sldIdLst>\
        <p:sldSz cx=\"{}\" cy=\"{}\" type=\"screen16x9\"/>\
        <p:notesSz cx=\"6858000\" cy=\"9144000\"/>\
        </p:presentation>",
        sld_id_lst, SLIDE_W_EMU, SLIDE_H_EMU
    );

    let ct_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
        <Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
        <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
        <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
        <Default Extension=\"png\" ContentType=\"image/png\"/>\
        <Default Extension=\"jpeg\" ContentType=\"image/jpeg\"/>\
        <Default Extension=\"jpg\" ContentType=\"image/jpeg\"/>\
        <Override PartName=\"/ppt/presentation.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml\"/>\
        <Override PartName=\"/ppt/slideMasters/slideMaster1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideMaster+xml\"/>\
        <Override PartName=\"/ppt/slideLayouts/slideLayout1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.slideLayout+xml\"/>\
        <Override PartName=\"/ppt/theme/theme1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.theme+xml\"/>\
        {}</Types>",
        ct_slides
    );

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
    put("[Content_Types].xml", ct_xml.as_bytes())?;
    put("_rels/.rels", PPTX_ROOT_RELS.as_bytes())?;
    put("ppt/presentation.xml", pres_xml.as_bytes())?;
    put("ppt/_rels/presentation.xml.rels", pres_rels.as_bytes())?;
    put("ppt/slideMasters/slideMaster1.xml", SLIDE_MASTER_XML.as_bytes())?;
    put("ppt/slideMasters/_rels/slideMaster1.xml.rels", SLIDE_MASTER_RELS.as_bytes())?;
    put("ppt/slideLayouts/slideLayout1.xml", SLIDE_LAYOUT_XML.as_bytes())?;
    put("ppt/slideLayouts/_rels/slideLayout1.xml.rels", SLIDE_LAYOUT_RELS.as_bytes())?;
    put("ppt/theme/theme1.xml", PPTX_THEME_XML.as_bytes())?;
    for (idx, (sxml, srels)) in slide_xmls.iter().enumerate() {
        put(&format!("ppt/slides/slide{}.xml", idx + 1), sxml.as_bytes())?;
        put(&format!("ppt/slides/_rels/slide{}.xml.rels", idx + 1), srels.as_bytes())?;
    }
    for (mname, mbytes) in &media_files {
        put(&format!("ppt/media/{}", mname), mbytes)?;
    }
    zw.finish().map_err(|e| e.to_string())?;

    let fsize = fs::metadata(out_p).map(|m| m.len()).unwrap_or(0);
    Ok(json!({
        "ok": true,
        "output_path": spec.output_path,
        "bytes": fsize,
        "theme": spec.theme,
        "slide_count": slide_xmls.len(),
        "embedded_images": media_files.len()
    }))
}

// Template-Preserving PPTX Editor (Surgical text replace + APA table/image injection)
#[derive(Debug, Deserialize)]
pub struct TextReplacement {
    pub slide: Option<usize>, // 1-based; None = all slides
    pub find: String,
    pub replace: String,
}

#[derive(Debug, Deserialize)]
pub struct PptxInjectTable {
    pub slide: usize, // 1-based
    pub table: PptxTableSpec,
}

#[derive(Debug, Deserialize)]
pub struct PptxInjectImage {
    pub slide: usize, // 1-based
    pub image: PptxImageSpec,
}

#[derive(Debug, Deserialize)]
pub struct PptxEditTemplateSpec {
    pub template_path: String,
    pub output_path: String,
    #[serde(default)]
    pub replacements: Vec<TextReplacement>,
    #[serde(default)]
    pub inject_tables: Vec<PptxInjectTable>,
    #[serde(default)]
    pub inject_images: Vec<PptxInjectImage>,
}

/// Surgically edits an existing institutional PPTX template preserving 100% of masters, logos, and backgrounds.
pub fn edit_pptx_template(spec: &PptxEditTemplateSpec) -> Result<Value, String> {
    let f = File::open(&spec.template_path).map_err(|e| format!("No se pudo abrir plantilla {:?}: {}", spec.template_path, e))?;
    let mut za = ZipArchive::new(f).map_err(|e| format!("PPTX/ZIP inválido: {}", e))?;

    let mut parts: HashMap<String, Vec<u8>> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for i in 0..za.len() {
        let mut e = za.by_index(i).map_err(|err| err.to_string())?;
        let nm = e.name().to_string();
        let mut buf = Vec::new();
        e.read_to_end(&mut buf).map_err(|err| err.to_string())?;
        order.push(nm.clone());
        parts.insert(nm, buf);
    }

    let mut replacements_applied = 0usize;
    let mut tables_injected = 0usize;
    let mut images_injected = 0usize;

    // 1. Apply surgical text replacements
    for rep in &spec.replacements {
        for (name, bytes) in parts.iter_mut() {
            if !name.starts_with("ppt/slides/slide") || !name.ends_with(".xml") {
                continue;
            }
            let snum: usize = name
                .trim_start_matches("ppt/slides/slide")
                .trim_end_matches(".xml")
                .parse()
                .unwrap_or(0);
            if let Some(target_s) = rep.slide {
                if snum != target_s {
                    continue;
                }
            }
            let txt = String::from_utf8_lossy(bytes).to_string();
            let esc_find = xml_esc(&rep.find);
            if txt.contains(&esc_find) {
                let updated = txt.replace(&esc_find, &xml_esc(&rep.replace));
                *bytes = updated.into_bytes();
                replacements_applied += 1;
            }
        }
    }

    // 2. Inject pure-white APA tables cleanly before </p:spTree>
    let mut shape_id_seed = 9000u32;
    for inj in &spec.inject_tables {
        let slide_key = format!("ppt/slides/slide{}.xml", inj.slide);
        if let Some(bytes) = parts.get_mut(&slide_key) {
            let txt = String::from_utf8_lossy(bytes).to_string();
            if let Some(pos) = txt.rfind("</p:spTree>") {
                let t = &inj.table;
                let tbl_xml = pptx_apa_table_xml(
                    shape_id_seed,
                    t.left_in.unwrap_or(0.6),
                    t.top_in.unwrap_or(1.4),
                    t.width_in.unwrap_or(8.2),
                    t.row_height_in.unwrap_or(0.32),
                    t.font_pt.unwrap_or(11.0),
                    &t.headers,
                    &t.rows,
                    t.apa_white,
                );
                shape_id_seed += 1;
                let mut merged = String::with_capacity(txt.len() + tbl_xml.len());
                merged.push_str(&txt[..pos]);
                merged.push_str(&tbl_xml);
                merged.push_str(&txt[pos..]);
                *bytes = merged.into_bytes();
                tables_injected += 1;
            }
        }
    }

    // 3. Inject aspect-fit images cleanly into target slides
    for (idx, inj) in spec.inject_images.iter().enumerate() {
        let slide_key = format!("ppt/slides/slide{}.xml", inj.slide);
        let rels_key = format!("ppt/slides/_rels/slide{}.xml.rels", inj.slide);
        if !parts.contains_key(&slide_key) {
            continue;
        }
        let meta = read_image_meta(Path::new(&inj.image.path))?;
        let media_name = format!("zr_inj_{}_{}.{}", inj.slide, idx + 1, meta.ext);
        let media_key = format!("ppt/media/{}", media_name);
        let rid = format!("rIdZr{}", idx + 100);

        parts.insert(media_key.clone(), meta.bytes);
        order.push(media_key);

        if let Some(rb) = parts.get_mut(&rels_key) {
            let rtxt = String::from_utf8_lossy(rb).to_string();
            if let Some(pos) = rtxt.rfind("</Relationships>") {
                let rel_tag = format!(
                    "<Relationship Id=\"{}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"../media/{}\"/>",
                    rid, media_name
                );
                let mut nr = String::with_capacity(rtxt.len() + rel_tag.len());
                nr.push_str(&rtxt[..pos]);
                nr.push_str(&rel_tag);
                nr.push_str(&rtxt[pos..]);
                *rb = nr.into_bytes();
            }
        }

        if let Some(sb) = parts.get_mut(&slide_key) {
            let stxt = String::from_utf8_lossy(sb).to_string();
            if let Some(pos) = stxt.rfind("</p:spTree>") {
                let bw = in_to_emu(inj.image.width_in);
                let bh = in_to_emu(inj.image.height_in);
                let (ew, eh) = fit_emu(meta.width_px, meta.height_px, bw, bh);
                let px = in_to_emu(inj.image.left_in) + (bw - ew) / 2;
                let py = in_to_emu(inj.image.top_in) + (bh - eh) / 2;
                let pic_xml = pptx_picture_xml(shape_id_seed, &rid, px, py, ew, eh, &media_name);
                shape_id_seed += 1;
                let mut ns = String::with_capacity(stxt.len() + pic_xml.len());
                ns.push_str(&stxt[..pos]);
                ns.push_str(&pic_xml);
                ns.push_str(&stxt[pos..]);
                *sb = ns.into_bytes();
                images_injected += 1;
            }
        }
    }

    let out_p = Path::new(&spec.output_path);
    if let Some(parent) = out_p.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }
    let out_f = File::create(out_p).map_err(|e| e.to_string())?;
    let mut zw = ZipWriter::new(out_f);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for name in order {
        if let Some(data) = parts.get(&name) {
            zw.start_file(&name, opts).map_err(|e| e.to_string())?;
            zw.write_all(data).map_err(|e| e.to_string())?;
        }
    }
    zw.finish().map_err(|e| e.to_string())?;

    Ok(json!({
        "ok": true,
        "template_path": spec.template_path,
        "output_path": spec.output_path,
        "replacements_applied": replacements_applied,
        "tables_injected": tables_injected,
        "images_injected": images_injected
    }))
}

/// Inspect and audit any .pptx file (slide count, text per slide, watermarks/CC BY-NC detection).
pub fn read_audit_pptx(path_str: &str) -> Result<Value, String> {
    let f = File::open(path_str).map_err(|e| format!("No se pudo abrir {:?}: {}", path_str, e))?;
    let mut za = ZipArchive::new(f).map_err(|e| format!("PPTX/ZIP inválido: {}", e))?;

    let mut slide_entries: Vec<(usize, String)> = Vec::new();
    let mut media_count = 0usize;
    for i in 0..za.len() {
        if let Ok(entry) = za.by_index(i) {
            let nm = entry.name().to_string();
            if nm.starts_with("ppt/slides/slide") && nm.ends_with(".xml") {
                if let Ok(n) = nm.trim_start_matches("ppt/slides/slide").trim_end_matches(".xml").parse::<usize>() {
                    slide_entries.push((n, nm));
                }
            } else if nm.starts_with("ppt/media/") {
                media_count += 1;
            }
        }
    }
    slide_entries.sort_by_key(|x| x.0);

    let mut slides_out = Vec::new();
    let mut issues = Vec::new();
    for (num, nm) in &slide_entries {
        let mut xml = String::new();
        if let Ok(mut sf) = za.by_name(nm) {
            let _ = sf.read_to_string(&mut xml);
        }
        let mut rdr = Reader::from_str(&xml);
        let mut in_t = false;
        let mut texts: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut table_count = 0usize;
        let mut pic_count = 0usize;

        loop {
            match rdr.read_event() {
                Ok(Event::Start(e)) => {
                    let ln = local_name(e.name().as_ref());
                    if ln == "t" {
                        in_t = true;
                        cur.clear();
                    } else if ln == "tbl" {
                        table_count += 1;
                    } else if ln == "pic" {
                        pic_count += 1;
                    }
                }
                Ok(Event::Text(t)) if in_t => {
                    if let Ok(u) = t.unescape() {
                        cur.push_str(&u);
                    }
                }
                Ok(Event::End(e)) => {
                    if local_name(e.name().as_ref()) == "t" {
                        in_t = false;
                        let st = cur.trim();
                        if !st.is_empty() {
                            texts.push(st.to_string());
                        }
                    }
                }
                Ok(Event::Eof) => break,
                _ => {}
            }
        }

        let joined = texts.join(" | ");
        if joined.to_lowercase().contains("cc by-nc") || joined.to_lowercase().contains("autor desconocido") {
            issues.push(format!("Diapositiva {}: contiene nota de licencia por defecto ('CC BY-NC / Autor desconocido').", num));
        }
        if texts.is_empty() && pic_count == 0 && table_count == 0 {
            issues.push(format!("Diapositiva {}: vacía (sin texto, imágenes ni tablas).", num));
        }
        slides_out.push(json!({
            "slide": num,
            "pictures": pic_count,
            "tables": table_count,
            "text_preview": joined.chars().take(240).collect::<String>()
        }));
    }

    Ok(json!({
        "ok": true,
        "path": path_str,
        "slide_count": slide_entries.len(),
        "media_count": media_count,
        "passed": issues.is_empty(),
        "issues": issues,
        "slides": slides_out
    }))
}

// PPTX XML Building Blocks
fn rect_shape(id: u32, x: i64, y: i64, cx: i64, cy: i64, fill_hex: &str) -> String {
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Rect{id}\"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>\
        <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
        <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>\
        <a:solidFill><a:srgbClr val=\"{f}\"/></a:solidFill><a:ln><a:noFill/></a:ln></p:spPr></p:sp>",
        id = id,
        x = x,
        y = y,
        cx = cx,
        cy = cy,
        f = fill_hex
    )
}

fn textbox_shape(id: u32, x: i64, y: i64, cx: i64, cy: i64, lines: &[(&str, &str, f64, bool, &str, &str)]) -> String {
    let mut ps = String::new();
    for (txt, font, pt, bold, col, algn) in lines {
        let sz = (*pt * 100.0).round() as u32;
        let b = if *bold { "1" } else { "0" };
        ps.push_str(&format!(
            "<a:p><a:pPr algn=\"{algn}\"/><a:r><a:rPr lang=\"es-BO\" sz=\"{sz}\" b=\"{b}\">\
            <a:solidFill><a:srgbClr val=\"{col}\"/></a:solidFill><a:latin typeface=\"{f}\"/></a:rPr>\
            <a:t>{t}</a:t></a:r></a:p>",
            algn = algn,
            sz = sz,
            b = b,
            col = col,
            f = xml_esc(font),
            t = xml_esc(txt)
        ));
    }
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"TextBox{id}\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>\
        <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
        <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>\
        <p:txBody><a:bodyPr wrap=\"square\" anchor=\"ctr\"/><a:lstStyle/>{ps}</p:txBody></p:sp>",
        id = id,
        x = x,
        y = y,
        cx = cx,
        cy = cy,
        ps = ps
    )
}

fn bullets_textbox(id: u32, x: i64, y: i64, cx: i64, cy: i64, bullets: &[String], pt: f64) -> String {
    let sz = (pt * 100.0).round() as u32;
    let mut ps = String::new();
    for b in bullets {
        ps.push_str(&format!(
            "<a:p><a:pPr algn=\"l\" marL=\"228600\" indent=\"-171450\"><a:spcAft><a:spcPts val=\"600\"/></a:spcAft></a:pPr>\
            <a:r><a:rPr lang=\"es-BO\" sz=\"{sz}\" b=\"0\"><a:solidFill><a:srgbClr val=\"111111\"/></a:solidFill><a:latin typeface=\"Arial\"/></a:rPr>\
            <a:t>•  {t}</a:t></a:r></a:p>",
            sz = sz,
            t = xml_esc(b)
        ));
    }
    format!(
        "<p:sp><p:nvSpPr><p:cNvPr id=\"{id}\" name=\"Bullets{id}\"/><p:cNvSpPr txBox=\"1\"/><p:nvPr/></p:nvSpPr>\
        <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm>\
        <a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom><a:noFill/></p:spPr>\
        <p:txBody><a:bodyPr wrap=\"square\" anchor=\"t\"/><a:lstStyle/>{ps}</p:txBody></p:sp>",
        id = id,
        x = x,
        y = y,
        cx = cx,
        cy = cy,
        ps = ps
    )
}

fn pptx_apa_table_xml(
    id: u32,
    left_in: f64,
    top_in: f64,
    width_in: f64,
    row_h_in: f64,
    font_pt: f64,
    headers: &[String],
    rows: &[Vec<String>],
    apa_white: bool,
) -> String {
    let ncols = headers.len().max(rows.iter().map(|r| r.len()).max().unwrap_or(1)).max(1);
    let total_rows = rows.len() + if headers.is_empty() { 0 } else { 1 };
    let cx = in_to_emu(width_in);
    let rh = in_to_emu(row_h_in);
    let cy = rh * (total_rows.max(1) as i64);
    let cw = cx / (ncols as i64);
    let sz = (font_pt * 100.0).round() as u32;

    let ln_solid = "<a:ln w=\"9525\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"><a:solidFill><a:srgbClr val=\"000000\"/></a:solidFill><a:prstDash val=\"solid\"/></a:ln>";
    let ln_none = "<a:ln><a:noFill/></a:ln>";
    let make_tc = |txt: &str, bold: bool, top_rule: bool, bot_rule: bool, fill: Option<&str>| -> String {
        let ln_t = if top_rule { ln_solid.replace("<a:ln", "<a:lnT").replace("</a:ln>", "</a:lnT>") } else { ln_none.replace("<a:ln", "<a:lnT").replace("</a:ln>", "</a:lnT>") };
        let ln_b = if bot_rule { ln_solid.replace("<a:ln", "<a:lnB").replace("</a:ln>", "</a:lnB>") } else { ln_none.replace("<a:ln", "<a:lnB").replace("</a:ln>", "</a:lnB>") };
        let fill_xml = match fill {
            Some(hex) => format!("<a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>", hex),
            None => "<a:noFill/>".to_string(),
        };
        let b = if bold { "1" } else { "0" };
        format!(
            "<a:tc><a:txBody><a:bodyPr/><a:lstStyle/><a:p><a:pPr algn=\"l\"/>\
            <a:r><a:rPr lang=\"es-BO\" sz=\"{sz}\" b=\"{b}\"><a:solidFill><a:srgbClr val=\"000000\"/></a:solidFill><a:latin typeface=\"Times New Roman\"/></a:rPr>\
            <a:t>{t}</a:t></a:r></a:p></a:txBody>\
            <a:tcPr marL=\"45720\" marR=\"45720\" marT=\"19050\" marB=\"19050\" anchor=\"ctr\">\
            <a:lnL><a:noFill/></a:lnL><a:lnR><a:noFill/></a:lnR>{ln_t}{ln_b}{fill_xml}</a:tcPr></a:tc>",
            sz = sz,
            b = b,
            t = xml_esc(txt),
            ln_t = ln_t,
            ln_b = ln_b,
            fill_xml = fill_xml
        )
    };

    let mut trs = String::new();
    if !headers.is_empty() {
        let fill = if apa_white { None } else { Some("EEF2F7") };
        trs.push_str(&format!("<a:tr h=\"{}\">", rh));
        for ci in 0..ncols {
            let txt = headers.get(ci).map(|s| s.as_str()).unwrap_or("");
            trs.push_str(&make_tc(txt, true, true, true, fill));
        }
        trs.push_str("</a:tr>");
    }
    for (ri, r) in rows.iter().enumerate() {
        let is_last = ri + 1 == rows.len();
        trs.push_str(&format!("<a:tr h=\"{}\">", rh));
        for ci in 0..ncols {
            let txt = r.get(ci).map(|s| s.as_str()).unwrap_or("");
            trs.push_str(&make_tc(txt, false, false, is_last, None));
        }
        trs.push_str("</a:tr>");
    }

    let grid: String = (0..ncols).map(|_| format!("<a:gridCol w=\"{}\"/>", cw)).collect();
    format!(
        "<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id=\"{id}\" name=\"Table{id}\"/><p:cNvGraphicFramePr><a:graphicFrameLocks noGrp=\"1\"/></p:cNvGraphicFramePr><p:nvPr/></p:nvGraphicFramePr>\
        <p:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></p:xfrm>\
        <a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/table\">\
        <a:tbl><a:tblPr firstRow=\"0\" bandRow=\"0\"/><a:tblGrid>{grid}</a:tblGrid>{trs}</a:tbl>\
        </a:graphicData></a:graphic></p:graphicFrame>",
        id = id,
        x = in_to_emu(left_in),
        y = in_to_emu(top_in),
        cx = cx,
        cy = cy,
        grid = grid,
        trs = trs
    )
}

fn pptx_picture_xml(id: u32, rid: &str, x: i64, y: i64, cx: i64, cy: i64, name: &str) -> String {
    format!(
        "<p:pic><p:nvPicPr><p:cNvPr id=\"{id}\" name=\"{nm}\"/><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr>\
        <p:blipFill><a:blip r:embed=\"{rid}\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill>\
        <p:spPr><a:xfrm><a:off x=\"{x}\" y=\"{y}\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>",
        id = id,
        nm = xml_esc(name),
        rid = rid,
        x = x,
        y = y,
        cx = cx,
        cy = cy
    )
}

const PPTX_ROOT_RELS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"ppt/presentation.xml\"/>\
</Relationships>";

const SLIDE_MASTER_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<p:sldMaster xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\">\
<p:cSld><p:bg><p:bgPr><a:solidFill><a:srgbClr val=\"FFFFFF\"/></a:solidFill><a:effectLst/></p:bgPr></p:bg>\
<p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>\
<p:clrMap bg1=\"lt1\" tx1=\"dk1\" bg2=\"lt2\" tx2=\"dk2\" accent1=\"accent1\" accent2=\"accent2\" accent3=\"accent3\" accent4=\"accent4\" accent5=\"accent5\" accent6=\"accent6\" hlink=\"hlink\" folHlink=\"folHlink\"/>\
<p:sldLayoutIdLst><p:sldLayoutId id=\"2147483649\" r:id=\"rId1\"/></p:sldLayoutIdLst></p:sldMaster>";

const SLIDE_MASTER_RELS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideLayout\" Target=\"../slideLayouts/slideLayout1.xml\"/>\
<Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/theme\" Target=\"../theme/theme1.xml\"/>\
</Relationships>";

const SLIDE_LAYOUT_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<p:sldLayout xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:p=\"http://schemas.openxmlformats.org/presentationml/2006/main\" type=\"blank\">\
<p:cSld name=\"Blank\"><p:spTree><p:nvGrpSpPr><p:cNvPr id=\"1\" name=\"\"/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld>\
<p:clrMapOvr><a:masterClrMapping/></p:clrMapOvr></p:sldLayout>";

const SLIDE_LAYOUT_RELS: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/slideMaster\" Target=\"../slideMasters/slideMaster1.xml\"/>\
</Relationships>";

const PPTX_THEME_XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<a:theme xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" name=\"ZROfficeTheme\">\
<a:themeElements>\
<a:clrScheme name=\"ZR\"><a:dk1><a:srgbClr val=\"000000\"/></a:dk1><a:lt1><a:srgbClr val=\"FFFFFF\"/></a:lt1>\
<a:dk2><a:srgbClr val=\"1F2937\"/></a:dk2><a:lt2><a:srgbClr val=\"F3F4F6\"/></a:lt2>\
<a:accent1><a:srgbClr val=\"064E3B\"/></a:accent1><a:accent2><a:srgbClr val=\"D97706\"/></a:accent2>\
<a:accent3><a:srgbClr val=\"1F4E79\"/></a:accent3><a:accent4><a:srgbClr val=\"2E7D32\"/></a:accent4>\
<a:accent5><a:srgbClr val=\"4B5563\"/></a:accent5><a:accent6><a:srgbClr val=\"6B7280\"/></a:accent6>\
<a:hlink><a:srgbClr val=\"1565C0\"/></a:hlink><a:folHlink><a:srgbClr val=\"6A1B9A\"/></a:folHlink></a:clrScheme>\
<a:fontScheme name=\"ZR\"><a:majorFont><a:latin typeface=\"Arial\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont>\
<a:minorFont><a:latin typeface=\"Times New Roman\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont></a:fontScheme>\
<a:fmtScheme name=\"ZR\"><a:fillStyleLst><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:fillStyleLst>\
<a:lnStyleLst><a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:ln><a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:ln><a:ln w=\"9525\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:ln></a:lnStyleLst>\
<a:effectStyleLst><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle><a:effectStyle><a:effectLst/></a:effectStyle></a:effectStyleLst>\
<a:bgFillStyleLst><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill></a:bgFillStyleLst></a:fmtScheme>\
</a:themeElements></a:theme>";
