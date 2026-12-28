# wx-encoding

Rust port of the escaping functions in `src/lang/encoding.c` from
[heisz/toolkit](https://github.com/heisz/toolkit) (MIT, J.M. Heisz). `WXIndent` is not ported.

Behaviour intentionally matches the C code, including accepting some invalid
UTF-8 in JSON escaping. Ported with AI assistance.

    cargo test

`compare/` holds the harness (`h.c`) and random-input script (`fuzz.py`) used to
compare output with the C version. URI unescaping is compared up to the first NUL.

To rerun: `cargo build --release`, then in `compare/` build `h.c` as `c` together
with `encoding.c`, `buffer.c` and `mem.c` from `../../src`, and run `python3 fuzz.py`.
