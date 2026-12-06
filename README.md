# Ad Identity Investigator

A Rust command-line RAG application for investigating changes in streaming ad reach and frequency. The demo uses a fictional streaming service, original documentation, and synthetic advertising data.

**Status:** Project plan. The CLI, corpus, and evaluation suite are planned.

## The investigation

> Campaign C-104 reported higher household reach after identity graph release v42. Did the campaign deliver more impressions, or did the graph change how the same impressions were counted?

The demo starts with two graph versions and the same impression log. When a household cluster splits, its impressions can count toward multiple reached households. With the impression count held fixed, measured reach can rise and average frequency can fall. The app retrieves the metric definition, graph release notes, and incident report. A later milestone uses DuckDB to replay the same impressions against both graph versions and quantify the change.

## Architecture

The index stores the evidence. Each question retrieves relevant passages before Strands generates a cited answer.

```mermaid
flowchart LR
    subgraph Index["Build the index"]
        direction TB
        Docs["Runbooks, release notes<br/>and incident reports"]
        Split["Rust chunks by heading<br/>and keeps source metadata"]
        EmbedDocs["OpenAI embeds passages"]
        Docs --> Split --> EmbedDocs
    end

    Store[("DuckDB<br/>Passages, vectors and sources")]

    subgraph Ask["Answer a question"]
        direction TB
        Question["Why did C-104 reach rise?"]
        EmbedQuery["OpenAI embeds the question"]
        Retrieve["Rust retrieves top passages<br/>using cosine similarity"]
        Generate["Strands asks the chat model<br/>to answer from the passages"]
        Result["Rust checks citation IDs<br/>and renders source links"]
        Question --> EmbedQuery --> Retrieve --> Generate --> Result
    end

    EmbedDocs --> Store
    Store --> Retrieve

    classDef input fill:#dbeafe,stroke:#2563eb,color:#172554
    classDef compute fill:#ede9fe,stroke:#7c3aed,color:#2e1065
    classDef evidence fill:#ccfbf1,stroke:#0f766e,color:#134e4a
    class Docs,Question input
    class EmbedDocs,EmbedQuery,Generate compute
    class Store,Result evidence
```

| Component | Job |
| --- | --- |
| Rust CLI | Parse documents, build the index, retrieve passages, and validate citations. |
| OpenAI embeddings | Convert passages and questions into vectors using the same configured embedding model. |
| DuckDB | Store passages, source metadata, and embeddings. Start with exact cosine similarity. |
| Strands Rust SDK | Send the question and retrieved evidence to an OpenAI chat model and return an answer with passage IDs. |

The initial model backend is hosted OpenAI. Running that version will require an OpenAI API key with API access. Bedrock and a local Ollama endpoint are future backend experiments. Changing the chat model can reuse the index. Changing the embedding model requires rebuilding it.

## Planned CLI

```text
ad-identity-investigator index ./corpus
ad-identity-investigator ask "Why did household reach rise for campaign C-104?"
ad-identity-investigator ask --explain "Why did household reach rise for campaign C-104?"
```

- `index` reads Markdown, splits it by heading, embeds passages, and writes a DuckDB snapshot. Each passage carries a stable document ID, revision, heading, and source reference.
- `ask` embeds the question once, retrieves up to five passages, and asks Strands for a grounded answer. Rust resolves citation IDs against the retrieved evidence. If the evidence is insufficient, the app says so.
- `ask --explain` shows retrieved passages, scores, and citation sources so you can diagnose retrieval independently of answer generation.

## Build and learning roadmap

| Step | Deliverable | Completion check |
| --- | --- | --- |
| 1 | Synthetic corpus and labeled questions | Four documents and six questions cover direct, paraphrased, multi-source, and unsupported requests. Each question has expected evidence or an expected abstention. |
| 2 | Markdown ingestion and chunking | Stable IDs survive an unchanged rebuild. Long sections split with overlap, and headings travel with their passages. |
| 3 | Embeddings and DuckDB snapshots | Index metadata records the embedding model and vector dimension. A successful rebuild drops deleted passages, and a failed rebuild leaves the prior snapshot usable. |
| 4 | Exact retrieval and diagnostics | The expected passage appears in the top five for a direct question and its paraphrase. Ranks and scores are visible in explain output. |
| 5 | Cited answers with Strands | Citations resolve to retrieved passages. A human can verify claim support, and unsupported questions produce an abstention. |
| 6 | Baseline evaluation | Track Recall@5, reciprocal rank, answer correctness, citation support, abstention, and latency by stage. Keep a holdout set for comparison. |
| 7 | Retrieval experiments | Compare keyword, dense, hybrid, and reranked retrieval. Test parent context and query decomposition separately, and measure approximate search against exact search at larger scale. |
| 8 | Graph-backed investigation | Replay impressions against both graph versions and verify reach and frequency in SQL. Compare fixed retrieval with a read-only Strands tool. |
| 9 | Reliability and interview demo | Exercise stale documents, access filtering before ranking, instructions embedded in source text, and backend failures. Prepare a reproducible demo with a measured comparison. |

## Start here

Write four Markdown documents for the reach and frequency definitions, identity graph edge policy, v42 release notes, and C-104 incident report. Then write six questions before implementing retrieval. For each question, record the expected answer, the supporting document and heading, and whether it requires a graph query or should abstain.

For the interview, demonstrate the cited incident explanation, replay the same impressions across graph versions, and ask one question the evidence cannot answer. Use synthetic records and original docs throughout.
