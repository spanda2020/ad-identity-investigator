# Ad Identity Investigator

A Rust RAG application with a CLI and web UI for investigating changes in streaming ad reach and frequency. The demo uses a fictional streaming service, original documentation, and synthetic advertising data.

**Status:** The Rust CLI and synthetic corpus are in place. Live model verification and the web UI are pending.

## The investigation

> Campaign C-104 reported higher household reach after identity graph release v42. Did the campaign deliver more impressions, or did the graph change how the same impressions were counted?

The demo starts with two graph versions and the same impression log. When a household cluster splits, its impressions can count toward multiple reached households. With the impression count held fixed, measured reach can rise and average frequency can fall. The app retrieves the metric definition, graph release notes, and incident report. A later milestone uses DuckDB to replay the same impressions against both graph versions and quantify the change.

## Requirements

- Build one Rust app with three entry points. `index` builds a DuckDB snapshot, `ask` answers in the terminal, and `serve` starts the web app.
- Share retrieval, answer generation, and citation validation between `ask` and `serve`. Both must return source links and abstain when the retrieved evidence is insufficient.
- Let users enter a question in the browser, read a cited answer, and expand the retrieved passages to inspect the evidence. Show a prefilled C-104 question for the demo. Add the graph-version reach and frequency comparison when graph-backed queries are ready.
- Support hosted OpenAI and local Ollama. Keep hosted API credentials on the Rust side.
- Develop with Cargo on macOS. Package the verified app in a Linux container for AWS deployment.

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
        CLI["Terminal · ask"]
        Web["Browser · serve"]
        Question["Shared Rust RAG pipeline"]
        EmbedQuery["OpenAI embeds the question"]
        Retrieve["Rust retrieves top passages<br/>using cosine similarity"]
        Generate["Strands asks the chat model<br/>to answer from the passages"]
        Result["Rust checks citation IDs<br/>and renders source links"]
        CLI --> Question
        Web --> Question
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
| Rust core | Build the index, retrieve passages, generate answers, and validate citations for both interfaces. |
| CLI and Axum web server | Accept questions from the terminal and browser through the shared Rust pipeline. |
| OpenAI embeddings | Convert passages and questions into vectors using the same configured embedding model. |
| DuckDB | Store passages, source metadata, and embeddings. Start with exact cosine similarity. |
| Strands Rust SDK | Send the question and retrieved evidence to an OpenAI chat model and return an answer with passage IDs. |

The initial model backend is hosted OpenAI. Running that version will require an OpenAI API key with API access. Ollama is available as a local backend. Bedrock is a future backend experiment. Changing the chat model can reuse the index. Changing the embedding model requires rebuilding it.

## Run the RAG CLI

Set `OPENAI_API_KEY` in your shell, then run from the repo root:

```sh
cargo run -- index ./data/synthetic/corpus
cargo run -- ask --explain "Why did Device B move to H2?"
cargo run -- ask "Why did Device B move to H2?"
```

The first command rebuilds the tables in `target/rag.duckdb` in one DuckDB transaction using 256-dimensional OpenAI embeddings. Close any DBeaver connection to this file before rebuilding if DuckDB reports a lock. The second shows the top five passages and their cosine scores. The third gives those passages to Strands and prints an answer with source references. Set `OPENAI_CHAT_MODEL` to override the default chat model. If your Mac linker rejects the macOS 27 SDK, set `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk` before running Cargo.

This CLI uses heading-based chunking for the supplied Markdown fixtures. Long-section splitting and the browser UI are later milestones. The fixture test uses artificial vectors to check DuckDB ranking and removal of stale chunks without API calls.

## Run locally with Ollama

Start the Ollama app or run `ollama serve` in a separate terminal. Pull the local models once:

```sh
ollama pull embeddinggemma
ollama pull qwen3:4b
```

From the repository root, select Ollama for both embeddings and answers:

```sh
export RAG_PROVIDER=ollama
cargo run -- index ./data/synthetic/corpus
cargo run -- ask --explain "Why did Device B move to H2?"
cargo run -- ask "Why did Device B move to H2?"
```

