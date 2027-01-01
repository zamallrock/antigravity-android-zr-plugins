# PowerPoint Institutional Templates & Audit Reference

## Preserving University / Corporate Templates (`pptx_edit_template`)
1. Always inspect first using `pptx_read_audit` to see exact slide numbers, text, and any leftover default license notes (`CC BY-NC` / `Unknown author`).
2. Keep the original slide masters, headers, crests, and color identity untouched. Never paint dark navy bars over an institutional banner.
3. Respect safe content areas (`10.00" x 5.625"` 16:9 slide):
   - **Top-banner templates** (banner + logo at top `y <= 0.98"`): keep all injected tables/images within `x: 0.30..9.70`, `y: 1.10..5.40`.
   - **Right-stripe templates** (vertical curve + logo on right `x >= 8.45"`): keep all injected content strictly within `x: 0.16..8.28`, `y: 0.68..5.45` so nothing ever touches the crest.
4. For academic data tables on slides, set `apa_white: true` so PowerPoint renders crisp pure-white APA 7 tables with thin black horizontal lines (no default blue Accent-1 fills).
5. When aligning Defense Slides (`Specific Objectives` vs `Conclusions`), ensure Conclusions answer each Specific Objective 1-to-1 in plain, jargon-free language.
