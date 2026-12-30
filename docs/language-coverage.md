# Language coverage

Each language folder of this library offers the same functions as the C header. A language
may lack a function for a technical reason. When it does, the reason is in the table below.
A function that is only not written yet is in `tools/language_gaps.txt` and not in this table.
A check in the gate reads the header and each language folder, and fails for a function that
has neither a row here nor a line in that list.

| language | function | reason |
| --- | --- | --- |
