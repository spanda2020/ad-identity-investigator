mod answer;
mod config;
mod embedding;
mod ingestion;
mod reach;
mod vector_store;

use std::{env, fs, path::Path};

use embedding::Embedder;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::main]
async fn main() -> Result<()> {
    let arguments: Vec<String> = env::args().skip(1).collect();

    match arguments.as_slice() {
        [] => {
            // Keep the first lesson available through cargo run.
            let contents = fs::read_to_string("data/synthetic/corpus/c104-incident.md")?;
            for section in contents.split("\n## ").skip(1) {
                if let Some((heading, body)) = section.split_once('\n') {
                    println!("Heading: {heading}\nBody:\n{}\n", body.trim());
                }
            }
        }
        [command] if command == "reach" => reach::print_comparison()?,
        [command, directory] if command == "index" => {
            let chunks = ingestion::read_corpus(Path::new(directory))?;
            let embedder = Embedder::new()?;
            let index_path = Path::new(embedder.index_path());
            let mut rows = Vec::with_capacity(chunks.len());
            for chunk in chunks {
                let input = format!("{}\n\n{}", chunk.heading, chunk.body);
                let vector = embedder.embed(&input).await?;
                rows.push((chunk, vector));
            }
            vector_store::write_index(index_path, &embedder.index_model(), &rows)?;
            println!("Indexed {} chunks in {}", rows.len(), index_path.display());
        }
        [command, question] if command == "ask" && !question.trim().is_empty() => {
            let embedder = Embedder::new()?;
            let connection = vector_store::open_index(
                Path::new(embedder.index_path()),
                &embedder.index_model(),
            )?;
            let vector = embedder.embed(question).await?;
            let hits = vector_store::search(&connection, &vector)?;
            answer::print_answer(question, &hits).await?;
        }
        [command, flag, question]
            if command == "ask" && flag == "--explain" && !question.trim().is_empty() =>
        {
            let embedder = Embedder::new()?;
            let connection = vector_store::open_index(
                Path::new(embedder.index_path()),
                &embedder.index_model(),
            )?;
            let vector = embedder.embed(question).await?;
            for (rank, hit) in vector_store::search(&connection, &vector)?
                .iter()
                .enumerate()
            {
                println!(
                    "{}. {} ({:.4})\n   {} · {}\n{}\n",
                    rank + 1,
                    hit.heading,
                    hit.score,
                    hit.source_uri,
                    hit.chunk_id,
                    hit.body
                );
            }
        }
        _ => {
            return Err(
                "Usage: reach | index <corpus-directory> | ask [--explain] \"<question>\"".into(),
            );
        }
    }
    Ok(())
}
