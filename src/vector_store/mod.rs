use duckdb::{AccessMode, Config, Connection, params};
use std::{fs, path::Path};

use crate::{Result, embedding, ingestion::Chunk};

const CHUNKER: &str = "markdown-h2-v1";
const SEARCH_SQL: &str = "
    SELECT chunk_id, source_uri, heading, body,
           array_cosine_similarity(embedding, CAST(? AS FLOAT[256])) AS score
    FROM chunks
    ORDER BY score DESC, chunk_id
    LIMIT 5";

pub struct Hit {
    pub chunk_id: String,
    pub source_uri: String,
    pub heading: String,
    pub body: String,
    pub score: f32,
}

pub fn write_index(path: &Path, model: &str, rows: &[(Chunk, Vec<f32>)]) -> Result<()> {
    fs::create_dir_all(path.parent().ok_or("Index needs a parent directory")?)?;
    let mut connection = Connection::open(path)?;
    let transaction = connection.transaction()?;
    transaction.execute_batch(
        "
        CREATE OR REPLACE TABLE chunks (
            chunk_id VARCHAR PRIMARY KEY, document_id VARCHAR NOT NULL,
            revision VARCHAR NOT NULL, source_uri VARCHAR NOT NULL,
            heading VARCHAR NOT NULL, body VARCHAR NOT NULL, embedding FLOAT[256] NOT NULL
        );
        CREATE OR REPLACE TABLE index_metadata (
            model VARCHAR NOT NULL, dimensions INTEGER NOT NULL, chunker VARCHAR NOT NULL
        );
    ",
    )?;
    transaction.execute(
        "INSERT INTO index_metadata VALUES (?, ?, ?)",
        params![model, embedding::DIMENSIONS as i32, CHUNKER],
    )?;
    {
        let mut insert = transaction
            .prepare("INSERT INTO chunks VALUES (?, ?, ?, ?, ?, ?, CAST(? AS FLOAT[256]))")?;
        for (chunk, vector) in rows {
            insert.execute(params![
                chunk.id,
                chunk.document_id,
                chunk.revision,
                chunk.source_uri,
                chunk.heading,
                chunk.body,
                serde_json::to_string(vector)?
            ])?;
        }
    }
    transaction.commit()?;
    Ok(())
}

pub fn open_index(path: &Path, model: &str) -> Result<Connection> {
    if !path.is_file() {
        return Err("No RAG index found. Run index first.".into());
    }
    let connection =
        Connection::open_with_flags(path, Config::default().access_mode(AccessMode::ReadOnly)?)?;
    let metadata = connection.query_row(
        "SELECT model, dimensions, chunker FROM index_metadata",
        [],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i32>(1)?,
                row.get::<_, String>(2)?,
            ))
        },
    )?;
    if metadata
        != (
            model.to_owned(),
            embedding::DIMENSIONS as i32,
            CHUNKER.to_owned(),
        )
    {
        return Err("Index settings changed. Rebuild the index before searching.".into());
    }
    Ok(connection)
}

pub fn search(connection: &Connection, vector: &[f32]) -> Result<Vec<Hit>> {
    let mut query = connection.prepare(SEARCH_SQL)?;
    let rows = query
        .query_map([serde_json::to_string(vector)?], |row| {
            Ok(Hit {
                chunk_id: row.get(0)?,
                source_uri: row.get(1)?,
                heading: row.get(2)?,
                body: row.get(3)?,
                score: row.get(4)?,
            })
        })?
        .collect::<duckdb::Result<Vec<_>>>()?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ingestion::read_corpus;

    #[test]
    fn finds_closest_fixture_passage_and_removes_stale_chunks() -> Result<()> {
        let directory = std::env::temp_dir().join(format!(
            "ad-identity-index-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_nanos()
        ));
        fs::create_dir(&directory)?;
        let path = directory.join("index.duckdb");
        let mut query = vec![0.0; embedding::DIMENSIONS];
        query[0] = 1.0;
        let mut unrelated = vec![0.0; embedding::DIMENSIONS];
        unrelated[1] = 1.0;
        let mut rows: Vec<_> = read_corpus(Path::new("data/synthetic/corpus"))?
            .into_iter()
            .map(|chunk| {
                let vector = if chunk.heading == "Expired link cleanup" {
                    &query
                } else {
                    &unrelated
                };
                (chunk, vector.clone())
            })
            .collect();
        assert_eq!(rows.len(), 7);
        write_index(&path, embedding::MODEL, &rows)?;
        assert!(open_index(&path, "ollama:embeddinggemma").is_err());
        let connection = open_index(&path, embedding::MODEL)?;
        let hits = search(&connection, &query)?;
        assert_eq!(hits.len(), 5);
        assert_eq!(hits[0].heading, "Expired link cleanup");
        assert!((hits[0].score - 1.0).abs() < 0.0001);
        drop(connection);

        rows.retain(|(chunk, _)| chunk.heading != "Expired link cleanup");
        write_index(&path, embedding::MODEL, &rows)?;
        let connection = open_index(&path, embedding::MODEL)?;
        assert!(
            search(&connection, &query)?
                .iter()
                .all(|hit| hit.heading != "Expired link cleanup")
        );
        drop(connection);
        fs::remove_dir_all(directory)?;
        Ok(())
    }
}
