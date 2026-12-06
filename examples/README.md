# Paired logic labs

Run from the repository root with Python 3 and Rust 1.65+ (edition 2021). All examples are dependency-free and use finite models.

```sh
python3 examples/python/03-model-checking.py
rustc --edition=2021 examples/rust/03-model-checking.rs -o /tmp/logic-model
/tmp/logic-model
sh examples/check.sh
```

The CTL lab uses total transitions and independently checks the duality EG ¬grant = ¬AF grant. The Hoare lab checks annotations on a finite test suite, not all states of an unbounded program. The BDD builder enumerates assignments rather than implementing a scalable APPLY package; it shows identical results for all 16 assignments and smaller diagrams with interleaved bits.
