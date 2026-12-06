# Instructions for Codex

## Project and scope

Ad Identity Investigator is a learning project and interview demo about streaming ad reach, frequency, and household identity graph changes. Read `README.md` for the architecture, requirements, and milestone acceptance checks. Inspect the current code before assuming a milestone is implemented.

Work on the milestone the user requests. Keep changes small enough for a Rust beginner to review. Explain unfamiliar Rust concepts where they appear, name the files that changed, and give an exact command and expected result for trying the feature. Build and verify incrementally without scaffolding later milestones in advance.

## Architecture

- Use one Rust project with `index`, `ask`, and eventually `serve`. The CLI and web server share the same retrieval, generation, and citation logic.
- Use DuckDB for passages, embeddings, and source metadata. Start with exact cosine retrieval. Keep the embedding model and dimensions with the index, and rebuild when either changes. Publish complete snapshots after validation.
- Start with hosted OpenAI for embeddings and Strands for answer generation. Keep credentials in the process environment. Keep source IDs and link resolution in Rust, and abstain when the evidence is insufficient.
- Add the browser UI after the CLI works. Use Axum and plain HTML, CSS, and JavaScript for the first page. Stream answer drafts over server-sent events and finalize citation links after validation.
- Develop on macOS with Cargo. Leave Docker, ECR, ECS Fargate, and S3 for the deployment milestone.

## Data and verification

- Use original documentation and synthetic advertising records. Keep employer material, personal data, and credentials out of source files, examples, and Git history.
- Keep reusable requirements and setup information in the repo when needed. Local Obsidian notes are optional context, so the repo should be usable on its own.
- For Rust changes, run `cargo fmt --check`, `cargo check`, and relevant tests when the toolchain is available. Exercise the affected command and report which checks ran. If live model access is unavailable, distinguish local checks from end-to-end verification.
- Evaluate retrieval and grounding separately. Check the expected passage rank, then check whether the cited passage supports the answer. Use labeled, synthetic questions for both.
