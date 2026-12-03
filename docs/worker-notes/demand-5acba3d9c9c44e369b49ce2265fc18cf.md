I will clear the listed lint findings in tools/oracle/formulas.py while preserving its exact arithmetic and public signatures.
I will inspect the repository rules and lint baseline before editing, and verify unchanged oracle outputs.
I will shrink only the matching Python baseline entries and run the declared project gate.
Reproduced all 91 findings before editing; applied exception-message and bit-count fixes, added the iterator annotation, and extracted BCH inverse/locator helpers without changing arithmetic. The manifest refresh requires an owner scope decision; source and focused lint checks continue independently.
