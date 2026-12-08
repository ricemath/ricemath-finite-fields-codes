# pyrmathfinitefieldscodes

Finite field (GF(p), GF(p^m)) arithmetic, polynomial factoring, Reed-Solomon, BCH, Hamming and
Reed-Muller error-correcting codes and code bounds, with exact integers. The package calls the C
library of the Rust crate `ricemath-finite-fields-codes` through `ctypes`; each platform wheel holds
that library in `pyrmathfinitefieldscodes/_lib/`. There is no runtime dependency.

```sh
pip install pyrmathfinitefieldscodes
```

```python
import pyrmathfinitefieldscodes
```

Source, API table and examples: https://github.com/ricemath/ricemath-finite-fields-codes-rust
(see `docs/python.md`). Licence: MIT OR Apache-2.0.