Ollama uses the loopback service at port 11434 and needs no OpenAI API key. Embedded passages go into `target/rag-ollama.duckdb`. The Rust app uses Ollama's embeddings API and Strands uses its OpenAI-compatible chat API.

Set `RAG_EMBED_MODEL` or `RAG_CHAT_MODEL` to override a default model. Embedding models must support a 256-dimension output. Changing the embedding model requires rerunning `index`. Changing the chat model can reuse the existing index. Set `RAG_EMBED_PROVIDER` or `RAG_CHAT_PROVIDER` to override just one side with `openai` or `ollama`.

### Source layout

- `src/ingestion/` reads and chunks Markdown.
- `src/vector_store/` owns the DuckDB schema and cosine search.
- `src/embedding.rs` and `src/answer.rs` handle vector generation and cited answers.

## Command overview

```text
ad-identity-investigator index ./data/synthetic/corpus
ad-identity-investigator ask "Why did household reach rise for campaign C-104?"
ad-identity-investigator ask --explain "Why did household reach rise for campaign C-104?"
ad-identity-investigator serve
```

- `index` reads Markdown, splits it by heading, embeds passages, and writes a DuckDB snapshot. Each passage carries a stable document ID, revision, heading, and source reference.
- `ask` embeds the question once, retrieves up to five passages, and asks Strands for a grounded answer. Rust resolves citation IDs against the retrieved evidence. If the evidence is insufficient, the app says so.
- `ask --explain` shows retrieved passages, scores, and citation sources so you can diagnose retrieval independently of answer generation.

- Planned: `serve` starts the browser UI and opens the existing DuckDB snapshot read-only.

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
| 10 | Web UI | Ask the same question in the browser and terminal against the same snapshot. Both routes use the shared pipeline and return citations or abstain. |
| 11 | AWS deployment | Build one Linux image and push it to ECR. Verify that a Fargate indexing task publishes a DuckDB snapshot to S3 and the web service loads it after a restart. |

## Planned AWS deployment

Use one container image for both ECS workloads. Run `index` as a one-off Fargate task that publishes a versioned DuckDB snapshot to S3. Run `serve` as an ECS service on Fargate that downloads a selected snapshot and opens it read-only. Keep the OpenAI API key in AWS Secrets Manager and inject it into the tasks. ECR holds the application image, and S3 holds the database snapshot.

## Try the synthetic data in DuckDB

The CSV fixtures contain 10,000 impressions across five campaigns and 2,000 device-to-household mappings across graph versions v41 and v42. Run these commands from the repository root with the standalone DuckDB CLI:

```sh
mkdir -p target
duckdb -bail target/synthetic-ads.duckdb < data/synthetic/tables/load.sql
duckdb -bail target/synthetic-ads.duckdb < data/synthetic/tables/reach.sql
duckdb -ui target/synthetic-ads.duckdb
```

Run `cargo run -- reach` to execute the same comparison from Rust. This command reads the synthetic ads database directly and needs no model or API key.

For C-104, both graph versions see 2,000 impressions. Household reach goes from 500 to 600 and average frequency from 4.00 to 3.33. The browser UI opens the loaded database so you can query `impressions` and `household_membership`.

For RAG, index the four Markdown documents under `data/synthetic/corpus/` with the Rust `index` command. Use the questions in `data/synthetic/eval/questions.md` to check retrieval, grounding, and abstention. The exact C-104 counts come from SQL, which makes that question a test for the later graph-query tool.

## Start here

Put the source Markdown in `data/synthetic/corpus/` and the labeled questions in `data/synthetic/eval/`.

The starter corpus and six labeled questions are in place. Run the indexing and retrieval commands above, then compare the top passages and cited answers against the labeled questions.

For the interview, demonstrate the cited incident explanation, replay the same impressions across graph versions, and ask one question the evidence cannot answer. Use synthetic records and original docs throughout.
