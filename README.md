# dds-rs

Small Rust CLI for converting images between **DDS** and **PNG** formats. It wraps [`image_dds`](https://crates.io/crates/image_dds) for encoding/decoding and [`image`](https://crates.io/crates/image) for general image handling, exposing a simple flag-based interface.

## Features
- Convert `.dds` ➜ `.png`
- Convert `.png` ➜ `.dds` (BC3/RGBA, auto-generated mipmaps)
- Single-binary workflow driven by `clap`

## Requirements
- Rust toolchain with support for `edition = "2024"` (a recent stable or nightly toolchain)
- Cargo (bundled with Rust)

## Getting started
```bash
# build and run without installing
cargo run -- --to-png --file entry_0000.dds --output entry_0000.png

# or install locally
cargo install --path .
dds --version
```

## Usage
Exactly one of `--to-png` or `--to-dds` should be set.

```bash
# DDS -> PNG
dds --to-png --file path/to/input.dds --output path/to/output.png

# PNG -> DDS (BC3/RGBA + generated mipmaps)
dds --to-dds --file path/to/input.png --output path/to/output.dds
```

### Flags
- `--to-png` — convert a DDS file to PNG
- `--to-dds` — convert a PNG file to DDS
- `-f`, `--file <PATH>` — input file path
- `-o`, `--output <PATH>` — output file path

If neither conversion flag is set, the program exits without performing work.

## Notes
- PNG ➜ DDS uses `BC3RgbaUnorm` compression and auto-generated mipmaps via `image_dds`.
- DDS ➜ PNG decodes the top mip level and writes standard RGBA PNG output.

## Development
```bash
cargo fmt
cargo clippy
cargo test   # no tests yet, but keeps the workflow familiar
```
