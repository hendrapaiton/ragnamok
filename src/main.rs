mod eval;
mod ingest;
mod rag;
mod retrieval;
mod store;

use anyhow::Context;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "ragnamok",
    about = "RAG CLI over a directory of text-bearing PDFs"
)]
struct Cli {
    /// Corpus directory (default: data/IDX_Financial_Statements/).
    #[arg(long, global = true)]
    dir: Option<String>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Sync the index from the corpus manifest and embed new chunks.
    /// With --dump, print extracted page text instead (Fase 1).
    Ingest {
        /// Dump extracted text per page for this PDF and exit.
        #[arg(long)]
        dump: Option<PathBuf>,
        /// With --dump, use coordinate columns instead of plain order.
        #[arg(long)]
        columns: bool,
        /// Print a chunking summary per corpus PDF and exit (Fase 2).
        #[arg(long)]
        dump_chunks: bool,
        /// Export all corpus chunks as JSON to this path (audit/debug).
        #[arg(long)]
        dump_chunks_json: Option<PathBuf>,
        /// Sync the manifest only; skip embedding missing vectors.
        #[arg(long)]
        no_embed: bool,
    },
    /// Answer a question from the built index (never syncs, D40).
    Ask {
        /// The question to answer.
        question: String,
        /// Print the top dense-retrieval chunks instead of answering.
        #[arg(long)]
        retrieve_only: bool,
        /// Evaluate retrieval (BM25 baseline + dense) on the golden set.
        #[arg(long)]
        eval: bool,
        /// With --eval, skip the dense/embed half (offline BM25 only).
        #[arg(long)]
        bm25_only: bool,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let corpus_dir = cli
        .dir
        .as_deref()
        .unwrap_or("data/IDX_Financial_Statements");
    match &cli.command {
        Command::Ingest {
            dump,
            columns,
            dump_chunks,
            dump_chunks_json,
            no_embed,
        } => {
            if let Some(out_path) = dump_chunks_json {
                let chunks = ingest::chunk_corpus_dir(std::path::Path::new(corpus_dir))?;
                let records: Vec<serde_json::Value> = chunks
                    .iter()
                    .map(|c| {
                        serde_json::json!({
                            "chunk_id": c.chunk_id,
                            "doc_id": c.doc_id,
                            "title": c.title,
                            "file": c.file,
                            "page": c.page,
                            "section": c.section,
                            "text": c.text,
                            "embedded_text": c.embedded_text(),
                        })
                    })
                    .collect();
                let json = serde_json::to_string_pretty(&records).context("serializing chunks")?;
                std::fs::write(out_path, json)
                    .with_context(|| format!("writing {}", out_path.display()))?;
                println!(
                    "dump-chunks-json: {} chunk -> {}",
                    chunks.len(),
                    out_path.display()
                );
            } else if *dump_chunks {
                let dir = corpus_dir;
                let mut pdfs: Vec<PathBuf> = std::fs::read_dir(dir)
                    .with_context(|| format!("reading corpus dir {dir}"))?
                    .filter_map(|e| e.ok().map(|e| e.path()))
                    .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pdf")))
                    .collect();
                pdfs.sort();
                for path in &pdfs {
                    let file = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    match ingest::read_pdf_columns(path) {
                        Ok(pages) => {
                            let title = ingest::extract_title(&pages, &file);
                            let chunks = ingest::chunk_document(&file, &title, &file, &pages);
                            println!(
                                "{file}: {} halaman, {} chunk, judul: {title}",
                                pages.len(),
                                chunks.len()
                            );
                            if let Some(c) = chunks.first() {
                                println!(
                                    "  contoh: {} hal. {} file={} embed={:.80}",
                                    c.chunk_id,
                                    c.page,
                                    c.file,
                                    c.embedded_text()
                                );
                            }
                        }
                        Err(e) => eprintln!("{file}: ERROR {e:#}"),
                    }
                }
            } else if let Some(path) = dump {
                let pages = if *columns {
                    ingest::read_pdf_columns(path)
                } else {
                    ingest::read_pdf(path)
                }
                .with_context(|| format!("dumping {}", path.display()))?;
                for page in &pages {
                    println!("--- halaman {} ---", page.page);
                    println!("{}", page.text);
                }
            } else {
                // Fase 6: sync the manifest first (only ingest writes, D40),
                // then embed whatever chunks are missing vectors (Fase 3).
                let manifest_path = rag::default_manifest_path();
                let (manifest, report) =
                    rag::sync_corpus(std::path::Path::new(corpus_dir), &manifest_path)?;
                println!(
                    "sync: {} baru, {} berubah, {} dipakai ulang, {} dihapus, {} gagal, total {} chunk",
                    report.added,
                    report.changed,
                    report.reused,
                    report.removed,
                    report.failed.len(),
                    report.total_chunks
                );
                if !report.failed.is_empty() {
                    eprintln!("gagal (terisolasi): {}", report.failed.join(", "));
                }
                let (_, xreport) =
                    rag::sync_xbrl(std::path::Path::new(corpus_dir), &rag::default_xbrl_path())?;
                println!(
                    "sync XBRL: {} baru, {} berubah, {} dipakai ulang, {} dihapus, {} gagal, {} dokumen, {} fakta",
                    xreport.added,
                    xreport.changed,
                    xreport.reused,
                    xreport.removed,
                    xreport.failed.len(),
                    xreport.documents,
                    xreport.facts
                );
                if !xreport.failed.is_empty() {
                    eprintln!("XBRL gagal (terisolasi): {}", xreport.failed.join(", "));
                }
                let chunks: Vec<ingest::Chunk> = manifest
                    .entries
                    .into_iter()
                    .flat_map(|e| e.chunks)
                    .collect();
                if *no_embed {
                    println!("embed: dilewati (--no-embed)");
                    return Ok(());
                }
                let config = rag::Config::from_env()?;
                let (store, newly) =
                    rag::ensure_vectors(&config, &chunks, &store::VectorStore::default_db_path())
                        .await?;
                let info = store.info()?;
                println!(
                    "ingest: {} chunk, {newly} vektor baru, total {} (dim {}, signature {})",
                    chunks.len(),
                    store.count()?,
                    info.as_ref().map(|i| i.dim).unwrap_or(0),
                    info.map(|i| i.signature())
                        .unwrap_or_else(|| "-".to_string())
                );
            }
        }
        Command::Ask {
            question,
            retrieve_only,
            eval,
            bm25_only,
        } => {
            // Blank questions fail locally, before any provider call;
            // --eval ignores its positional and always uses the golden set.
            if !*eval {
                rag::validate_question(question)?;
            }
            if *eval {
                // D50: local Instant timings per section, kept separate
                // from the quality metrics below.
                let t_load = std::time::Instant::now();
                let chunks = rag::load_corpus_chunks(
                    std::path::Path::new(corpus_dir),
                    &rag::default_manifest_path(),
                )?;
                println!(
                    "timing: load chunks {:.1} ms",
                    t_load.elapsed().as_secs_f64() * 1000.0
                );
                let t_bm25 = std::time::Instant::now();
                let index = retrieval::Bm25Index::build(&chunks);
                let report = eval::evaluate(&chunks, |q| {
                    index
                        .search(q)
                        .iter()
                        .map(|(i, _)| chunks[*i].chunk_id.clone())
                        .collect()
                });
                println!("BM25 baseline ({} chunks):", chunks.len());
                for r in &report.per_question {
                    match r.hit_rank {
                        Some(rank) => println!("  {}: hit rank {rank}", r.id),
                        None => println!("  {}: miss", r.id),
                    }
                }
                println!(
                    "  recall@3 = {:.3}  MRR = {:.3}",
                    report.recall_at_3, report.mrr
                );
                println!(
                    "timing: BM25 build+golden-eval {:.1} ms",
                    t_bm25.elapsed().as_secs_f64() * 1000.0
                );
                let t_rerank = std::time::Instant::now();
                // D42: lexical reranking over BM25 top-100 (golden + holdout).
                let rerank = |q: &str| {
                    retrieval::reranked_search(&index, &chunks, q)
                        .iter()
                        .map(|(i, _)| chunks[*i].chunk_id.clone())
                        .collect::<Vec<String>>()
                };
                let rreport = eval::evaluate(&chunks, rerank);
                println!("reranked leksikal (D42) golden:");
                for r in &rreport.per_question {
                    match r.hit_rank {
                        Some(rank) => println!("  {}: hit rank {rank}", r.id),
                        None => println!("  {}: miss", r.id),
                    }
                }
                println!(
                    "  recall@3 = {:.3}  MRR = {:.3}",
                    rreport.recall_at_3, rreport.mrr
                );
                let hreport = eval::evaluate_set(eval::HOLDOUT, &chunks, rerank);
                println!(
                    "  holdout ({} soal): recall@3 = {:.3}  MRR = {:.3}  [gerbang CI >= 0.8: {}]",
                    eval::HOLDOUT.len(),
                    hreport.recall_at_3,
                    hreport.mrr,
                    if hreport.recall_at_3 >= 0.8 {
                        "PASS"
                    } else {
                        "FAIL"
                    }
                );
                println!(
                    "timing: reranked golden+holdout eval {:.1} ms",
                    t_rerank.elapsed().as_secs_f64() * 1000.0
                );
                if *bm25_only {
                    println!("dense: skipped (--bm25-only)");
                } else {
                    match rag::Config::from_env() {
                        Err(e) => {
                            println!("dense: pending — {e:#}");
                        }
                        Ok(config) => {
                            let t_dense = std::time::Instant::now();
                            let (store, newly) = rag::ensure_vectors(
                                &config,
                                &chunks,
                                &store::VectorStore::default_db_path(),
                            )
                            .await?;
                            println!(
                                "dense ({} vektor, {newly} baru, signature {}):",
                                store.count()?,
                                store
                                    .info()?
                                    .map(|i| i.signature())
                                    .unwrap_or_else(|| "-".to_string())
                            );
                            let mut rankings: std::collections::HashMap<&str, Vec<String>> =
                                std::collections::HashMap::new();
                            let by_id: std::collections::HashMap<&str, &ingest::Chunk> =
                                chunks.iter().map(|c| (c.chunk_id.as_str(), c)).collect();
                            let mut positive_best: Vec<f64> = Vec::new();
                            let mut negative_best = 0.0f64;
                            for q in eval::GOLDEN {
                                let qv = rag::embed_query(&config, q.question).await?;
                                let mut hits = store.search(&qv, chunks.len())?;
                                // D47: dense ranking and abstain calibration
                                // are read AFTER the issuer filter.
                                if let Some(core) = retrieval::detect_issuer(q.question, &chunks) {
                                    hits.retain(|(id, _)| {
                                        by_id.get(id.as_str()).is_some_and(|c| {
                                            retrieval::chunk_matches_issuer(c, &core)
                                        })
                                    });
                                }
                                let best = hits.first().map(|h| h.1).unwrap_or(0.0);
                                if q.needle.is_some() {
                                    positive_best.push(best);
                                } else {
                                    negative_best = best;
                                }
                                rankings.insert(
                                    q.question,
                                    hits.iter().map(|(id, _)| id.clone()).collect(),
                                );
                            }
                            let dreport = eval::evaluate(&chunks, |q| {
                                rankings.get(q).cloned().unwrap_or_default()
                            });
                            for r in &dreport.per_question {
                                match r.hit_rank {
                                    Some(rank) => println!("  {}: hit rank {rank}", r.id),
                                    None => println!("  {}: miss", r.id),
                                }
                            }
                            println!(
                                "  recall@3 = {:.3}  MRR = {:.3}",
                                dreport.recall_at_3, dreport.mrr
                            );
                            let weakest =
                                positive_best.iter().copied().fold(f64::INFINITY, f64::min);
                            let threshold = rag::calibrate_threshold(&positive_best, negative_best);
                            println!(
                            "  kalibrasi abstain: positif terlemah={weakest:.4} negatif Q7={negative_best:.4} -> threshold={threshold:.4}"
                        );
                            println!(
                                "timing: dense ensure+queries+search {:.1} ms",
                                t_dense.elapsed().as_secs_f64() * 1000.0
                            );
                        }
                    }
                }
                // Fase 9: deterministic XBRL route must reproduce the
                // golden numeric facts exactly (scaled by XBRL decimals).
                let xbrl_docs = rag::load_xbrl_documents(
                    std::path::Path::new(corpus_dir),
                    &rag::default_xbrl_path(),
                )?;
                let mut x_passed = 0usize;
                let mut x_total = 0usize;
                println!("XBRL numerik deterministik:");
                for q in eval::GOLDEN.iter().filter(|q| {
                    q.needle.is_some_and(|n| {
                        n.chars()
                            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
                    })
                }) {
                    let Some(needle) = q.needle else { continue };
                    x_total += 1;
                    let needle_digits: String =
                        needle.chars().filter(|c| c.is_ascii_digit()).collect();
                    let verdict = match rag::route_xbrl(q.question, &xbrl_docs) {
                        Some(answer) => {
                            let raw = rag::extract_figures(&answer)
                                .into_iter()
                                .next()
                                .unwrap_or_default();
                            let scaled_ok = raw.starts_with(&needle_digits)
                                && raw[needle_digits.len()..].chars().all(|c| c == '0');
                            if scaled_ok {
                                x_passed += 1;
                            }
                            format!("{} ({answer})", if scaled_ok { "OK" } else { "MISMATCH" })
                        }
                        None => "tidak ter-route".to_string(),
                    };
                    println!("  {}: {verdict}", q.id);
                }
                println!("XBRL: {x_passed}/{x_total} eksak");
            } else if *retrieve_only {
                let config = rag::Config::from_env()?;
                let chunks = rag::load_corpus_chunks(
                    std::path::Path::new(corpus_dir),
                    &rag::default_manifest_path(),
                )?;
                let (store, _) =
                    rag::ensure_vectors(&config, &chunks, &store::VectorStore::default_db_path())
                        .await?;
                let qv = rag::embed_query(&config, question).await?;
                let by_id: std::collections::HashMap<&str, &ingest::Chunk> =
                    chunks.iter().map(|c| (c.chunk_id.as_str(), c)).collect();
                let mut hits = store.search(&qv, chunks.len())?;
                if let Some(core) = retrieval::detect_issuer(question, &chunks) {
                    hits.retain(|(id, _)| {
                        by_id
                            .get(id.as_str())
                            .is_some_and(|c| retrieval::chunk_matches_issuer(c, &core))
                    });
                }
                println!("top {} dense untuk: {question}", hits.len().min(5));
                for (id, score) in hits.iter().take(5) {
                    let Some(c) = by_id.get(id.as_str()) else {
                        continue;
                    };
                    println!(
                        "  {:.4}  {} hal. {}  section={:?}\n    {}",
                        score,
                        c.file,
                        c.page,
                        c.section,
                        c.text
                            .chars()
                            .take(160)
                            .collect::<String>()
                            .replace('\n', " ")
                    );
                }
            } else {
                // Fase 9 (D37): mapped numeric questions are answered
                // deterministically from XBRL instances — no LLM, no chunks.
                let xbrl_docs = rag::load_xbrl_documents(
                    std::path::Path::new(corpus_dir),
                    &rag::default_xbrl_path(),
                )?;
                if let Some(answer) = rag::route_xbrl(question, &xbrl_docs) {
                    println!("{answer}");
                    return Ok(());
                }
                // Fase 4 flow (D28/D14): BM25 context, dense abstain gate,
                // agent answers from context only, code prints citations.
                // Fase 6 (D40): chunks come read-only from the manifest.
                let config = rag::Config::from_env()?;
                let chunks = rag::load_corpus_chunks(
                    std::path::Path::new(corpus_dir),
                    &rag::default_manifest_path(),
                )?;
                let (store, _) =
                    rag::ensure_vectors(&config, &chunks, &store::VectorStore::default_db_path())
                        .await?;
                let qv = rag::embed_query(&config, question).await?;
                // D42/D47: dense ranking and the abstain gate read the
                // issuer-filtered hits, then context is two-stage (4
                // reranked lexical + dense fill to 6).
                let by_id: std::collections::HashMap<&str, &ingest::Chunk> =
                    chunks.iter().map(|c| (c.chunk_id.as_str(), c)).collect();
                let mut dense_hits = store.search(&qv, chunks.len())?;
                let issuer_core = retrieval::detect_issuer(question, &chunks);
                if let Some(core) = &issuer_core {
                    dense_hits.retain(|(id, _)| {
                        by_id
                            .get(id.as_str())
                            .is_some_and(|c| retrieval::chunk_matches_issuer(c, core))
                    });
                }
                let best_dense = dense_hits.first().map(|h| h.1).unwrap_or(0.0);
                if rag::should_abstain(best_dense) {
                    println!("Tidak ada di dokumen.");
                    return Ok(());
                }
                let index = retrieval::Bm25Index::build(&chunks);
                let reranked = retrieval::reranked_search(&index, &chunks, question);
                let context: Vec<ingest::Chunk> =
                    retrieval::two_stage_context(&reranked, &dense_hits, &chunks)
                        .iter()
                        .map(|i| chunks[*i].clone())
                        .collect();
                let prompt = rag::build_answer_prompt(question, &context);
                let answer = rag::answer_with_context(&config, &prompt).await?;
                println!("{}", answer.trim());
                if !rag::is_model_abstention(&answer) {
                    // Citations stay on the questioned issuer (QA fix:
                    // off-issuer chunks in the context no longer leak
                    // into `Sumber:` via the all-context fallback).
                    let pool: Vec<ingest::Chunk> =
                        retrieval::issuer_pool(&context, issuer_core.as_deref())
                            .into_iter()
                            .cloned()
                            .collect();
                    let citations = rag::select_citations(&answer, &pool);
                    if !citations.is_empty() {
                        println!("\nSumber:");
                        for c in citations {
                            println!("- {} hal. {}", c.file, c.page);
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use rig::providers::openai::{OpenAI, TEXT_EMBEDDING_3_SMALL};

    // Fase 0 criterion: one Rig pattern from a doc-test of the pinned
    // version compiles (and runs offline). Mirrors the doc-test in
    // rig-core-0.47.2/src/providers/openai/wire/modality.rs: client
    // construction only — no request is ever sent.
    #[test]
    fn rig_openai_client_construction_compiles_offline() {
        let wire = OpenAI::new("key").embedding(TEXT_EMBEDDING_3_SMALL, None);
        let _ = wire;
    }
}
