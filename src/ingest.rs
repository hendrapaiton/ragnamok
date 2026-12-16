//! PDF text extraction (Fase 1).
//!
//! Two modes over the same crate (D8/D20; benchmark evidence in PROGRESS.md
//! Log sesi 2026-12-15: vs `pdftotext -layout` oracle recall on 3 corpus
//! files, pdf-extract 0.999-1.000 vs lopdf 0.936-0.941 and 0 words on GOTO):
//!
//! - [`read_pdf`]: plain per-page text via `pdf_extract::extract_text_by_pages`.
//! - [`read_pdf_columns`]: coordinate-based columns via a custom
//!   `pdf_extract::OutputDev` — glyphs are collected with positions, split at
//!   the widest empty vertical gutter near the page middle, and rendered
//!   column by column (bilingual reports interleave otherwise).

use anyhow::{Context, Result};
use pdf_extract::{MediaBox, OutputDev, OutputError, Transform};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Text of one PDF page. `page` is 1-based.
pub struct PageText {
    pub page: u32,
    pub text: String,
}

/// Extract plain text per page.
pub fn read_pdf(path: &Path) -> Result<Vec<PageText>> {
    let pages = pdf_extract::extract_text_by_pages(path)
        .with_context(|| format!("extracting text from {}", path.display()))?;
    Ok(pages
        .into_iter()
        .enumerate()
        .map(|(i, text)| PageText {
            page: (i + 1) as u32,
            text,
        })
        .collect())
}

/// One glyph (character event) with its rendered position, used by the
/// column extractor and by the pure rendering tests.
struct Glyph {
    x: f64,
    y: f64,
    x_end: f64,
    font_size: f64,
    text: String,
}

/// Collects glyph positions page by page (mirrors the flip transform used
/// by pdf-extract's own `PlainTextOutput`).
struct ColumnCollector {
    flip: Transform,
    pages: Vec<Vec<Glyph>>,
    widths: Vec<f64>,
    current: Vec<Glyph>,
}

impl ColumnCollector {
    fn new() -> Self {
        ColumnCollector {
            flip: euclid::Transform2D::identity(),
            pages: Vec::new(),
            widths: Vec::new(),
            current: Vec::new(),
        }
    }
}

impl OutputDev for ColumnCollector {
    fn begin_page(
        &mut self,
        _page_num: u32,
        media_box: &MediaBox,
        _art_box: Option<(f64, f64, f64, f64)>,
    ) -> std::result::Result<(), OutputError> {
        self.flip =
            euclid::Transform2D::row_major(1., 0., 0., -1., 0., media_box.ury - media_box.lly);
        self.widths.push((media_box.urx - media_box.llx).abs());
        self.current.clear();
        Ok(())
    }

    fn end_page(&mut self) -> std::result::Result<(), OutputError> {
        self.pages.push(std::mem::take(&mut self.current));
        Ok(())
    }

    fn output_character(
        &mut self,
        trm: &Transform,
        width: f64,
        _spacing: f64,
        font_size: f64,
        ch: &str,
    ) -> std::result::Result<(), OutputError> {
        let position = trm.post_transform(&self.flip);
        let v = trm.transform_vector(euclid::vec2(font_size, font_size));
        let fs = (v.x * v.y).sqrt().abs();
        let (x, y) = (position.m31, position.m32);
        self.current.push(Glyph {
            x,
            y,
            x_end: x + width * fs,
            font_size: fs,
            text: ch.to_string(),
        });
        Ok(())
    }

    fn begin_word(&mut self) -> std::result::Result<(), OutputError> {
        Ok(())
    }

    fn end_word(&mut self) -> std::result::Result<(), OutputError> {
        Ok(())
    }

    fn end_line(&mut self) -> std::result::Result<(), OutputError> {
        Ok(())
    }
}

/// Whether a document qualifies for the selective OCR fallback (D38):
/// short (<10 pages) and extraction practically empty (<10 words). Longer
/// text-less PDFs are isolated as failures instead — no mass OCR.
pub fn ocr_fallback_needed(pages: &[PageText]) -> bool {
    let words: usize = pages
        .iter()
        .map(|p| p.text.split_whitespace().count())
        .sum();
    pages.len() < 10 && words < 10
}

