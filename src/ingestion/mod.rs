use std::{fs, path::Path};

use crate::Result;

pub struct Chunk {
    pub id: String,
    pub document_id: String,
    pub revision: String,
    pub source_uri: String,
    pub heading: String,
    pub body: String,
}

pub fn read_corpus(directory: &Path) -> Result<Vec<Chunk>> {
    let mut paths = fs::read_dir(directory)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.sort();

    let mut chunks = Vec::new();
    for path in paths
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
    {
        let markdown = fs::read_to_string(path)?;
        chunks.extend(
            parse_document(&markdown).map_err(|error| format!("{}: {error}", path.display()))?,
        );
    }
    if chunks.is_empty() {
        return Err("No Markdown sections found in the corpus".into());
    }
    Ok(chunks)
}

fn parse_document(markdown: &str) -> Result<Vec<Chunk>> {
    let markdown = markdown.replace("\r\n", "\n");
    let (metadata, text) = markdown
        .strip_prefix("---\n")
        .and_then(|text| text.split_once("\n---\n"))
        .ok_or("Missing document front matter")?;
    let field = |name| {
        metadata
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.trim())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("Missing {name}"))
    };
    let document_id = field("doc_id")?;
    let revision = field("revision")?;
    let source_uri = field("source_uri")?;
    let mut chunks = Vec::new();
    for (index, section) in text.split("\n## ").skip(1).enumerate() {
        let (heading, body) = section.split_once('\n').unwrap_or((section, ""));
        if !body.trim().is_empty() {
            chunks.push(Chunk {
                id: format!("{document_id}:{revision}:{}", index + 1),
                document_id: document_id.to_owned(),
                revision: revision.to_owned(),
                source_uri: source_uri.to_owned(),
                heading: heading.trim().to_owned(),
                body: body.trim().to_owned(),
            });
        }
    }
    Ok(chunks)
}
