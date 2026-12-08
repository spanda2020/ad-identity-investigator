---
doc_id: graph-v42-release
revision: 2
source_uri: data/synthetic/corpus/graph-v42-release.md
---

# Graph v42 release notes

## Expired link cleanup

In v41, the graph put Device A and Device B in the same household (H1). The only evidence linking them was a shared network. By v42, that link had expired. The graph had no other evidence to keep the two devices together, so it kept Device A in H1 and assigned Device B to a separate household (H2).

| Device | Household in v41 | Household in v42 |
| --- | --- | --- |
| Device A | H1 | H1 |
| Device B | H1 | H2 |

H2 is a new grouping in the graph. The fixture makes no claim about a device changing physical location. This example represents one of 100 splits in the synthetic data. Both versions cover the same 1,000 devices.