/// OCR every page of a PDF: render pages with `pdftoppm`, then run
/// `tesseract` per page (Indonesian+English when the `ind` data is
/// installed, English otherwise).
pub fn ocr_pdf(path: &Path) -> Result<Vec<PageText>> {
    use std::process::Command;
    for tool in ["pdftoppm", "tesseract"] {
        if Command::new("which")
            .arg(tool)
            .output()
            .map(|o| !o.status.success())
            .unwrap_or(true)
        {
            anyhow::bail!(
                "OCR fallback needs `{tool}` on PATH (install poppler-utils / tesseract-ocr)"
            );
        }
    }
    let langs_out = Command::new("tesseract")
        .arg("--list-langs")
        .output()
        .context("listing tesseract languages")?;
    let langs = String::from_utf8_lossy(&langs_out.stdout);
    let lang = if langs.lines().any(|l| l.trim() == "ind") {
        "ind+eng"
    } else {
        "eng"
    };
    let stem = format!(
        "ragnamok-ocr-{}-{}",
        std::process::id(),
        hash_hex(path.to_string_lossy().as_bytes())
    );
    let dir = std::env::temp_dir().join(stem);
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let prefix = dir.join("page");
    let rendered = (|| {
        let status = Command::new("pdftoppm")
            .args(["-png", "-r", "200"])
            .arg(path)
            .arg(&prefix)
            .status()
            .with_context(|| format!("rendering pages of {}", path.display()))?;
        if !status.success() {
            anyhow::bail!("pdftoppm failed for {}", path.display());
        }
        let mut pngs: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
            .with_context(|| format!("listing {}", dir.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
            .collect();
        pngs.sort();
        let mut pages = Vec::new();
        for (i, png) in pngs.iter().enumerate() {
            let out = Command::new("tesseract")
                .arg(png)
                .args(["stdout", "-l", lang])
                .output()
                .with_context(|| format!("OCR {}", png.display()))?;
            if !out.status.success() {
                anyhow::bail!("tesseract failed on {}", png.display());
            }
            pages.push(PageText {
                page: (i + 1) as u32,
                text: String::from_utf8_lossy(&out.stdout).into_owned(),
            });
        }
        Ok(pages)
    })();
    let _ = std::fs::remove_dir_all(&dir);
    rendered
}

/// Production extraction for chunking: mixed plain/columns, with the
/// selective OCR fallback (D38) when extraction comes back near-empty on
/// a short document.
pub fn extract_pages_for_chunking(path: &Path) -> Result<Vec<PageText>> {
    let pages = read_pdf_mixed(path)?;
    if ocr_fallback_needed(&pages) {
        let ocr = ocr_pdf(path)?;
        let ocr_words: usize = ocr.iter().map(|p| p.text.split_whitespace().count()).sum();
        let orig_words: usize = pages
            .iter()
            .map(|p| p.text.split_whitespace().count())
            .sum();
        if ocr_words > orig_words {
            return Ok(ocr);
        }
    }
    Ok(pages)
}

/// Extract text per page with columns rendered sequentially (left column
/// first, then the right column) instead of interleaved by reading order.
pub fn read_pdf_columns(path: &Path) -> Result<Vec<PageText>> {
    let doc =
        pdf_extract::Document::load(path).with_context(|| format!("opening {}", path.display()))?;
    let mut collector = ColumnCollector::new();
    pdf_extract::output_doc(&doc, &mut collector)
        .with_context(|| format!("extracting columns from {}", path.display()))?;
    Ok(collector
        .pages
        .into_iter()
        .enumerate()
        .map(|(i, glyphs)| {
            let width = collector.widths.get(i).copied().unwrap_or(0.0);
            PageText {
                page: (i + 1) as u32,
                text: render_page(&glyphs, width),
            }
        })
        .collect())
}

/// Fraction of whitespace tokens that look numeric: at least one digit and
/// no letters (digits plus separators/brackets only). Table pages in
/// financial statements score high; prose pages score near zero.
pub fn numeric_ratio(text: &str) -> f64 {
    let toks: Vec<&str> = text.split_whitespace().collect();
    if toks.is_empty() {
        return 0.0;
    }
    let numeric = toks
        .iter()
        .filter(|t| {
            let mut has_digit = false;
            let mut ok = true;
            for c in t.chars() {
                if c.is_ascii_digit() {
                    has_digit = true;
                } else if !matches!(c, '.' | ',' | '(' | ')' | '-' | ':' | '%') {
                    ok = false;
                    break;
                }
            }
            has_digit && ok
        })
        .count();
    numeric as f64 / toks.len() as f64
}

/// Mixed extraction (Fase 8/D35): plain text for table pages (numeric
/// ratio >= `threshold`), coordinate columns everywhere else.
pub fn read_pdf_mixed_with(path: &Path, threshold: f64) -> Result<Vec<PageText>> {
    let plain_texts: Vec<String> = read_pdf(path)?.into_iter().map(|p| p.text).collect();
    let columns = read_pdf_columns(path)?;
    Ok(columns
        .into_iter()
        .enumerate()
        .map(|(i, col)| {
            let plain = plain_texts.get(i).map(String::as_str).unwrap_or("");
            if numeric_ratio(plain) >= threshold {
                PageText {
                    page: col.page,
                    text: plain.to_string(),
                }
            } else {
                col
            }
        })
        .collect())
}

/// Mixed extraction with the adopted `TABLE_NUMERIC_RATIO` threshold.
pub fn read_pdf_mixed(path: &Path) -> Result<Vec<PageText>> {
    read_pdf_mixed_with(path, TABLE_NUMERIC_RATIO)
}

/// Maximum chunk size in characters (D33).
pub const MAX_CHARS: usize = 500;

/// Chunker algorithm version (D31/D19): bump whenever chunking changes so
/// manifest entries built by older logic are reprocessed on sync.
/// v2 (Fase 7): title comes from the company name (`PT … Tbk`) when present.
/// v3 (Fase 8): per-page extraction selection (plain for table pages).
/// v4 (D42): company title truncated to the `PT … Tbk` span.
pub const CHUNKER_VERSION: u32 = 4;

/// Numeric-token ratio at or above which a page counts as a table page and
/// uses plain extraction. D35's sweep adopted 0.08 on the old pipeline;
/// the Fase 8 re-sweep on this chunker/tokenizer measured best BM25 MRR
/// at 0.12 (0.15: 0.268, 0.12: 0.292, 0.08: 0.286; columns-only: 0.233).
pub const TABLE_NUMERIC_RATIO: f64 = 0.12;

/// One chunk of a document with its provenance metadata (contract in
/// `docs/01-architecture.md`).
#[derive(Clone, Serialize, Deserialize)]
pub struct Chunk {
    /// Stable FNV-1a hash (D19), hex-encoded.
    pub chunk_id: String,
    /// Path relative to the corpus root (Fase 6 manifest fills this;
    /// Fase 2 CLI passes the file name).
    pub doc_id: String,
    /// Cover title when detected, else the file name.
    pub title: String,
    /// Original file name.
    pub file: String,
    /// 1-based page number.
    pub page: u32,
    /// Heading in effect for this chunk, when detected.
    pub section: Option<String>,
    /// Original chunk text.
    pub text: String,
}

impl Chunk {
    /// Text actually embedded/searched: metadata prefix + chunk text, so a
    /// bare table fragment still names its document and section (D4/D42).
    pub fn embedded_text(&self) -> String {
        format!(
            "[{} | {} | {}] {}",
            self.doc_id,
            self.title,
            self.section.as_deref().unwrap_or("-"),
            self.text
        )
    }
}

/// FNV-1a 64-bit hash. Explicit instead of `DefaultHasher`, whose output is
/// not guaranteed stable across compiler versions (D19).
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Stable hex digest of arbitrary bytes (file content hashing for the
/// Fase 6 manifest sync; same FNV-1a as chunk ids, D19/D31).
pub fn hash_hex(bytes: &[u8]) -> String {
    format!("{:016x}", fnv1a64(bytes))
}

/// Title from the cover (Fase 7/D33): prefer the issuing company name — a
/// line mentioning `PT … Tbk` — because retrieval prefixes carrying the
/// company name match questions that name the issuer. Truncate right after
/// `Tbk` when trailing text follows on the same line. Fallbacks: a
/// "Laporan Keuangan" line, then the first reasonably long alphabetic
/// line, then the file name.
pub fn extract_title(pages: &[PageText], fallback: &str) -> String {
    if let Some(first) = pages.first() {
        let lines: Vec<&str> = first
            .text
            .lines()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .collect();
        for t in lines.iter().take(20) {
            let lower = t.to_lowercase();
            if lower.contains("tbk")
                && (lower.contains("pt ") || lower.trim_start().starts_with("pt"))
            {
                // Keep only the company span: from "PT" to "Tbk" (cover
                // letters prefix lines like "Dokumen ini merupakan ...").
                let start = lower.find("pt ").unwrap_or(0);
                let end = lower.find("tbk").map(|i| i + 3).unwrap_or(t.len());
                if let Some(span) = t.get(start..end) {
                    return span.trim().to_string();
                }
                return t.to_string();
            }
        }
        if let Some(t) = lines
            .iter()
            .take(15)
            .find(|t| t.to_lowercase().contains("laporan keuangan"))
        {
            return t.to_string();
        }
        if let Some(t) = lines
            .iter()
            .find(|t| t.chars().count() >= 10 && t.chars().any(|c| c.is_alphabetic()))
        {
            return t.to_string();
        }
    }
    fallback.to_string()
}

/// Letter-tracked headings arrive as one letter per fragment (docs/02
/// pitfall 1). When most tokens are single characters, the line is one
/// tracked heading: join it back without spaces.
fn join_spaced_letters(line: &str) -> String {
    let toks: Vec<&str> = line.split_whitespace().collect();
    if toks.len() >= 4 {
        let single = toks.iter().filter(|t| t.chars().count() == 1).count();
        if single * 100 >= toks.len() * 60 {
            return toks.concat();
        }
    }
    line.to_string()
}

/// A heading line is short, does not end like a sentence, and is mostly
/// uppercase letters.
fn is_heading(line: &str) -> bool {
    let t = line.trim();
    let len = t.chars().count();
    if !(3..=80).contains(&len) || t.ends_with(['.', ',', ';']) {
        return false;
    }
    let alpha: Vec<char> = t.chars().filter(|c| c.is_alphabetic()).collect();
    if alpha.len() < 3 {
        return false;
    }
    let upper = alpha.iter().filter(|c| c.is_uppercase()).count();
    upper * 10 >= alpha.len() * 7
}

/// Split an overlong line into `MAX_CHARS` character pieces.
fn split_long_line(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    if chars.len() <= MAX_CHARS {
        return vec![line.to_string()];
    }
    chars
        .chunks(MAX_CHARS)
        .map(|c| c.iter().collect())
        .collect()
}

/// Fallback chunking (structure detection failed for a page): sliding
/// windows of `MAX_CHARS` characters with 100 characters of overlap.
fn sliding_window_chunks(text: &str) -> Vec<String> {
    const STEP: usize = MAX_CHARS - 100;
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0;
    loop {
        let end = (start + MAX_CHARS).min(chars.len());
        out.push(chars[start..end].iter().collect());
        if end == chars.len() {
            break;
        }
        start += STEP;
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn make_chunk(
    chunks: &mut Vec<Chunk>,
    occurrence: &mut std::collections::HashMap<(u32, String), usize>,
    doc_id: &str,
    title: &str,
    file: &str,
    page: u32,
    section: &Option<String>,
    text: String,
) {
    if text.trim().is_empty() {
        return;
    }
    let sec_key = section.clone().unwrap_or_default();
    let entry = occurrence.entry((page, sec_key.clone())).or_insert(0);
    let idx = *entry;
    *entry += 1;
    let hash_input = format!("{doc_id}\0{page}\0{sec_key}\0{idx}\0{text}");
    chunks.push(Chunk {
        chunk_id: format!("{:016x}", fnv1a64(hash_input.as_bytes())),
        doc_id: doc_id.to_string(),
        title: title.to_string(),
        file: file.to_string(),
        page,
        section: section.clone(),
        text,
    });
}

/// Generic chunker (D31): pack lines up to `MAX_CHARS`, flush at detected
/// headings (which also become the running `section`) and at page ends.
/// Pages whose structure yields nothing fall back to sliding windows.
pub fn chunk_document(doc_id: &str, title: &str, file: &str, pages: &[PageText]) -> Vec<Chunk> {
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut occurrence: std::collections::HashMap<(u32, String), usize> =
        std::collections::HashMap::new();
    let mut section: Option<String> = None;

    for page in pages {
        let before = chunks.len();
        let mut cur = String::new();
        let mut cur_chars = 0usize;
        for raw_line in page.text.lines() {
            let line = join_spaced_letters(raw_line.trim());
            if line.is_empty() {
                continue;
            }
            if is_heading(&line) {
                if !cur.is_empty() {
                    make_chunk(
                        &mut chunks,
                        &mut occurrence,
                        doc_id,
                        title,
                        file,
                        page.page,
                        &section,
                        std::mem::take(&mut cur),
                    );
                    cur_chars = 0;
                }
                section = Some(line.clone());
            }
            for piece in split_long_line(&line) {
                let add = piece.chars().count();
                if !cur.is_empty() && cur_chars + 1 + add > MAX_CHARS {
                    make_chunk(
                        &mut chunks,
                        &mut occurrence,
                        doc_id,
                        title,
                        file,
                        page.page,
                        &section,
                        std::mem::take(&mut cur),
                    );
                    cur_chars = 0;
                }
                if !cur.is_empty() {
                    cur.push('\n');
                    cur_chars += 1;
                }
                cur.push_str(&piece);
                cur_chars += add;
            }
        }
        if !cur.is_empty() {
            make_chunk(
                &mut chunks,
                &mut occurrence,
                doc_id,
                title,
                file,
                page.page,
                &section,
                cur,
            );
        }
        if chunks.len() == before && !page.text.trim().is_empty() {
            for window in sliding_window_chunks(&page.text) {
                make_chunk(
                    &mut chunks,
                    &mut occurrence,
                    doc_id,
                    title,
                    file,
                    page.page,
                    &section,
                    window,
                );
            }
        }
    }
    chunks
}

/// Extract (columns) and chunk every PDF in a corpus directory, sorted by
/// file name. `doc_id` is the file name for now; the Fase 6 manifest makes
/// it the path relative to the corpus root.
pub fn chunk_corpus_dir(dir: &Path) -> Result<Vec<Chunk>> {
    let mut pdfs: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .with_context(|| format!("reading corpus dir {}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pdf")))
        .collect();
    pdfs.sort();
    let mut out = Vec::new();
    for path in &pdfs {
        let file = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let pages = extract_pages_for_chunking(path)
            .with_context(|| format!("extracting {}", path.display()))?;
        let title = extract_title(&pages, &file);
        out.extend(chunk_document(&file, &title, &file, &pages));
    }
    Ok(out)
}

// ---- XBRL instances (Fase 9, D37): *_Instance.zip -> structured facts ----

/// Period of an XBRL context. `start` is `None` for instants.
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct XbrlPeriod {
    pub start: Option<String>,
    pub end: String,
    pub dimensioned: bool,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct XbrlFact {
    /// Local concept name, e.g. `Assets`, `ProfitLoss` (prefix stripped).
    pub concept: String,
    /// Raw value text from the instance (integer string for money facts).
    pub value: String,
    pub unit_ref: String,
    pub decimals: Option<String>,
    pub period: XbrlPeriod,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct XbrlDocument {
    /// Zip path relative to the corpus root.
    pub doc_id: String,
    /// Instance file name inside the zip (e.g. `instance.xbrl`).
    pub instance_file: String,
    /// DEI entity name (e.g. `PT Bank Central Asia Tbk.`).
    pub entity_name: String,
    pub facts: Vec<XbrlFact>,
}

fn xml_local_name(qname: &str) -> String {
    match qname.rsplit_once(':') {
        Some((_, local)) => local.to_string(),
        None => qname.to_string(),
    }
}

fn xml_attr(e: &quick_xml::events::BytesStart<'_>, key: &str) -> Option<String> {
    e.try_get_attribute(key)
        .ok()
        .flatten()
        .map(|a| a.value.into_owned())
}

#[derive(Default)]
struct CtxBuild {
    start: Option<String>,
    end: Option<String>,
    dimensioned: bool,
}

/// Parse one XBRL instance document (streaming, no DOM). Returns the DEI
/// entity name and the monetary facts (elements carrying both `contextRef`
/// and `unitRef`), each resolved to its period; dimensioned contexts are
/// flagged so the router can ignore them.
pub fn parse_xbrl_bytes(xml: &[u8]) -> Result<(String, Vec<XbrlFact>)> {
    use quick_xml::events::Event;
    use std::collections::HashMap;

    let mut reader = quick_xml::Reader::from_reader(std::io::Cursor::new(xml));
    reader.config_mut().trim_text(true);

    let mut contexts: HashMap<String, CtxBuild> = HashMap::new();
    let mut pending: Vec<(String, String, String, Option<String>, String)> = Vec::new();
    let mut entity_name = String::new();

    let mut current_ctx: Option<(String, CtxBuild)> = None;
    let mut in_period = false;
    // Capture state: ("entity"|"fact"|"instant"|"start"|"end", extra...)
    let mut capture: Option<String> = None;
    let mut fact_buf: Option<(String, String, String, Option<String>)> = None;

    let mut buf: Vec<u8> = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Eof) => break,
            Ok(Event::Start(e)) => {
                let name = xml_local_name(e.name().as_ref());
                if name == "context" {
                    let id = xml_attr(&e, "id").unwrap_or_default();
                    current_ctx = Some((id, CtxBuild::default()));
                    in_period = false;
                } else if let Some((_, ctx)) = current_ctx.as_mut() {
                    match name.as_str() {
                        "period" => in_period = true,
                        "scenario" | "segment" => ctx.dimensioned = true,
                        "instant" if in_period => capture = Some("instant".to_string()),
                        "startDate" if in_period => capture = Some("start".to_string()),
                        "endDate" if in_period => capture = Some("end".to_string()),
                        _ => {}
                    }
                } else if name == "EntityName" {
                    if xml_attr(&e, "contextRef").is_some() {
                        capture = Some("entity".to_string());
                    }
                } else if let (Some(ctx_ref), Some(unit_ref)) =
                    (xml_attr(&e, "contextRef"), xml_attr(&e, "unitRef"))
                {
                    let decimals = xml_attr(&e, "decimals");
                    fact_buf = Some((name.clone(), ctx_ref, unit_ref, decimals));
                    capture = Some("fact".to_string());
                }
            }
            Ok(Event::Text(e)) => {
                let text: String = (*e).to_owned();
                match capture.as_deref() {
                    Some("entity") => {
                        if entity_name.is_empty() {
                            entity_name = text.trim().to_string();
                        }
                    }
                    Some("instant") | Some("start") | Some("end") => {
                        if let Some((_, ctx)) = current_ctx.as_mut() {
                            match capture.as_deref() {
                                Some("instant") => ctx.end = Some(text.trim().to_string()),
                                Some("start") => ctx.start = Some(text.trim().to_string()),
                                _ => ctx.end = Some(text.trim().to_string()),
                            }
                        }
                    }
                    Some("fact") => {
                        if let Some((concept, ctx_ref, unit_ref, decimals)) = fact_buf.take() {
                            pending.push((
                                concept,
                                ctx_ref,
                                text.trim().to_string(),
                                decimals,
                                unit_ref,
                            ));
                        }
                    }
                    _ => {}
                }
                capture = None;
            }
            Ok(Event::End(e)) => {
                let name = xml_local_name(e.name().as_ref());
                match name.as_str() {
                    "period" => in_period = false,
                    "context" => {
                        if let Some((id, ctx)) = current_ctx.take() {
                            contexts.insert(id, ctx);
                        }
                        in_period = false;
                    }
                    _ => {}
                }
                if capture.is_some() {
                    capture = None;
                }
            }
            Ok(_) => {}
            Err(e) => {
                return Err(anyhow::anyhow!("parsing XBRL XML: {e}"));
            }
        }
    }

    let mut facts = Vec::new();
    for (concept, ctx_ref, value, decimals, unit_ref) in pending {
        let Some(ctx) = contexts.get(&ctx_ref) else {
            continue;
        };
        let Some(end) = &ctx.end else { continue };
        facts.push(XbrlFact {
            concept,
            value,
            unit_ref,
            decimals,
            period: XbrlPeriod {
                start: ctx.start.clone(),
                end: end.clone(),
                dimensioned: ctx.dimensioned,
            },
        });
    }
    Ok((entity_name, facts))
}

/// Read a `*_Instance.zip`, parse its instance document, and wrap the
/// result with corpus-relative identity for citations.
pub fn read_xbrl_zip(path: &Path, doc_id: &str) -> Result<XbrlDocument> {
    use std::io::Read as _;
    let bytes = std::fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .with_context(|| format!("opening zip {}", path.display()))?;
    let mut chosen: Option<(usize, String)> = None;
    for i in 0..archive.len() {
        let name = archive.by_index(i)?.name().to_string();
        let base = name.rsplit('/').next().unwrap_or(&name).to_string();
        if base.eq_ignore_ascii_case("instance.xbrl") {
            chosen = Some((i, base));
            break;
        }
        if base.to_lowercase().ends_with(".xbrl") && chosen.is_none() {
            chosen = Some((i, base));
        }
    }
    let (idx, instance_file) =
        chosen.with_context(|| format!("no .xbrl entry in {}", path.display()))?;
    let mut xml = Vec::new();
    archive
        .by_index(idx)?
        .read_to_end(&mut xml)
        .with_context(|| format!("reading {instance_file} in {}", path.display()))?;
    let (entity_name, facts) = parse_xbrl_bytes(&xml)
        .with_context(|| format!("parsing {instance_file} in {}", path.display()))?;
    Ok(XbrlDocument {
        doc_id: doc_id.to_string(),
        instance_file,
        entity_name,
        facts,
    })
}

/// Find the widest empty vertical band near the page middle. Returns its
/// center x coordinate, or `None` when no gutter of at least 20pt exists.
fn find_gutter(glyphs: &[Glyph], page_width: f64) -> Option<f64> {
    if page_width <= 0.0 || glyphs.is_empty() {
        return None;
    }
    const BIN: f64 = 4.0;
    let n_bins = (page_width / BIN).ceil() as usize;
    let mut occupied = vec![false; n_bins];
    for g in glyphs {
        let lo = (g.x / BIN).floor().max(0.0) as usize;
        let hi = ((g.x_end / BIN).ceil() as usize).min(n_bins.saturating_sub(1));
        for bin in occupied.iter_mut().take(hi + 1).skip(lo) {
            *bin = true;
        }
    }
    let lo_bin = (n_bins as f64 * 0.15) as usize;
    let hi = ((n_bins as f64 * 0.85) as usize).min(n_bins.saturating_sub(1));
    let mut best: Option<(usize, usize)> = None;
    let mut run_start: Option<usize> = None;
    for (i, &occ) in occupied.iter().enumerate().take(hi + 1).skip(lo_bin) {
        if occ {
            if let Some(start) = run_start.take() {
                let len = i - start;
                if best.is_none_or(|(bs, _)| len > bs) {
                    best = Some((start, i));
                }
            }
        } else if run_start.is_none() {
            run_start = Some(i);
        }
    }
    if let Some(start) = run_start {
        let end = hi + 1;
        let len = end - start;
        if best.is_none_or(|(bs, _)| len > bs) {
            best = Some((start, end));
        }
    }
    let (start, end) = best?;
    if (end - start) as f64 * BIN < 20.0 {
        return None;
    }
    Some((start + end) as f64 * BIN / 2.0)
}

/// Render glyphs sorted top-to-bottom, left-to-right, with a space wherever
/// the horizontal gap exceeds a quarter of the font size. Pure function.
fn render_lines(glyphs: &[Glyph]) -> String {
    let mut sorted: Vec<&Glyph> = glyphs.iter().collect();
    sorted.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));

    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut line_y = 0.0;
    let mut prev_end: Option<f64> = None;
    for g in sorted {
        let tol = (g.font_size * 0.6).max(1.5);
        if prev_end.is_some() && (g.y - line_y).abs() > tol {
            lines.push(cur.trim_end().to_string());
            cur = String::new();
            prev_end = None;
        }
        if prev_end.is_none() {
            line_y = g.y;
        }
        if let Some(end) = prev_end {
            if g.x - end > g.font_size * 0.25 {
                cur.push(' ');
            }
        }
        cur.push_str(&g.text);
        prev_end = Some(g.x_end);
    }
    if !cur.trim().is_empty() {
        lines.push(cur.trim_end().to_string());
    }
    lines
        .into_iter()
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Render one page: left column glyphs first (if a gutter exists), then the
/// right column. Pure function over collected glyphs.
fn render_page(glyphs: &[Glyph], page_width: f64) -> String {
    match find_gutter(glyphs, page_width) {
        None => render_lines(glyphs),
        Some(center) => {
            let (left, right): (Vec<Glyph>, Vec<Glyph>) = glyphs
                .iter()
                .map(|g| Glyph {
                    x: g.x,
                    y: g.y,
                    x_end: g.x_end,
                    font_size: g.font_size,
                    text: g.text.clone(),
                })
                .partition(|g| (g.x + g.x_end) / 2.0 < center);
            let l = render_lines(&left);
            let r = render_lines(&right);
            match (l.is_empty(), r.is_empty()) {
                (true, _) => r,
                (_, true) => l,
                _ => format!("{l}\n{r}"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn glyph(x: f64, y: f64, ch: &str) -> Glyph {
        Glyph {
            x,
            y,
            x_end: x + 6.0,
            font_size: 10.0,
            text: ch.to_string(),
        }
    }

    fn text_at(glyphs: &mut Vec<Glyph>, x: f64, y: f64, s: &str) {
        let mut cx = x;
        for a in s.chars() {
            glyphs.push(glyph(cx, y, &a.to_string()));
            cx += 6.0;
        }
    }

    #[test]
    fn columns_render_sequentially_not_interleaved() {
        // Two lines left (x=50), two lines right (x=350), page 500 wide:
        // widest empty gutter sits between the columns.
        let mut glyphs = Vec::new();
        text_at(&mut glyphs, 50.0, 100.0, "LEFTONE");
        text_at(&mut glyphs, 350.0, 100.0, "RIGHTONE");
        text_at(&mut glyphs, 50.0, 115.0, "LEFTTWO");
        text_at(&mut glyphs, 350.0, 115.0, "RIGHTTWO");
        let rendered = render_page(&glyphs, 500.0);
        let pos = |s: &str| rendered.find(s).expect("fragment present");
        assert!(pos("LEFTONE") < pos("RIGHTONE"));
        assert!(pos("LEFTTWO") < pos("RIGHTONE"), "left column fully first");
        assert!(pos("RIGHTONE") < pos("RIGHTTWO"));
    }

    #[test]
    fn single_column_renders_lines_in_order() {
        let mut glyphs = Vec::new();
        text_at(&mut glyphs, 50.0, 100.0, "FIRSTLINE");
        text_at(&mut glyphs, 50.0, 115.0, "SECONDLINE");
        // Fill every 4pt bin across the middle so no gutter qualifies.
        let mut x = 100.0;
        while x < 400.0 {
            glyphs.push(glyph(x, 300.0, "x"));
            x += 4.0;
        }
        let rendered = render_page(&glyphs, 500.0);
        assert!(rendered.find("FIRSTLINE") < rendered.find("SECONDLINE"));
    }

    fn corpus_pdfs() -> Vec<PathBuf> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/IDX_Financial_Statements");
        let mut pdfs: Vec<PathBuf> = std::fs::read_dir(&dir)
            .expect("corpus dir readable")
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pdf")))
            .collect();
        pdfs.sort();
        pdfs
    }

    fn normalized(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Fase 1 criterion: every corpus PDF reads without panic, page numbers
    /// are sequential from 1, and each document yields real text.
    #[test]
    fn all_corpus_pdfs_read_without_panic() {
        let pdfs = corpus_pdfs();
        assert_eq!(pdfs.len(), 8, "default corpus must hold 8 PDFs");
        for pdf in &pdfs {
            let pages = read_pdf(pdf).expect("plain extraction succeeds");
            assert!(!pages.is_empty(), "{}: no pages", pdf.display());
            for (i, p) in pages.iter().enumerate() {
                assert_eq!(p.page, (i + 1) as u32, "{}: page numbering", pdf.display());
            }
            let words: usize = pages
                .iter()
                .map(|p| p.text.split_whitespace().count())
                .sum();
            assert!(
                words > 10,
                "{}: suspiciously little text ({words})",
                pdf.display()
            );
        }
    }

    /// Fase 1 criterion (D17/D21): golden facts from docs/05-eval.md are
    /// present in the extracted text of their source documents
    /// (whitespace-normalized, per docs/02 pitfall 4).
    #[test]
    fn golden_facts_present_in_extracted_text() {
        let cases: [(&str, &str); 7] = [
            ("BBCA_FinancialStatement-2025-I.pdf", "1,533,763,445"), // Q1
            ("BBCA_Lapkeu_Mar25.pdf", "14.146.990"),                 // Q2
            ("TLKM_FS_Bahasa_Q1_2025.pdf", "299.546"),               // Q3
            ("GOTO_LKFS_31Mar2025.pdf", "43,740,723"),               // Q4
            ("BBCA_Lapkeu_Mar25.pdf", "24.366.718"),                 // Q6
            ("GOTO_LKFS_31Mar2025.pdf", "26,961,088"),               // Q8
            ("TLKM_FS_Bahasa_Q1_2025.pdf", "236.067"),               // Q9
        ];
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/IDX_Financial_Statements");
        for (file, needle) in cases {
            let pages = read_pdf(&dir.join(file)).expect("extraction succeeds");
            let joined = normalized(
                &pages
                    .iter()
                    .map(|p| p.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            assert!(
                joined.contains(needle),
                "{file} must contain golden fact {needle} (Q in docs/05-eval.md)"
            );
        }
    }

    #[test]
    fn column_extraction_reads_corpus_sample() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/IDX_Financial_Statements");
        let pages =
            read_pdf_columns(&dir.join("TLKM_FS_Bahasa_Q1_2025.pdf")).expect("columns succeed");
        assert!(!pages.is_empty());
        let words: usize = pages
            .iter()
            .map(|p| p.text.split_whitespace().count())
            .sum();
        assert!(
            words > 1000,
            "column extraction yields real text ({words} words)"
        );
    }

    fn synthetic_page(page: u32, text: &str) -> PageText {
        PageText {
            page,
            text: text.to_string(),
        }
    }

    #[test]
    fn title_prefers_laporan_keuangan_line() {
        let pages = vec![synthetic_page(
            1,
            "Nomor Surat 008/ACT/2025\nJakarta, 12 April 2025\nLaporan Keuangan Konsolidasian",
        )];
        assert_eq!(
            extract_title(&pages, "x.pdf"),
            "Laporan Keuangan Konsolidasian"
        );
        let pages = vec![synthetic_page(1, "PT Contoh Tbk")];
        assert_eq!(extract_title(&pages, "x.pdf"), "PT Contoh Tbk");
        assert_eq!(extract_title(&[], "x.pdf"), "x.pdf");
        // Fase 7: company name beats a Laporan Keuangan line, truncated at Tbk.
        let pages = vec![synthetic_page(
            1,
            "Nomor Surat 008/ACT/2025\nLaporan Keuangan Konsolidasian\nPerusahaan Perseroan (Persero) PT Telekomunikasi Indonesia Tbk dan Entitas Anaknya",
        )];
        assert_eq!(
            extract_title(&pages, "x.pdf"),
            "PT Telekomunikasi Indonesia Tbk"
        );
    }

    #[test]
    fn xbrl_parser_synthetic() {
        let xml = r#"<xbrl>
            <context id="c1"><entity><identifier>x</identifier></entity><period><instant>2025-03-31</instant></period></context>
            <context id="c2"><entity><identifier>x</identifier></entity><period><startDate>2025-01-01</startDate><endDate>2025-03-31</endDate></period><scenario><xbrldi:explicitMember dimension="d">m</xbrldi:explicitMember></scenario></context>
            <idx-dei:EntityName contextRef="c1">PT Contoh Tbk</idx-dei:EntityName>
            <idx-cor:Assets contextRef="c1" unitRef="IDR" decimals="-6">123000000</idx-cor:Assets>
            <idx-cor:Assets contextRef="c2" unitRef="IDR">999</idx-cor:Assets>
            <idx-cor:SomeTextBlock contextRef="c1">bukan fakta moneter</idx-cor:SomeTextBlock>
            </xbrl>"#;
        let (entity, facts) = parse_xbrl_bytes(xml.as_bytes()).expect("parse");
        assert_eq!(entity, "PT Contoh Tbk");
        assert_eq!(facts.len(), 2, "text blocks without unitRef are skipped");
        let instant = facts
            .iter()
            .find(|f| f.value == "123000000")
            .expect("instant fact");
        assert_eq!(instant.concept, "Assets");
        assert_eq!(instant.period.start, None);
        assert_eq!(instant.period.end, "2025-03-31");
        assert!(!instant.period.dimensioned);
        let dim = facts
            .iter()
            .find(|f| f.value == "999")
            .expect("dimensioned fact");
        assert!(dim.period.dimensioned);
        assert_eq!(dim.period.start.as_deref(), Some("2025-01-01"));
    }

    #[test]
    fn xbrl_zip_real_instance() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/IDX_Financial_Statements");
        let doc = read_xbrl_zip(
            &dir.join("BBCA_2025_Q1_Instance.zip"),
            "BBCA_2025_Q1_Instance.zip",
        )
        .expect("parse real instance");
        assert!(
            doc.entity_name.contains("Bank Central Asia"),
            "entity: {}",
            doc.entity_name
        );
        let assets = doc
            .facts
            .iter()
            .find(|f| {
                f.concept == "Assets"
                    && f.value == "1533763445000000"
                    && !f.period.dimensioned
                    && f.period.end == "2025-03-31"
            })
            .expect("BBCA total assets fact");
        assert_eq!(assets.decimals.as_deref(), Some("-6"));
    }

    #[test]
    fn ocr_fallback_condition_rules() {
        let few = vec![synthetic_page(1, "hanya tiga kata")];
        assert!(ocr_fallback_needed(&few), "short + near-empty qualifies");
        let many_words = vec![synthetic_page(1, &"kata ".repeat(50))];
        assert!(!ocr_fallback_needed(&many_words), "enough text: no OCR");
        let many_pages: Vec<PageText> = (1..=12).map(|i| synthetic_page(i, "")).collect();
        assert!(
            !ocr_fallback_needed(&many_pages),
            "long doc: no mass OCR (D38)"
        );
    }

    /// Live OCR pipeline check (needs pdftoppm + tesseract). Ignored by
    /// default; run manually with --ignored.
    #[test]
    #[ignore = "needs pdftoppm + tesseract; manual OCR smoke"]
    fn ocr_pdf_live_smoke() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/IDX_Financial_Statements");
        let pages = ocr_pdf(&dir.join("TLKM_Surat_Pernyataan_Q1.pdf")).expect("ocr");
        assert_eq!(pages.len(), 1);
        let words: usize = pages[0].text.split_whitespace().count();
        assert!(
            words > 10,
            "OCR should recover the letter text ({words} words)"
        );
    }

    #[test]
    fn numeric_ratio_rules() {
        assert_eq!(numeric_ratio(""), 0.0);
        assert!(numeric_ratio("total aset 1.533.763.445 299.546 juta") >= 0.4);
        assert!(
            numeric_ratio(
                "laporan keuangan konsolidasian untuk periode yang berakhir pada tanggal tersebut"
            ) < 0.08
        );
        assert_eq!(numeric_ratio("satu 2 tiga 4"), 0.5);
    }

    #[test]
    fn mixed_extraction_reads_sample() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/IDX_Financial_Statements");
        let path = dir.join("TLKM_Surat_Pernyataan_Q1.pdf");
        let pages = read_pdf_mixed(&path).expect("mixed extraction succeeds");
        assert_eq!(pages.len(), 1);
        assert!(pages[0].text.split_whitespace().count() > 10);
    }

    #[test]
    fn heading_detection_rules() {
        assert!(is_heading("LAPORAN POSISI KEUANGAN KONSOLIDASIAN"));
        assert!(!is_heading("Total aset 1.533.763.445"));
        assert!(!is_heading(
            "Jumlah aset pada tanggal 31 Maret 2025 adalah:"
        ));
        assert!(!is_heading("x"));
    }

    #[test]
    fn spaced_letters_rejoin_into_heading() {
        assert_eq!(
            join_spaced_letters("L A P O R A N P O S I S I"),
            "LAPORANPOSISI"
        );
        assert_eq!(
            join_spaced_letters("Total aset pada 31 Maret 2025"),
            "Total aset pada 31 Maret 2025"
        );
    }

    #[test]
    fn packing_respects_max_chars_and_tracks_section() {
        let long_line = "a".repeat(1200);
        let pages = vec![
            synthetic_page(
                1,
                "LAPORAN POSISI KEUANGAN\nbaris biasa satu\nbaris biasa dua",
            ),
            synthetic_page(2, &long_line),
        ];
        let chunks = chunk_document("doc.pdf", "Doc", "doc.pdf", &pages);
        assert!(!chunks.is_empty());
        for c in &chunks {
            assert!(
                c.text.chars().count() <= MAX_CHARS,
                "chunk exceeds MAX_CHARS: {} chars",
                c.text.chars().count()
            );
            assert_eq!(c.doc_id, "doc.pdf");
        }
        let first = chunks
            .iter()
            .find(|c| c.text.contains("baris biasa satu"))
            .expect("first body chunk");
        assert_eq!(first.page, 1);
        assert_eq!(
            first.section.as_deref(),
            Some("LAPORAN POSISI KEUANGAN"),
            "section comes from the detected heading"
        );
        // The 1200-char line becomes at least 3 chunks on page 2.
        assert!(chunks.iter().filter(|c| c.page == 2).count() >= 3);
        // Embedded text carries the metadata prefix contract (docs/01).
        assert!(first
            .embedded_text()
            .starts_with("[doc.pdf | Doc | LAPORAN POSISI KEUANGAN] "));
    }

    #[test]
    fn chunk_ids_are_stable_and_unique() {
        let pages = vec![synthetic_page(
            1,
            "Heading Satu\nisi satu\nisi dua\nHeading Dua\nisi tiga",
        )];
        let a = chunk_document("d.pdf", "T", "d.pdf", &pages);
        let b = chunk_document("d.pdf", "T", "d.pdf", &pages);
        let ids_a: Vec<&str> = a.iter().map(|c| c.chunk_id.as_str()).collect();
        let ids_b: Vec<&str> = b.iter().map(|c| c.chunk_id.as_str()).collect();
        assert_eq!(ids_a, ids_b, "chunk_id must be deterministic (D19)");
        let mut uniq = ids_a.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), ids_a.len(), "chunk_ids unique per document");
        for id in &ids_a {
            assert_eq!(id.len(), 16, "FNV-1a 64 as 16 hex chars");
        }
    }

    #[test]
    fn sliding_window_fallback_covers_text_with_overlap() {
        let text: String = (0..1000)
            .map(|i| char::from_digit(i % 10, 10).unwrap())
            .collect();
        let windows = sliding_window_chunks(&text);
        assert!(windows.len() >= 2);
        assert!(windows.iter().all(|w| w.chars().count() <= MAX_CHARS));
        assert!(windows[0].starts_with("0123456789"));
        assert!(windows.last().expect("last window").ends_with("56789"));
    }

    /// Fase 2 criterion: golden facts land in a chunk whose metadata points
    /// at the right document and page (pages from column extraction, which
    /// is what the generic chunker consumes).
    #[test]
    fn golden_facts_in_correct_chunks() {
        let cases: [(&str, &str); 7] = [
            ("BBCA_FinancialStatement-2025-I.pdf", "1,533,763,445"),
            ("BBCA_Lapkeu_Mar25.pdf", "14.146.990"),
            ("TLKM_FS_Bahasa_Q1_2025.pdf", "299.546"),
            ("GOTO_LKFS_31Mar2025.pdf", "43,740,723"),
            ("BBCA_Lapkeu_Mar25.pdf", "24.366.718"),
            ("GOTO_LKFS_31Mar2025.pdf", "26,961,088"),
            ("TLKM_FS_Bahasa_Q1_2025.pdf", "236.067"),
        ];
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/IDX_Financial_Statements");
        for (file, needle) in cases {
            let pages = read_pdf_columns(&dir.join(file)).expect("extraction succeeds");
            let expected_page = pages
                .iter()
                .find(|p| normalized(&p.text).contains(needle))
                .map(|p| p.page)
                .expect("needle on some page");
            let title = extract_title(&pages, file);
            let chunks = chunk_document(file, &title, file, &pages);
            let hit = chunks
                .iter()
                .find(|c| normalized(&c.text).contains(needle))
                .unwrap_or_else(|| panic!("{file} must contain {needle} in some chunk"));
            assert_eq!(hit.doc_id, file, "{file} {needle}: doc_id");
            assert_eq!(hit.file, file, "{file} {needle}: file");
            assert_eq!(hit.page, expected_page, "{file} {needle}: page");
        }
    }

    /// Fase 2 invariant over the whole corpus (plain pages are enough: the
    /// chunker is mode-agnostic).
    #[test]
    fn all_corpus_chunkable_within_limits() {
        for pdf in corpus_pdfs() {
            let file = pdf
                .file_name()
                .expect("file name")
                .to_string_lossy()
                .into_owned();
            let pages = read_pdf(&pdf).expect("extraction succeeds");
            let chunks = chunk_document(&file, &file, &file, &pages);
            assert!(!chunks.is_empty(), "{file}: no chunks");
            let mut ids: Vec<&str> = chunks.iter().map(|c| c.chunk_id.as_str()).collect();
            assert!(ids.iter().all(|c| c.len() == 16), "{file}: chunk_id shape");
            let total = ids.len();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), total, "{file}: chunk_ids unique");
            assert!(
                chunks.iter().all(|c| c.text.chars().count() <= MAX_CHARS),
                "{file}: a chunk exceeds MAX_CHARS"
            );
        }
    }
}
