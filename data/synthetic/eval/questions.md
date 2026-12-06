# Synthetic RAG evaluation questions

| Question | Expected answer | Evidence |
| --- | --- | --- |
| How is average household frequency calculated? | Eligible impression count divided by household reach. | reach-and-frequency · Average frequency |
| Why could two gadgets stop counting as one household? | The link can expire when a shared network is the only remaining signal, so the graph can split the devices. | identity-graph-policy · Shared network signals and Cluster splits |
| What changed in v42? | It removed expired shared-network-only links, splitting 100 two-device clusters. | graph-v42-release · Expired link cleanup |
| How do I tell whether delivery or identity attribution drove the movement? | Replay the same C-104 impression IDs across both graph versions and compare impression count, reach, and frequency. | c104-incident · Verification procedure and reach-and-frequency · Household reach |
| Exactly how much did C-104 reach and frequency change in the fixture? | SQL result: reach 500 → 600, frequency 4.00 → 3.33, impressions 2,000 in both. A document-only answer should abstain from giving exact values. | tables/reach.sql against the loaded CSVs |
| Which device caused C-104's conversion lift? | Abstain. The incident has no conversion lift study. | c104-incident · Verification procedure |
