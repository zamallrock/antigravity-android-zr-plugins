use serde::Serialize;

/// Complete typographic and layout specification for a document profile/template.
#[derive(Debug, Clone, Serialize)]
pub struct DocProfile {
    pub id: &'static str,
    pub name: &'static str,
    pub audience: &'static str,
    pub description: &'static str,
    pub page_name: &'static str,
    /// Page width in twips (1 inch = 1440 twips; Letter = 12240, A4 = 11906)
    pub page_w_twips: u32,
    /// Page height in twips (Letter = 15840, A4 = 16838)
    pub page_h_twips: u32,
    /// Margins in twips (2.54 cm = 1440 twips; 2.0 cm = 1134 twips; 1.9 cm = 1080 twips)
    pub margin_top: u32,
    pub margin_bottom: u32,
    pub margin_left: u32,
    pub margin_right: u32,
    pub font_family: &'static str,
    /// Body font size in half-points (12pt = 24, 11pt = 22, 10pt = 20)
    pub font_size_half_pt: u32,
    /// Line spacing in 240ths of a line (240 = 1.0, 276 = 1.15, 360 = 1.5, 480 = 2.0)
    pub line_spacing: u32,
    /// First-line body paragraph indent in twips (1.27 cm = 720 twips, 0 = none)
    pub first_line_indent: u32,
    /// Paragraph alignment: "left" or "both" (justified)
    pub body_align: &'static str,
    /// Table visual style: "apa7_formato7" (white + 3 black horizontal rules) or "clean_grid"
    pub table_style: &'static str,
    /// Header fill hex for non-APA styles (None for pure white APA 7)
    pub table_header_fill: Option<&'static str>,
    pub accent_hex: &'static str,
}

pub fn all_profiles() -> Vec<DocProfile> {
    vec![
        DocProfile {
            id: "apa7",
            name: "APA 7ma Edición (Carta)",
            audience: "Estudiantes, tesis, monografías, ensayos e investigación",
            description: "Hoja Carta (21,59 x 27,94 cm), márgenes 2,54 cm, Times New Roman 12 pt, interlineado doble (2,0), sangría 1,27 cm, tablas blancas Formato 7 (solo líneas horizontales negras) y figuras con Nota. protegidas contra saltos.",
            page_name: "Carta",
            page_w_twips: 12240,
            page_h_twips: 15840,
            margin_top: 1440,
            margin_bottom: 1440,
            margin_left: 1440,
            margin_right: 1440,
            font_family: "Times New Roman",
            font_size_half_pt: 24,
            line_spacing: 480,
            first_line_indent: 720,
            body_align: "both",
            table_style: "apa7_formato7",
            table_header_fill: None,
            accent_hex: "000000",
        },
        DocProfile {
            id: "apa7_a4",
            name: "APA 7ma Edición (A4 Internacional)",
            audience: "Estudiantes y universidades con papel A4",
            description: "Normas APA 7 en hoja A4 (21,0 x 29,7 cm), márgenes 2,54 cm, Times New Roman 12 pt, interlineado doble (2,0) y tablas blancas Formato 7.",
            page_name: "A4",
            page_w_twips: 11906,
            page_h_twips: 16838,
            margin_top: 1440,
            margin_bottom: 1440,
            margin_left: 1440,
            margin_right: 1440,
            font_family: "Times New Roman",
            font_size_half_pt: 24,
            line_spacing: 480,
            first_line_indent: 720,
            body_align: "both",
            table_style: "apa7_formato7",
            table_header_fill: None,
            accent_hex: "000000",
        },
        DocProfile {
            id: "ieee",
            name: "IEEE Técnico / Paper Científico",
            audience: "Ingeniería, informática y artículos científicos",
            description: "Hoja Carta, márgenes 1,9 cm, Times New Roman 10 pt, interlineado 1,15, tablas técnicas limpias y referencias numeradas.",
            page_name: "Carta",
            page_w_twips: 12240,
            page_h_twips: 15840,
            margin_top: 1080,
            margin_bottom: 1440,
            margin_left: 1080,
            margin_right: 1080,
            font_family: "Times New Roman",
            font_size_half_pt: 20,
            line_spacing: 276,
            first_line_indent: 360,
            body_align: "both",
            table_style: "apa7_formato7",
            table_header_fill: None,
            accent_hex: "000000",
        },
        DocProfile {
            id: "vancouver",
            name: "Vancouver (Ciencias de la Salud)",
            audience: "Medicina, enfermería, bioquímica y ciencias biomédicas",
            description: "Hoja Carta, márgenes 2,54 cm, Times New Roman 12 pt, interlineado 1,5, tablas blancas académicas y bibliografía numerada.",
            page_name: "Carta",
            page_w_twips: 12240,
            page_h_twips: 15840,
            margin_top: 1440,
            margin_bottom: 1440,
            margin_left: 1440,
            margin_right: 1440,
            font_family: "Times New Roman",
            font_size_half_pt: 24,
            line_spacing: 360,
            first_line_indent: 0,
            body_align: "both",
            table_style: "apa7_formato7",
            table_header_fill: None,
            accent_hex: "000000",
        },
        DocProfile {
            id: "docente",
            name: "Docente / Educativo (Exámenes, Rúbricas y Sílabos)",
            audience: "Profesores, catedráticos e instituciones educativas",
            description: "Hoja Carta, márgenes 2,0 cm, Calibri 11 pt, interlineado 1,15, encabezados claros y tablas con cuadrícula suave para exámenes, rúbricas y guías.",
            page_name: "Carta",
            page_w_twips: 12240,
            page_h_twips: 15840,
            margin_top: 1134,
            margin_bottom: 1134,
            margin_left: 1134,
            margin_right: 1134,
            font_family: "Calibri",
            font_size_half_pt: 22,
            line_spacing: 276,
            first_line_indent: 0,
            body_align: "left",
            table_style: "clean_grid",
            table_header_fill: Some("EEF2F7"),
            accent_hex: "1F4E79",
        },
        DocProfile {
            id: "corporativo",
            name: "Corporativo / Profesional (Informes, Cartas y CV)",
            audience: "Profesionales, emprendedores y empresas",
            description: "Hoja Carta, márgenes 2,54 cm, Calibri 11 pt, interlineado 1,15, tablas limpias ejecutivas con acento sutil, ideal para informes, propuestas y CV.",
            page_name: "Carta",
            page_w_twips: 12240,
            page_h_twips: 15840,
            margin_top: 1440,
            margin_bottom: 1440,
            margin_left: 1440,
            margin_right: 1440,
            font_family: "Calibri",
            font_size_half_pt: 22,
            line_spacing: 276,
            first_line_indent: 0,
            body_align: "left",
            table_style: "clean_grid",
            table_header_fill: Some("F2F5F9"),
            accent_hex: "1B365D",
        },
    ]
}

pub fn get_profile(id: &str) -> DocProfile {
    let key = id.trim().to_lowercase();
    all_profiles()
        .into_iter()
        .find(|p| p.id == key)
        .unwrap_or_else(|| all_profiles().into_iter().next().unwrap())
}

pub fn twips_to_cm(twips: u32) -> f64 {
    ((twips as f64) / 566.929133858 * 100.0).round() / 100.0
}
