# lsr

A minimal `ls`, in Rust. Lists a directory, sorted, and not much else.

## Why

Mostly to see where the time actually goes.

## Benchmark

50,000 files, macOS with M4, `hyperfine --warmup 3`:

| | mean | user | sys |
|---|---|---|---|
| `/bin/ls` | 149.9 ms | 120.1 | 29.0 |
| `lsr` | 24.0 ms | 8.3 | 14.9 |

**6.2× faster**, with byte-identical output (verified with `diff`).

Most of the gap is sorting. Running `/bin/ls -f` (unsorted) drops it to
41.4 ms, so collation costs it ~109 ms; `sort_unstable` on raw names costs
~3.6 ms. Same asymptotics, ~30× in the constant, `strcoll` under a locale
against comparing bytes.

The rest is fewer syscalls (no `stat` per entry) and no column formatting.

## Not implemented

Flags, colors, columns, `-l`, locale-aware
