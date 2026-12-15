mod ingest;

use anyhow::Context;
use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "idx-rag",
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
    },
    /// Answer a question from the built index (never syncs, D40).
    Ask {
        /// The question to answer.
        question: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let _ = &cli.dir;
    match &cli.command {
        Command::Ingest {
            dump,
            columns,
            dump_chunks,
        } => {
            if *dump_chunks {
                let dir = cli
                    .dir
                    .as_deref()
                    .unwrap_or("data/IDX_Financial_Statements");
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
                println!("ingest: manifest sync not implemented yet (Fase 6)");
            }
        }
        Command::Ask { question } => {
            println!("ask: not implemented yet (Fase 0 scaffold): {question}")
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
