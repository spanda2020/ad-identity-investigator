---
doc_id: c104-incident
revision: 1
source_uri: data/synthetic/corpus/c104-incident.md
---

# C-104 reach incident

## Initial report

The C-104 dashboard reported higher household reach and lower average frequency after graph v42 became active. The delivery team did not change campaign pacing during the comparison.

## Verification procedure

Replay the identical C-104 impression IDs against v41 and v42. Compare impression count, distinct household count, and average frequency. If event IDs are identical and household counts change, the replay isolates the effect of graph attribution. This incident has no conversion lift study.
