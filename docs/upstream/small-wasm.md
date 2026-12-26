**Problem**

Blood's empty wasm32 module is far smaller than Rust's, but a small program loses that lead as soon as it handles text. `--opt z` does not help much, because the scan kernels in `std` are unrolled by hand for native SIMD.

UTF-8 validation alone adds 5.9 KB to a module. In Rust it adds 0.8 KB. Counting words with `split` and `Map` ends up 10 KB larger than in Rust.

| Module | Blood 0.0.23 | Rust 1.101 |
|---|---:|---:|
| `length`: returns the length of a slice | 1,962 | 14,174 |
| `is_utf8`: validates a slice | 7,836 (**+5,874**) | 14,997 (**+823**) |
| `count_words`: `split`, then count in a `Map` | **30,336** | **19,820** |

Sizes are in bytes, straight from the build. Blood uses `--release --opt z --lto full`. Rust uses `opt-level=z`, fat LTO, `panic=abort` and overflow checks. After `wasm-opt -Oz` the picture is the same: validation adds 5,136 against 757, and `count_words` is 23,863 against 17,303.

In `count_words`, about a third of the 29.3 KB of code is scanning:

- **UTF-8 validation, 4.9 KB:** `validate_utf8_slow`, `kl_eval32`, `find_non_ascii`, `utf8_step_non_ascii`
- **Finding the separator, 4.7 KB:** `find_sep_end`, `find_byte_far`, `find_byte`, `scan_pair128`, `find_tail16`

These kernels work in blocks of 32 to 256 bytes with separate code for each shorter length. wasm32 has 16-byte vectors, so every `u8x32` step is emitted twice.

At `--opt z` the large validator is also slow on text that is not ASCII. On 200 KB of Japanese it runs at 0.65 GB/s, against 5.6 GB/s in a default `--release` build.

**Reproduction**

```sh
mkdir repro && cd repro
cat > package.blood <<'EOF'
Package { name: "repro", version: "0.1.0", ffi: Ffi { symbols: ["length", "is_utf8", "count_words"] } }
EOF
cat > length.blood <<'EOF'
namespace repro.length

@export("length") pub fn length(s: [u8]) -> u32 { s.len().to_u32() }
EOF
cat > is_utf8.blood <<'EOF'
namespace repro.is_utf8

@export("is_utf8") pub fn is_utf8(s: [u8]) -> u32 { if std.bytes.is_valid_utf8(s) { 1 } else { 0 } }
EOF
cat > count_words.blood <<'EOF'
namespace repro.count_words

/// How often the most frequent word occurs.
@export("count_words") pub fn count_words(s: [u8]) -> u32 {
    let text = s.to_str() ?? ""
    let seen = Map.new<str, u32>()
    for w in std.text.split(text, " ") { seen.insert(w.clone(), (seen.get(w) ?? 0) + 1) }
    let most: u32 = 0
    for n in seen.values() { most = std.num.max(most, n) }
    most
}
EOF
for m in length is_utf8 count_words; do
  blood build repro.$m --emit cdylib --target wasm32-unknown-unknown --release --opt z --lto full -o $m.wasm
done
wc -c *.wasm
```

<details>
<summary>The same three modules in Rust</summary>

```sh
mkdir repro-rust && cd repro-rust
cat > memory.rs <<'EOF'
use std::alloc::{alloc, dealloc, Layout};

#[no_mangle]
pub unsafe extern "C" fn bench_alloc(n: usize) -> *mut u8 {
    alloc(Layout::from_size_align_unchecked(n.max(1), 16))
}
#[no_mangle]
pub unsafe extern "C" fn bench_free(p: *mut u8, n: usize) {
    dealloc(p, Layout::from_size_align_unchecked(n.max(1), 16))
}
EOF
cat > length.rs <<'EOF'
mod memory;

#[no_mangle]
pub unsafe extern "C" fn length(p: *const u8, n: usize) -> u32 {
    std::slice::from_raw_parts(p, n).len() as u32
}
EOF
cat > is_utf8.rs <<'EOF'
mod memory;

#[no_mangle]
pub unsafe extern "C" fn is_utf8(p: *const u8, n: usize) -> u32 {
    std::str::from_utf8(std::slice::from_raw_parts(p, n)).is_ok() as u32
}
EOF
cat > count_words.rs <<'EOF'
mod memory;
use std::collections::HashMap;

/// How often the most frequent word occurs.
#[no_mangle]
pub unsafe extern "C" fn count_words(p: *const u8, n: usize) -> u32 {
    let text = std::str::from_utf8(std::slice::from_raw_parts(p, n)).unwrap_or("");
    let mut seen: HashMap<String, u32> = HashMap::new();
    for w in text.split(' ') {
        *seen.entry(w.to_string()).or_insert(0) += 1;
    }
    seen.values().copied().max().unwrap_or(0)
}
EOF
for m in length is_utf8 count_words; do
  rustc --edition 2021 --crate-type cdylib --target wasm32-unknown-unknown \
    -C opt-level=z -C lto=fat -C codegen-units=1 -C panic=abort -C strip=symbols -C overflow-checks=on \
    $m.rs -o $m.wasm
done
wc -c *.wasm
```

The Blood and Rust versions of `is_utf8` and `count_words` gave the same answers for 3,000 random texts, some of them with broken UTF-8.

</details>

**Proposed behavior**

A wasm32 module built with `--opt z` should not carry the unrolled kernels.

To see what is possible, I gave the loops in `std` that scan, compare, copy and format text a short version on Wasm. The scanning ones take 16 bytes at a time, then single bytes. The table compares `std` from `dev` at `d1e1043b` with and without that change. Both were built by the 0.0.23 compiler with `--opt z`:

| | `dev` | Short loops |
|---|---:|---:|
| `is_utf8` | 7,836 | 2,988 |
| `count_words` | 33,794 | 19,085 |
| `is_utf8` speed, 200 KB of Japanese | 0.65 GB/s | 1.6 GB/s |
| `is_utf8` speed, 200 KB of ASCII | 62 GB/s | 16 GB/s |

Both versions gave the same answers as Rust for the random texts above. More measurements, including formatting and JSON, are in https://github.com/mizchi/blood/pull/2.

**Alternatives**

- **Branch on `std.os.target() is .Wasm`.** This works today, and the experiment does it. It also changes builds made for speed: in a default `--release` build, `is_utf8` on Japanese text drops from 5.6 to 1.3 GB/s.
- **Let `std` see that a build is optimized for size.** I found no way to ask for that today. With it, `--opt z` could take the short loops and other builds could keep the fast ones.

**Environment**

`blood 0.0.23 (#304e45c1)`, Linux x86_64, wasm-ld 18.1.3, rustc 1.101.0, Binaryen 134, Node.js 22.24.0 for the speeds.
