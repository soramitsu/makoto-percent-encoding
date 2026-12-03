# Percent encoding

Import the local `percent_encoding` package for the byte operations of Rust
`percent-encoding` 2.3.2. Start with `empty`, `controls` or `non_alphanumeric`.
Build a custom ASCII escape set with `add`, `remove`, `union` and `complement`.
Set edits take bytes below 128. Encoding escapes every non-ASCII byte and
selected ASCII bytes with uppercase hexadecimal digits.

`encoded_len` and `decoded_len` size caller buffers. `encode` and `decode`
return the number written, preserving any unused suffix. Insufficient space
returns `None` and preserves the entire destination. Decoding accepts mixed
hex case, preserves literal plus signs and malformed escapes, and processes
each escape once. Decoded bytes can include NUL and invalid UTF-8.

Torii's separate URI component helper leaves `-._~` unescaped and requires
UTF-8 on decode. To reproduce that policy with the byte API, remove those
four bytes from `non_alphanumeric` and validate decoded text as UTF-8.
Form handling, text adapters and release proofs remain separate work.

Run from the package directory.

```sh
kamotsu test --native
cargo fetch --locked --manifest-path conformance/Cargo.toml
python3 conformance/compare.py --kamotsu "$(command -v kamotsu)"
```

After the one-time Cargo fetch, the comparison runs offline. It checks every
input byte under six escape sets, a mixed malformed stream, and every possible
byte in each hex position against the locked Rust crate. Outside the current
arm64 macOS native target, run `test` and use `--backend interpreter`.

## Use with Kamotsu

This [Makoto](https://github.com/soramitsu/makoto) source library uses the package name `percent_encoding`. With a matching Kamotsu toolchain on your path, run these commands from a directory for sibling checkouts.

```sh
git clone https://github.com/soramitsu/makoto-hex.git hex
git clone https://github.com/soramitsu/makoto-percent-encoding.git percent_encoding
kamotsu --package percent_encoding check
kamotsu --package percent_encoding test
```

A sibling application can import the package from its `Kamotsu.toml`.

```toml
[dependencies]
percent_encoding = { path = "../percent_encoding" }
```

## License

[Apache License 2.0](LICENSE).
