# b32-codec

A small base32 encoder and decoder written in Rust. It uses only the standard library and is meant as a readable learning project for bit packing, padding rules, and command line argument parsing.

## Quick start

Build and encode a file:

```sh
cargo run -- encode sample.bin
```

For a file containing `hello`, the output is:

```text
NBSWY3DP
```

Decode a text file:

```sh
cargo run -- decode encoded.txt
```

If `encoded.txt` contains `NBSWY3DP`, the command writes `hello` to standard output.

## How it works

Base32 groups bits into five-bit values and maps each value to `A` through `Z` and `2` through `7`. Eight characters carry five bytes. When padding is on, the encoder adds `=` until the output length is a multiple of eight.

The decoder accepts upper or lower case input and ignores ASCII whitespace. It checks character validity, data length, padding length, and leftover bits before returning bytes.

## Options

| Flag | Applies to | Meaning |
| --- | --- | --- |
| `--no-padding` | encode | Omit `=` padding characters. |
| `--lowercase` | encode | Write the encoded text in lower case. |
| `-h`, `--help` | both | Print a short usage message. |

Commands are `encode` and `decode`. The input file is required. Encoded output and decoded bytes both go to standard output.

## Examples

Encode without padding:

```sh
printf 'hello' > sample.bin
cargo run -- encode sample.bin --no-padding
```

Output:

```text
NBSWY3DP
```

Decode lower case input:

```sh
printf 'nbswy3dp' > encoded.txt
cargo run -- decode encoded.txt
```

Output:

```text
hello
```

## Project layout

- `src/main.rs` handles arguments, file input, and output.
- `src/codec.rs` contains the encoder, decoder, and unit tests.

## Development and tests

Run the test suite with:

```sh
cargo test
```

## Limitations

The tool works with files that fit in memory. It does not add line breaks to encoded output. Decoded output is written directly to standard output, so use shell redirection when saving binary data.

This project is available under the MIT license.
