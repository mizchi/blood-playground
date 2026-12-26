# fsst

Compresses many short texts, such as paths, names or lines of a log, so that each of them can still be read alone. Ordinary compressors need a long stretch of data to do well, and to read one line they have to unpack all that comes before it. FSST learns up to 255 pieces of 1 to 8 bytes that occur often, and writes each of them as one byte. Texts often shrink to a third or a half.

A port of the Rust crate [`fsst`](https://crates.io/crates/fsst) 15.0.0, which is part of [Lance](https://github.com/lance-format/lance). The method is from the paper [FSST: Fast Random Access String Compression](https://www.vldb.org/pvldb/vol13/p2649-boncz.pdf). Written for [Blood](https://blood-lang.org/) 0.0.23.

```sh
blood pkg add github:mizchi/blood_libs@fsst-v0.1.0 --path pkgs/fsst
```

```blood
let paths = ["src/pages/user$k/index.html" for k in 0u64..2000]
let p = fsst.pack(paths)?
std.text.from_utf8_lossy(p.get(1234)?) // => "src/pages/user1234/index.html"
assert p.len() == 2000 && p.data().len() < 15000
```

| Call | What it does |
| --- | --- |
| `pack(texts)` | Compresses a list of texts |
| `compress(data, offsets)` | The same for texts that lie in one buffer: text `k` is `data[offsets[k]..offsets[k + 1]]` |
| `get(k)` | Reads one text |
| `decompress()` | Reads all of them into one buffer, with where each starts |
| `table()`, `data()`, `offsets()` | What to store. `Packed.from_parts` puts it together again |

If all texts together are shorter than 32 KiB (`LEAST_SIZE`), they are kept as they are, as in the crate, and `is_on()` is false. Reading them works in the same way.

## One table for many texts

An `Encoder` learns from some texts and compresses others, also when they come one at a time. There is no least size here. Its table takes 2,312 bytes.

```blood
let data = "GET /index.html 200GET /about.html 200GET /index.html 404"
let e = fsst.Encoder.train(data, [0, 19, 38, 57])?
let code = e.encode("GET /about.html 404")
assert code.len() < 10
// The table is all that is needed to read the texts elsewhere.
let d = fsst.Decoder.from_bytes(e.to_bytes())?
std.text.from_utf8_lossy(d.decode(code)?) // => "GET /about.html 404"
```

A byte that is not in the table takes two bytes. So a text never grows to more than twice its size, but texts unlike those that were learned from do grow. `encode_all` and `decode_all` are for many texts in one buffer.

Equal texts give equal codes, so with one table two texts can be compared for equality without reading them. The order of the codes is not the order of the texts.

<!-- speed -->
## Speed

How fast the port is when the crate is 1: above 1 it is faster, below 1 slower. Both got the same input and gave the same output. [How it was measured](../../bench/CRATES.md).

| | What is measured | Crate | Speed |
| --- | --- | --- | ---: |
| `compress` | Compress 4,000 paths, 74 KB in all | `fsst` 15.0.0 | 1.50 |
| `compress_text` | Compress 1 MB of English, line by line | `fsst` 15.0.0 | 2.21 |
| `decompress` | Decompress 1 MB of English | `fsst` 15.0.0 | 0.82 |
| `get` | Read 4,000 compressed paths one by one, in any order | `fsst` 15.0.0 | 1.37 |
<!-- /speed -->

## Differences from the crate

| Here | In the crate |
| --- | --- |
| `compress`, `pack` | `compress` |
| `Packed.decompress`, `Decoder.decode_all` | `decompress` |
| `Packed.get`, `Decoder.decode` | A call of `decompress` with two offsets |
| `Encoder` | Not public |

- For the same texts, the table, the compressed bytes and the offsets are the same as those of the crate, byte for byte. Each can read what the other wrote.
- The crate writes into buffers that you give it, and fails if they are too small. The port makes them.
- Offsets are `u32`, so the texts of one call can have 4 GiB together, before and after. The crate also takes 64-bit offsets.
- To find the next piece, the last one has to be known, and the processor waits for that. The port compresses four parts of the texts at the same time, so that there is something to do meanwhile.
- A code that is not in the table gives nothing, as in the crate. A text that ends in the middle of a code fails with `CutShort`.

## Licence

Apache-2.0. The copyright notice of the original is in [LICENSE](LICENSE).
