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
}
