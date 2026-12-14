# cli-cat

A POSIX-compatible Unix `cat` utility in Rust for concatenating files and standard input streams. Supports fast-path zero-scan copying (`io::copy`), line numbering (`-n`, `-b`), blank-line squeezing (`-s`), end-of-line markers (`-E`), and continuous state across multiple input files.

---

## Architecture

```text
  files / stdin --> [ src/main.rs: clap Parser + 64 KiB BufReader/BufWriter ]
                                        |
                                        v
                     [ src/lib.rs: cat_stream(R, W, CatOptions, &mut CatState) ]
                                        |
                    +-------------------+-------------------+
                    | No line flags                         | -n / -b / -s / -E
                    v                                       v
           io::copy(&mut reader, writer)          read_until(b'\n') -> squeeze (-s)
           (raw binary fast path)                 -> line number (-b / -n) -> $ (-E)
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | `CatOptions`, cross-file `CatState`, fast-path `io::copy`, and byte-level line formatter. |
| `src/main.rs` | `clap` CLI parsing, `-b` over `-n` precedence, `BufWriter` buffering, and `BrokenPipe` handling. |
| `tests/cli.rs` | Subprocess integration tests covering multi-file concatenation, flags, stdin, and error exits. |

---

## Design Decisions & Trade-Offs

- **Dual-Path Streaming (Fast Copy vs. Line Processing):** When no line flags are passed, `cat_stream` delegates directly to `io::copy`, avoiding line scanning completely.
- **Byte-Based Line Reading (`read_until(b'\n')`):** Uses raw `Vec<u8>` buffers instead of `String` so non-UTF-8 binary files can still be passed through `-n` or `-E` without failing decoding.
- **Continuous `CatState` Across Files:** Line numbers and blank-line squeezing persist across file boundaries, matching GNU/POSIX `cat`.
- **Graceful `BrokenPipe` Handling:** When piped into `head` or `less`, `BrokenPipe` exits cleanly (`0`) without printing spurious stderr noise.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Time Complexity | `O(N)` | Single linear streaming pass over `N` bytes. |
| Space Complexity | `O(L)` | 64 KiB I/O buffers + single line buffer (`O(1)` on fast path). |

---

## Edge Cases Handled

- Binary files containing arbitrary `0x00`/`0xFF` bytes.
- `-b` taking precedence over `-n` when both are supplied (`-nb`).
- Consecutive blank lines spanning across the boundary of two concatenated files with `-s`.
- Missing trailing newline on the final line of a file.
- Partial failures across multiple file arguments (prints error to stderr, continues remaining files, returns non-zero).

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-cat file1.txt file2.txt
./target/release/cli-cat -bsE notes.txt
cat data.txt | ./target/release/cli-cat -n

make test && make lint
```

---

## Key Engineering Learnings

- **Buffering stdout Matters:** Locking stdout once and wrapping it in a 64 KiB `BufWriter` eliminates per-line `write(2)` syscalls under `-n`.
- **Byte Buffers Beat `String` for Unix Filters:** `BufRead::read_until(b'\n')` handles arbitrary encodings and binary streams cleanly while reusing a single `Vec<u8>` allocation.
