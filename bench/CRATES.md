# Speed of the ports against the original crates

`just crates-bench` gives [the ports of Rust crates](../CRATES.md) and the crates themselves the same input. It checks that both return the same output, and measures them in turns in one process. It fails if any output differs. Blood and Rust are required.

```sh
just crates-bench              # everything; the first run compiles for several minutes
just crates-bench css bzip2    # only these packages
just crates-bench css.parse    # only this scene
just crates-bench --write      # measure everything and rewrite the table below, and those in the READMEs
just crates-bench --index      # do not measure: make the list in pkgs/README.md again from the table below
just crates-bench --check 1000 # do not measure: compare the data structures on 1,000 random inputs each
```

`--samples` and `--rounds` set how much is measured. The measurements are saved in `dist/crates/bench.json`.

## Results

Intel Xeon 2.30 GHz (a virtual machine with 4 cores), Ubuntu 24.04, Blood 0.0.23, Rust 1.98.0. Times are for one pass over the input. "Ratio" is the time of the original divided by the time of the port: **above 1 the port is faster, below 1 it is slower**.

<!-- results -->
294 scenes from 157 packages. The port is more than 1.1 times as fast in 197, about the same in 58, and slower in 39, of which 6 are more than 5 times slower. The median ratio is 1.33.

| Package and scene | What is measured | Original | Its time | Port | Ratio |
| --- | --- | --- | ---: | ---: | ---: |
| [`aes`](../pkgs/aes) `ctr` | AES-128-CTR of 64 KiB | `aes` 0.9.4 | 8.41 µs | 67.6 µs | 0.12 |
| [`aho_corasick`](../pkgs/aho_corasick) `build` | Build a finder for 4,000 paths | `daachorse` 5.1.0 | 6.06 ms | 5.08 ms | 1.19 |
| [`aho_corasick`](../pkgs/aho_corasick) `chars` | Find 500 words in 100 KB of Japanese | `daachorse` 5.1.0 | 270 µs | 298 µs | 0.90 |
| [`aho_corasick`](../pkgs/aho_corasick) `find` | Find 500 words in 100 KB of English | `daachorse` 5.1.0 | 378 µs | 425 µs | 0.89 |
| [`aho_corasick`](../pkgs/aho_corasick) `rare` | Find 20 rare words in 100 KB of English | `daachorse` 5.1.0 | 50.6 µs | 39.0 µs | 1.30 |
| [`approx`](../pkgs/approx) `near` | Compare 5,000 pairs | `approx` 0.5.1 | 9.89 µs | 8.21 µs | 1.20 |
| [`arraydeque`](../pkgs/arraydeque) `queue` | 10,000 pushes and pops at both ends | `arraydeque` 0.5.1 | 50.0 µs | 68.3 µs | 0.73 |
| [`atlas`](../pkgs/atlas) `allocate` | Place 500 rectangles in 1024 x 1024 | `etagere` 0.3.1 | 13.7 µs | 10.6 µs | 1.29 |
| [`bech32`](../pkgs/bech32) `decode` | 200 keys of 32 bytes | `bech32` 0.12.0 | 88.8 µs | 42.9 µs | 2.07 |
| [`bech32`](../pkgs/bech32) `encode` | 200 keys of 32 bytes | `bech32` 0.12.0 | 66.0 µs | 30.0 µs | 2.20 |
| [`bidi`](../pkgs/bidi) `levels` | 64 KiB of Hebrew, Arabic and English | `unicode-bidi` 0.3.18 | 2.38 ms | 1.34 ms | 1.78 |
| [`bimap`](../pkgs/bimap) `insert` | Insert 5,000 pairs, look each up both ways | `bimap` 0.6.3 | 751 µs | 92.9 µs | 8.09 |
| [`bincode`](../pkgs/bincode) `postcard` | Write 1,000 records | `postcard` 1.2.0 | 35.5 µs | 20.1 µs | 1.77 |
| [`bincode`](../pkgs/bincode) `read` | 1,000 records in the standard format of version 2 | `bincode` 2.0.1 | 100 µs | 61.4 µs | 1.63 |
| [`bincode`](../pkgs/bincode) `write` | 1,000 records in the standard format of version 2 | `bincode` 2.0.1 | 14.6 µs | 17.0 µs | 0.86 |
| [`bip39`](../pkgs/bip39) `encode` | 200 phrases of 24 words | `bip39` 3.0.0 | 109 µs | 25.6 µs | 4.27 |
| [`bip39`](../pkgs/bip39) `seed` | One seed, 2,048 rounds of HMAC-SHA-512 | `bip39` 3.0.0 | 836 µs | 764 µs | 1.09 |
| [`bit_packing`](../pkgs/bit_packing) `pack` | Pack 10,240 numbers in rising order | `bitpacking` 0.9.3 | 2.75 µs | 2.60 µs | 1.06 |
| [`bit_packing`](../pkgs/bit_packing) `unpack` | Unpack 10,240 numbers in rising order | `bitpacking` 0.9.3 | 2.27 µs | 1.99 µs | 1.14 |
| [`bit_vec`](../pkgs/bit_vec) `logic` | Or, and, xor and count of 100,000 bits | `bit-vec` 0.8.0 | 1.52 µs | 1.16 µs | 1.30 |
| [`bit_vec`](../pkgs/bit_vec) `push` | Push 20,000 bits and set 5,000 | `bit-vec` 0.8.0 | 36.2 µs | 21.3 µs | 1.70 |
| [`bit_vec`](../pkgs/bit_vec) `read` | Read 100,000 bits one by one | `bit-vec` 0.8.0 | 62.0 µs | 59.0 µs | 1.05 |
| [`blowfish`](../pkgs/blowfish) `bcrypt` | bcrypt with cost 5 | `bcrypt` 0.19.3 | 1.75 ms | 1.78 ms | 0.98 |
| [`blowfish`](../pkgs/blowfish) `cbc` | Blowfish-CBC of 64 KiB | `blowfish` 0.10.0 | 482 µs | 481 µs | 1.00 |
| [`bm25`](../pkgs/bm25) `search` | 20 searches among 300 documents | `bm25` 2.3.2 | 1.94 ms | 652 µs | 2.97 |
| [`borsh`](../pkgs/borsh) `read` | 1,000 records | `borsh` 1.9.0 | 82.1 µs | 31.7 µs | 2.59 |
| [`borsh`](../pkgs/borsh) `write` | 1,000 records | `borsh` 1.9.0 | 8.09 µs | 9.41 µs | 0.86 |
| [`bs58`](../pkgs/bs58) `decode` | 200 keys of 32 bytes | `bs58` 0.5.1 | 69.6 µs | 20.5 µs | 3.40 |
| [`bs58`](../pkgs/bs58) `encode` | 200 keys of 32 bytes | `bs58` 0.5.1 | 146 µs | 92.2 µs | 1.58 |
| [`bson`](../pkgs/bson) `decode` | 300 records | `bson` 3.1.0 | 490 µs | 167 µs | 2.92 |
| [`bson`](../pkgs/bson) `encode` | 300 records | `bson` 3.1.0 | 48.2 µs | 42.3 µs | 1.14 |
| [`bzip2`](../pkgs/bzip2) `compress` | 128 KiB of English text, level 9 | `bzip2` 0.6.1 | 7.58 ms | 5.88 ms | 1.29 |
| [`bzip2`](../pkgs/bzip2) `decompress` | 128 KiB of English text | `bzip2` 0.6.1 | 1.92 ms | 1.81 ms | 1.06 |
| [`caseless`](../pkgs/caseless) `compatibility` | Compare 8 KiB with its upper case | `caseless` 0.2.2 | 507 µs | 390 µs | 1.30 |
| [`caseless`](../pkgs/caseless) `fold` | 64 KiB in many scripts | `caseless` 0.2.2 | 481 µs | 400 µs | 1.20 |
| [`cassowary`](../pkgs/cassowary) `layout` | A row of 30 boxes, resized 20 times | `cassowary` 0.3.0 | 993 µs | 377 µs | 2.63 |
| [`cesu8`](../pkgs/cesu8) `decode` | 64 KiB in many scripts | `cesu8` 1.1.0 | 105 µs | 22.5 µs | 4.66 |
| [`cesu8`](../pkgs/cesu8) `encode` | 64 KiB in many scripts | `cesu8` 1.1.0 | 122 µs | 66.7 µs | 1.83 |
| [`cfb`](../pkgs/cfb) `read` | 40 streams, 105 KiB | `cfb` 0.17.0 | 60.7 µs | 34.4 µs | 1.77 |
| [`cipher`](../pkgs/cipher) `cbc_decrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 7.87 µs | 85.4 µs | 0.09 |
| [`cipher`](../pkgs/cipher) `cbc_encrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 51.8 µs | 329 µs | 0.16 |
| [`cipher`](../pkgs/cipher) `ccm` | AES-128-CCM of 64 KiB | `ccm` 0.6.1 | 50.9 µs | 241 µs | 0.21 |
| [`cipher`](../pkgs/cipher) `cmac` | AES-128-CMAC of 64 KiB | `cmac` 0.8.0 | 34.6 µs | 219 µs | 0.16 |
| [`cipher`](../pkgs/cipher) `key_wrap` | Wrap 200 keys of 32 bytes | `aes-kw` 0.3.1 | 69.6 µs | 430 µs | 0.16 |
| [`cityhash`](../pkgs/cityhash) `128` | 64 KiB, version 1.1.0 | `cityhash-rs` 1.0.1 | 3.38 µs | 3.33 µs | 1.01 |
| [`cobs`](../pkgs/cobs) `decode` | 64 KiB | `cobs` 0.5.1 | 62.0 µs | 29.7 µs | 2.09 |
| [`cobs`](../pkgs/cobs) `encode` | 64 KiB | `cobs` 0.5.1 | 37.9 µs | 12.2 µs | 3.11 |
| [`color_quant`](../pkgs/color_quant) `learn` | 256 colours for 128 x 128 pixels | `color_quant` 1.1.0 | 980 µs | 743 µs | 1.32 |
| [`complex`](../pkgs/complex) `arithmetic` | 10,000 steps of z * w + c, then a division | `num-complex` 0.4.6 | 85.2 µs | 87.8 µs | 0.97 |
| [`complex`](../pkgs/complex) `exp` | exp and ln of 1,000 numbers | `num-complex` 0.4.6 | 44.5 µs | 52.3 µs | 0.85 |
| [`crc`](../pkgs/crc) `16` | CRC-16/XMODEM of 64 KiB | `crc` 3.4.0 | 158 µs | 36.4 µs | 4.36 |
| [`crc`](../pkgs/crc) `32` | CRC-32/ISO-HDLC of 64 KiB | `crc` 3.4.0 | 130 µs | 32.0 µs | 4.08 |
| [`css`](../pkgs/css) `parse` | 600 rules, 100 KiB | `cssparser` 0.37.0 | 1.10 ms | 1.15 ms | 0.96 |
| [`css`](../pkgs/css) `tokenize` | 600 rules, 100 KiB | `cssparser` 0.37.0 | 961 µs | 881 µs | 1.09 |
| [`cvss`](../pkgs/cvss) `score` | 500 vectors | `cvss` 3.0.0 | 213 µs | 68.0 µs | 3.13 |
| [`data_url`](../pkgs/data_url) `parse` | 64 KiB in base64 | `data-url` 0.3.2 | 99.4 µs | 13.1 µs | 7.59 |
| [`ddsketch`](../pkgs/ddsketch) `add` | Add 10,000 numbers, read 4 quantiles | `sketches-ddsketch` 0.4.2 | 59.4 µs | 58.9 µs | 1.01 |
| [`delaunay`](../pkgs/delaunay) `bulk` | Triangulate 10,000 points at once | `spade` 2.15.1 | 3.57 ms | 3.89 ms | 0.92 |
| [`delaunay`](../pkgs/delaunay) `grid` | Triangulate a grid of 70 × 70 points at once | `spade` 2.15.1 | 2.25 ms | 1.17 ms | 1.93 |
| [`delaunay`](../pkgs/delaunay) `insert` | Insert 5,000 points one by one | `spade` 2.15.1 | 5.83 ms | 5.19 ms | 1.12 |
| [`delaunay`](../pkgs/delaunay) `insert_layers` | The same, with coarser copies that speed up the search | `spade` 2.15.1 | 2.50 ms | 2.27 ms | 1.10 |
| [`delaunay`](../pkgs/delaunay) `keep` | Add 200 edges that must stay to 5,000 points | `spade` 2.15.1 | 702 µs | 520 µs | 1.35 |
| [`delaunay`](../pkgs/delaunay) `lines` | Everything that 100 lines meet among 5,000 points | `spade` 2.15.1 | 432 µs | 343 µs | 1.26 |
| [`delaunay`](../pkgs/delaunay) `locate` | Find 2,000 points among 5,000 | `spade` 2.15.1 | 3.02 ms | 2.72 ms | 1.11 |
| [`delaunay`](../pkgs/delaunay) `locate_layers` | The same, with coarser copies | `spade` 2.15.1 | 649 µs | 556 µs | 1.17 |
| [`delaunay`](../pkgs/delaunay) `natural` | Natural neighbour interpolation at 2,000 points among 5,000 | `spade` 2.15.1 | 3.64 ms | 3.15 ms | 1.16 |
| [`delaunay`](../pkgs/delaunay) `range` | The points in 500 circles, 25 of 5,000 in each | `spade` 2.15.1 | 2.75 ms | 2.44 ms | 1.12 |
| [`delaunay`](../pkgs/delaunay) `refine` | A mesh of about 3,000 triangles in a ring of 200 corners, no angle below 30° | `spade` 2.15.1 | 1.39 ms | 825 µs | 1.69 |
| [`delaunay`](../pkgs/delaunay) `remove` | Remove 1,000 of 5,000 points | `spade` 2.15.1 | 648 µs | 494 µs | 1.31 |
| [`demangle`](../pkgs/demangle) `demangle` | 1,000 symbols, old and new | `rustc-demangle` 0.1.28 | 318 µs | 237 µs | 1.34 |
| [`des`](../pkgs/des) `triple_cbc` | 3DES-CBC of 16 KiB | `des` 0.9.0 | 1.23 ms | 931 µs | 1.32 |
| [`deunicode`](../pkgs/deunicode) `ascii` | 64 KiB in many scripts | `deunicode` 1.6.2 | 253 µs | 173 µs | 1.46 |
| [`diagnostic`](../pkgs/diagnostic) `render` | One error with 3 labels in 40 lines | `annotate-snippets` 0.12.18 | 4.20 µs | 4.16 µs | 1.01 |
| [`distr`](../pkgs/distr) `gamma` | 10,000 numbers | `rand_distr` 0.6.0 | 46.1 µs | 50.5 µs | 0.91 |
| [`distr`](../pkgs/distr) `normal` | 10,000 numbers | `rand_distr` 0.6.0 | 20.4 µs | 20.8 µs | 0.98 |
| [`double_array`](../pkgs/double_array) `build` | Build a double array of 4,000 paths | `yada` 0.7.0 | 32.2 ms | 3.72 ms | 8.64 |
| [`double_array`](../pkgs/double_array) `get` | Look up 4,000 paths | `yada` 0.7.0 | 169 µs | 166 µs | 1.02 |
| [`double_array`](../pkgs/double_array) `prefixes` | Find the words at every place of 10 kB of text | `yada` 0.7.0 | 64.7 µs | 38.0 µs | 1.71 |
| [`ego_tree`](../pkgs/ego_tree) `build` | Append 5,000 nodes to parents all over the tree | `ego-tree` 0.11.1 | 56.9 µs | 71.2 µs | 0.80 |
| [`ego_tree`](../pkgs/ego_tree) `move` | Move 5,000 nodes under the root | `ego-tree` 0.11.1 | 37.2 µs | 38.5 µs | 0.97 |
| [`ego_tree`](../pkgs/ego_tree) `walk` | Visit 5,000 nodes in order | `ego-tree` 0.11.1 | 41.3 µs | 37.0 µs | 1.12 |
| [`email`](../pkgs/email) `parse` | 1,000 addresses | `email_address` 0.2.10 | 275 µs | 81.6 µs | 3.37 |
| [`encoding`](../pkgs/encoding) `latin_decode` | 64 KiB of windows-1252 | `encoding_rs` 0.8.44 | 21.4 µs | 19.4 µs | 1.10 |
| [`encoding`](../pkgs/encoding) `sjis_decode` | 48 KiB of Japanese in Shift_JIS | `encoding_rs` 0.8.44 | 116 µs | 83.1 µs | 1.40 |
| [`encoding`](../pkgs/encoding) `sjis_encode` | 64 KiB of Japanese to Shift_JIS | `encoding_rs` 0.8.44 | 626 µs | 153 µs | 4.10 |
| [`fax`](../pkgs/fax) `decode` | 512 x 400 pixels, Group 4 | `fax` 0.2.7 | 749 µs | 294 µs | 2.54 |
| [`fax`](../pkgs/fax) `encode` | 512 x 400 pixels, Group 4 | `fax` 0.2.7 | 732 µs | 352 µs | 2.08 |
| [`fsst`](../pkgs/fsst) `compress` | Compress 4,000 paths, 74 KB in all | `fsst` 15.0.0 | 1.05 ms | 736 µs | 1.42 |
| [`fsst`](../pkgs/fsst) `compress_text` | Compress 1 MB of English, line by line | `fsst` 15.0.0 | 3.24 ms | 1.45 ms | 2.24 |
| [`fsst`](../pkgs/fsst) `decompress` | Decompress 1 MB of English | `fsst` 15.0.0 | 173 µs | 218 µs | 0.79 |
| [`fsst`](../pkgs/fsst) `get` | Read 4,000 compressed paths one by one, in any order | `fsst` 15.0.0 | 103 µs | 79.2 µs | 1.30 |
| [`fst`](../pkgs/fst) `build` | Build a map of 4,000 paths | `fst` 0.4.7 | 2.76 ms | 980 µs | 2.82 |
| [`fst`](../pkgs/fst) `fuzzy` | Find 5 words within 2 changes among 4,000 paths | `fst` 0.4.7 | 46.3 µs | 51.2 µs | 0.90 |
| [`fst`](../pkgs/fst) `get` | Look up 4,000 paths | `fst` 0.4.7 | 850 µs | 1.17 ms | 0.73 |
| [`fst`](../pkgs/fst) `stream` | Go through a map of 4,000 paths | `fst` 0.4.7 | 670 µs | 622 µs | 1.08 |
| [`fst`](../pkgs/fst) `union` | Merge three maps of 2,000 paths | `fst` 0.4.7 | 1.50 ms | 1.25 ms | 1.20 |
| [`fuse_filter`](../pkgs/fuse_filter) `build` | Build a filter of 50,000 numbers | `xorf` 0.13.0 | 939 µs | 1.16 ms | 0.81 |
| [`fuse_filter`](../pkgs/fuse_filter) `contains` | Ask for 50,000 numbers | `xorf` 0.13.0 | 125 µs | 127 µs | 0.99 |
| [`gcm_siv`](../pkgs/gcm_siv) `seal` | AES-256-GCM-SIV of 64 KiB | `aes-gcm-siv` 0.12.1 | 13.7 µs | 107 µs | 0.13 |
| [`graphql`](../pkgs/graphql) `parse` | 150 queries, 30 KiB | `graphql-parser` 0.4.1 | 1.07 ms | 360 µs | 2.96 |
| [`graphql`](../pkgs/graphql) `print` | 150 queries, 30 KiB | `graphql-parser` 0.4.1 | 28.7 µs | 28.9 µs | 0.99 |
| [`grid`](../pkgs/grid) `insert` | Insert 20 columns and 20 rows, take 20 away | `grid` 0.18.0 | 339 µs | 404 µs | 0.84 |
| [`grid`](../pkgs/grid) `turn` | Turn a grid of 100 by 80 and flip it | `grid` 0.18.0 | 4.94 µs | 8.81 µs | 0.56 |
| [`half`](../pkgs/half) `from_f32` | 10,000 numbers to binary16 | `half` 2.7.1 | 10.1 µs | 10.4 µs | 0.98 |
| [`half`](../pkgs/half) `to_f32` | 10,000 numbers from binary16 | `half` 2.7.1 | 18.5 µs | 18.5 µs | 1.00 |
| [`handlebars`](../pkgs/handlebars) `render` | A table of 200 rows | `handlebars` 6.4.4 | 174 µs | 70.1 µs | 2.48 |
| [`hashbag`](../pkgs/hashbag) `count` | Count 10,000 numbers of 1,000 kinds | `hashbag` 0.1.13 | 104 µs | 45.3 µs | 2.29 |
| [`hashbag`](../pkgs/hashbag) `difference` | What one bag of 5,000 has more than another | `hashbag` 0.1.13 | 52.3 µs | 26.8 µs | 1.96 |
| [`hdr`](../pkgs/hdr) `encode` | Write a histogram of 10,000 values | `hdrhistogram` 7.6.0 | 4.21 µs | 4.27 µs | 0.98 |
| [`hdr`](../pkgs/hdr) `record` | Record 10,000 values, read 4 quantiles | `hdrhistogram` 7.6.0 | 31.7 µs | 31.6 µs | 1.00 |
| [`heck`](../pkgs/heck) `camel` | 1,000 names to UpperCamelCase | `heck` 0.5.0 | 382 µs | 108 µs | 3.53 |
| [`heck`](../pkgs/heck) `snake` | 1,000 names to snake_case | `heck` 0.5.0 | 379 µs | 116 µs | 3.26 |
| [`html_parser`](../pkgs/html_parser) `parse` | A page of 40 KiB | `html5ever` 0.39.0 | 729 µs | 332 µs | 2.19 |
| [`http_auth`](../pkgs/http_auth) `parse` | 500 headers | `http-auth` 0.1.10 | 857 µs | 341 µs | 2.52 |
| [`http_range`](../pkgs/http_range) `parse` | 1,000 headers | `http-range-header` 0.4.2 | 101 µs | 103 µs | 0.98 |
| [`humantime`](../pkgs/humantime) `format` | 1,000 durations | `humantime` 2.4.0 | 242 µs | 196 µs | 1.24 |
| [`humantime`](../pkgs/humantime) `parse` | 1,000 durations | `humantime` 2.4.0 | 62.9 µs | 54.0 µs | 1.17 |
| [`inflector`](../pkgs/inflector) `plural` | 1,000 words | `Inflector` 0.11.4 | 920 µs | 356 µs | 2.58 |
| [`inflector`](../pkgs/inflector) `table_case` | 1,000 names | `Inflector` 0.11.4 | 1.07 ms | 508 µs | 2.11 |
| [`ini`](../pkgs/ini) `parse` | 2,000 entries in 100 sections | `rust-ini` 0.21.3 | 728 µs | 330 µs | 2.21 |
| [`interner`](../pkgs/interner) `intern` | 10,000 words, 1,000 of them different | `string-interner` 0.20.0 | 114 µs | 127 µs | 0.90 |
| [`interval_tree`](../pkgs/interval_tree) `build` | Build a tree of 5,000 intervals | `sif-itree` 0.4.1 | 74.1 µs | 96.7 µs | 0.77 |
| [`interval_tree`](../pkgs/interval_tree) `query` | 2,000 queries of 5,000 intervals | `sif-itree` 0.4.1 | 198 µs | 260 µs | 0.76 |
| [`iri`](../pkgs/iri) `parse` | 500 addresses, normalized | `iri-string` 0.7.16 | 249 µs | 246 µs | 1.01 |
| [`iso8601`](../pkgs/iso8601) `parse` | 1,000 moments | `ixdtf` 0.6.7 | 27.5 µs | 29.4 µs | 0.93 |
| [`itertools`](../pkgs/itertools) `combinations` | 4 out of 24 items, 10,626 combinations | `itertools` 0.14.0 | 120 µs | 50.6 µs | 2.37 |
| [`itertools`](../pkgs/itertools) `kmerge` | Merge 64 sorted lists of 128 numbers | `itertools` 0.14.0 | 178 µs | 195 µs | 0.91 |
| [`itertools`](../pkgs/itertools) `unique` | Unique values of 10,000 numbers | `itertools` 0.14.0 | 170 µs | 79.1 µs | 2.15 |
| [`js_number`](../pkgs/js_number) `format` | 10,000 numbers | `ryu-js` 1.0.4 | 530 µs | 318 µs | 1.67 |
| [`json5`](../pkgs/json5) `parse` | 90 KiB with comments | `json5` 1.3.8 | 546 µs | 414 µs | 1.32 |
| [`json5`](../pkgs/json5) `print` | 300 records | `json5` 1.3.8 | 554 µs | 170 µs | 3.27 |
| [`json_canonical`](../pkgs/json_canonical) `print` | 300 records | `serde_json_canonicalizer` 0.4.1 | 537 µs | 127 µs | 4.24 |
| [`json_comments`](../pkgs/json_comments) `strip` | 90 KiB with comments | `json-strip-comments` 3.1.3 | 72.8 µs | 28.9 µs | 2.52 |
| [`json_patch`](../pkgs/json_patch) `apply` | 600 changes to 200 records | `json-patch` 4.2.0 | 278 µs | 188 µs | 1.48 |
| [`json_patch`](../pkgs/json_patch) `merge` | One object of 200 members onto another | `json-patch` 4.2.0 | 49.0 µs | 31.9 µs | 1.54 |
| [`json_schema`](../pkgs/json_schema) `accepts` | 300 records | `jsonschema` 0.46.10 | 39.8 µs | 64.8 µs | 0.61 |
| [`jsonpath`](../pkgs/jsonpath) `query` | Three queries on 300 records | `jsonpath-rust` 1.0.13 | 447 µs | 74.1 µs | 6.03 |
| [`lab`](../pkgs/lab) `ciede2000` | 1,000 pairs of colours | `deltae` 0.3.2 | 150 µs | 134 µs | 1.12 |
| [`langid`](../pkgs/langid) `parse` | Parse and maximise 1,000 tags | `unic-langid` 0.9.6 | 86.3 µs | 87.7 µs | 0.98 |
| [`linebreak`](../pkgs/linebreak) `find` | 64 KiB of English text | `icu_segmenter` 2.4.0 | 605 µs | 325 µs | 1.86 |
| [`linked_list`](../pkgs/linked_list) `move` | Move each of 5,000 items after another, remove half, walk | `dlv-list` 0.6.0 | 71.2 µs | 99.3 µs | 0.72 |
| [`linkify`](../pkgs/linkify) `links` | 70 KiB of text with 300 links | `linkify` 0.12.0 | 25.5 µs | 18.9 µs | 1.35 |
| [`litemap`](../pkgs/litemap) `build` | Collect 5,000 pairs in any order | `litemap` 0.8.3 | 70.1 µs | 92.3 µs | 0.76 |
| [`litemap`](../pkgs/litemap) `get` | Look up 5,000 keys in a map of 5,000 | `litemap` 0.8.3 | 112 µs | 149 µs | 0.75 |
| [`litemap`](../pkgs/litemap) `insert` | Insert 1,000 pairs one by one | `litemap` 0.8.3 | 46.4 µs | 97.0 µs | 0.48 |
| [`louds`](../pkgs/louds) `build` | Build a trie of 4,000 paths | `trie-rs` 0.4.2 | 6.06 ms | 1.35 ms | 4.50 |
| [`louds`](../pkgs/louds) `children` | Visit the children of 20,000 nodes | `louds-rs` 0.7.0 | 9.41 ms | 254 µs | 37.07 |
| [`louds`](../pkgs/louds) `get` | Look up 4,000 paths | `trie-rs` 0.4.2 | 44.5 ms | 1.35 ms | 33.04 |
| [`louds`](../pkgs/louds) `parents` | Go up to the root from 2,000 nodes of 20,000 | `louds-rs` 0.7.0 | 12.1 ms | 579 µs | 20.95 |
| [`louds`](../pkgs/louds) `parse` | Read the shape of a tree of 20,000 nodes | `louds-rs` 0.7.0 | 522 µs | 109 µs | 4.78 |
| [`louds`](../pkgs/louds) `prefixes` | Find the words at every place of 10 kB of text | `trie-rs` 0.4.2 | 12.8 ms | 365 µs | 34.99 |
| [`louds`](../pkgs/louds) `starts` | Find the paths that start with each of 43 words, 4,000 in all | `trie-rs` 0.4.2 | 18.3 ms | 288 µs | 63.54 |
| [`louds`](../pkgs/louds) `type` | Type 500 paths, and ask after each letter what it is | `trie-rs` 0.4.2 | 10.1 ms | 206 µs | 49.05 |
| [`lzw`](../pkgs/lzw) `decode` | 256 x 256 pixels in 16 colours, GIF order | `weezl` 0.1.12 | 160 µs | 75.6 µs | 2.12 |
| [`lzw`](../pkgs/lzw) `encode` | 256 x 256 pixels in 16 colours, GIF order | `weezl` 0.1.12 | 832 µs | 453 µs | 1.84 |
| [`mail`](../pkgs/mail) `parse` | Text and an attachment, 100 KiB | `mailparse` 0.19.0 | 121 µs | 106 µs | 1.15 |
| [`mail_word`](../pkgs/mail_word) `encode` | 500 subjects in many scripts | `email-encoding` 0.4.4 | 75.6 µs | 61.9 µs | 1.22 |
| [`maxminddb`](../pkgs/maxminddb) `lookup` | 1,000 addresses, 200 networks | `maxminddb` 0.34.1 | 63.2 µs | 56.8 µs | 1.11 |
| [`min_max_heap`](../pkgs/min_max_heap) `build` | Heap order for 10,000 numbers | `min-max-heap` 1.3.0 | 50.5 µs | 44.3 µs | 1.14 |
| [`min_max_heap`](../pkgs/min_max_heap) `push_pop` | Push 5,000 and pop from both ends | `min-max-heap` 1.3.0 | 315 µs | 193 µs | 1.63 |
| [`multibase`](../pkgs/multibase) `base32` | Encode 64 KiB | `multibase` 0.9.3 | 30.4 µs | 19.3 µs | 1.58 |
| [`multibase`](../pkgs/multibase) `base32_decode` | Decode 102 KiB of text | `multibase` 0.9.3 | 31.8 µs | 15.1 µs | 2.11 |
| [`multibase`](../pkgs/multibase) `base62` | 1,000 numbers | `base62` 2.3.0 | 23.3 µs | 9.71 µs | 2.40 |
| [`multibase`](../pkgs/multibase) `varint` | Write and read 10,000 numbers | `unsigned-varint` 0.8.0 | 84.9 µs | 59.0 µs | 1.44 |
| [`multipart`](../pkgs/multipart) `parse` | 10 files, 64 KiB in all | `multer` 3.1.0 | 11.8 µs | 7.46 µs | 1.58 |
| [`murmur3`](../pkgs/murmur3) `128` | 64 KiB | `murmur3` 0.6.1 | 9.68 µs | 9.85 µs | 0.98 |
| [`murmur3`](../pkgs/murmur3) `32` | 64 KiB | `murmur3` 0.6.1 | 21.3 µs | 21.7 µs | 0.98 |
| [`nanoid`](../pkgs/nanoid) `generate` | 1,000 identifiers of 21 letters | `nanoid` 0.5.0 | 36.3 µs | 16.9 µs | 2.15 |
| [`natord`](../pkgs/natord) `sort` | Sort 1,000 file names | `natord` 1.0.9 | 345 µs | 211 µs | 1.64 |
| [`ndarray`](../pkgs/ndarray) `dot` | Multiply 64 x 64 matrices | `ndarray` 0.17.2 | 11.5 µs | 11.5 µs | 0.99 |
| [`ndarray`](../pkgs/ndarray) `fold_axis` | Sum the columns of a 256 x 256 array | `ndarray` 0.17.2 | 9.06 µs | 6.79 µs | 1.33 |
| [`nested_query`](../pkgs/nested_query) `parse` | 200 queries | `serde_qs` 1.1.3 | 292 µs | 218 µs | 1.34 |
| [`normalization`](../pkgs/normalization) `nfc` | 64 KiB of text in many scripts | `unicode-normalization` 0.1.26 | 578 µs | 298 µs | 1.94 |
| [`normalization`](../pkgs/normalization) `nfd` | 64 KiB of text in many scripts | `unicode-normalization` 0.1.26 | 408 µs | 273 µs | 1.49 |
| [`normalization`](../pkgs/normalization) `nfkc_ascii` | 64 KiB of ASCII text | `unicode-normalization` 0.1.26 | 589 µs | 108 µs | 5.46 |
| [`num_format`](../pkgs/num_format) `integer` | 2,000 numbers | `num-format` 0.4.4 | 71.2 µs | 66.4 µs | 1.07 |
| [`ogg`](../pkgs/ogg) `read` | 200 packets, 120 KiB | `ogg` 0.9.2 | 264 µs | 86.2 µs | 3.06 |
| [`ogg`](../pkgs/ogg) `write` | 200 packets, 120 KiB | `ogg` 0.9.2 | 258 µs | 78.0 µs | 3.31 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `build` | Append 5,000 values under 1,000 keys | `ordered-multimap` 0.7.3 | 161 µs | 59.1 µs | 2.72 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `read` | All values of 1,000 keys, then of the whole map | `ordered-multimap` 0.7.3 | 45.4 µs | 33.0 µs | 1.38 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `remove` | Build, then remove 500 keys | `ordered-multimap` 0.7.3 | 197 µs | 91.4 µs | 2.16 |
| [`otp`](../pkgs/otp) `totp` | 500 codes with SHA-1 | `totp-rs` 6.0.0 | 110 µs | 85.2 µs | 1.29 |
| [`permutation`](../pkgs/permutation) `apply` | Move 5,000 numbers to an order and back | `permutation` 0.4.1 | 32.3 µs | 24.2 µs | 1.33 |
| [`permutation`](../pkgs/permutation) `sort` | The order that sorts 5,000 numbers | `permutation` 0.4.1 | 54.4 µs | 46.1 µs | 1.18 |
| [`persistent`](../pkgs/persistent) `hash_get` | Look up 10,000 keys in a hash map of 10,000 | `imbl` 7.1.0 | 125 µs | 76.3 µs | 1.64 |
| [`persistent`](../pkgs/persistent) `hash_insert` | Put 10,000 keys into a hash map | `imbl` 7.1.0 | 450 µs | 439 µs | 1.03 |
| [`persistent`](../pkgs/persistent) `hash_remove` | Take 10,000 keys out of a hash map | `imbl` 7.1.0 | 485 µs | 436 µs | 1.11 |
| [`persistent`](../pkgs/persistent) `hash_union` | Put two hash maps of 10,000 together | `imbl` 7.1.0 | 1.23 ms | 1.22 ms | 1.01 |
| [`persistent`](../pkgs/persistent) `hash_versions` | Change a hash map of 10,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 1.23 ms | 545 µs | 2.25 |
| [`persistent`](../pkgs/persistent) `hash_walk` | Visit 10,000 keys of a hash map | `imbl` 7.1.0 | 43.7 µs | 11.0 µs | 3.99 |
| [`persistent`](../pkgs/persistent) `hash_words` | Count 20,000 words in a hash map | `imbl` 7.1.0 | 1.18 ms | 511 µs | 2.30 |
| [`persistent`](../pkgs/persistent) `list_edit` | Put 1,000 numbers into a list of 20,000 and take 1,000 out | `imbl` 7.1.0 | 25.1 ms | 232 µs | 108.40 |
| [`persistent`](../pkgs/persistent) `list_get` | Read 10,000 places in a list of 100,000 | `imbl` 7.1.0 | 125 µs | 125 µs | 1.00 |
| [`persistent`](../pkgs/persistent) `list_join` | Cut a list of 20,000 in two and join it the other way round, 200 times | `imbl` 7.1.0 | 2.38 ms | 152 µs | 15.68 |
| [`persistent`](../pkgs/persistent) `list_push` | Add 20,000 numbers to a list, and take them out in front | `imbl` 7.1.0 | 416 µs | 207 µs | 2.01 |
| [`persistent`](../pkgs/persistent) `list_versions` | Change a list of 20,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 1.62 ms | 294 µs | 5.53 |
| [`persistent`](../pkgs/persistent) `sorted_diff` | Find 20 changes between two versions of a sorted map of 10,000 | `imbl` 7.1.0 | 1.03 µs | 1.46 µs | 0.70 |
| [`persistent`](../pkgs/persistent) `sorted_get` | Look up 10,000 keys in a sorted map of 10,000 | `imbl` 7.1.0 | 332 µs | 389 µs | 0.85 |
| [`persistent`](../pkgs/persistent) `sorted_insert` | Put 10,000 keys into a sorted map | `imbl` 7.1.0 | 730 µs | 765 µs | 0.95 |
| [`persistent`](../pkgs/persistent) `sorted_remove` | Take 10,000 keys out of a sorted map | `imbl` 7.1.0 | 900 µs | 978 µs | 0.92 |
| [`persistent`](../pkgs/persistent) `sorted_union` | Put two sorted maps of 10,000 together | `imbl` 7.1.0 | 1.61 ms | 950 µs | 1.69 |
| [`persistent`](../pkgs/persistent) `sorted_versions` | Change a sorted map of 10,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 694 µs | 617 µs | 1.13 |
| [`persistent`](../pkgs/persistent) `sorted_walk` | Visit 10,000 keys in order | `imbl` 7.1.0 | 21.7 µs | 14.1 µs | 1.54 |
| [`plist`](../pkgs/plist) `parse_binary` | 300 records | `plist` 1.11.0 | 542 µs | 536 µs | 1.01 |
| [`plist`](../pkgs/plist) `parse_xml` | 300 records | `plist` 1.11.0 | 1.17 ms | 1.39 ms | 0.84 |
| [`plist`](../pkgs/plist) `write_binary` | 300 records | `plist` 1.11.0 | 318 µs | 245 µs | 1.30 |
| [`pretty`](../pkgs/pretty) `render` | Nested calls, 100 columns | `pretty` 0.12.5 | 4.47 ms | 5.43 ms | 0.82 |
| [`pretty_hex`](../pkgs/pretty_hex) `dump` | 16 KiB | `pretty-hex` 0.5.2 | 385 µs | 257 µs | 1.50 |
| [`primes`](../pkgs/primes) `is_prime` | 1,000 odd numbers of 56 bits | `primal-check` 0.3.4 | 533 µs | 153 µs | 3.49 |
| [`priority_queue`](../pkgs/priority_queue) `push_pop` | Push 5,000 items, raise each, pop them all | `priority-queue` 2.7.0 | 801 µs | 724 µs | 1.11 |
| [`public_suffix`](../pkgs/public_suffix) `domain` | 1,000 names | `publicsuffix` 2.3.0 | 51.4 µs | 39.3 µs | 1.31 |
| [`public_suffix`](../pkgs/public_suffix) `parse` | 1,700 rules | `publicsuffix` 2.3.0 | 514 µs | 254 µs | 2.03 |
| [`quoted_printable`](../pkgs/quoted_printable) `decode` | 64 KiB of UTF-8 text, encoded | `quoted_printable` 0.5.2 | 334 µs | 206 µs | 1.62 |
| [`quoted_printable`](../pkgs/quoted_printable) `encode` | 64 KiB of UTF-8 text | `quoted_printable` 0.5.2 | 303 µs | 248 µs | 1.22 |
| [`rangemap`](../pkgs/rangemap) `insert` | Insert 2,000 ranges, look up 2,000 keys | `rangemap` 1.10.0 | 598 µs | 579 µs | 1.03 |
| [`ranked_set`](../pkgs/ranked_set) `insert` | Insert 5,000 items, find each by value and by position | `skiplist` 2.0.1 | 2.09 ms | 778 µs | 2.69 |
| [`resolv_conf`](../pkgs/resolv_conf) `parse` | One file of 12 lines | `resolv-conf` 0.7.6 | 791 ns | 556 ns | 1.42 |
| [`ripemd`](../pkgs/ripemd) `hash` | RIPEMD-160 of 64 KiB | `ripemd` 0.2.0 | 205 µs | 154 µs | 1.33 |
| [`rlp`](../pkgs/rlp) `decode` | 500 lists of 9 values | `rlp` 0.6.1 | 267 µs | 186 µs | 1.43 |
| [`rlp`](../pkgs/rlp) `encode` | 500 lists of 9 values | `rlp` 0.6.1 | 81.8 µs | 41.7 µs | 1.96 |
| [`rng`](../pkgs/rng) `pcg64` | 10,000 numbers | `rand_pcg` 0.10.3 | 14.0 µs | 13.7 µs | 1.02 |
| [`rng`](../pkgs/rng) `xoshiro256` | 10,000 numbers | `rand_xoshiro` 0.8.2 | 10.7 µs | 10.8 µs | 0.99 |
| [`robust`](../pkgs/robust) `orient2d` | 10,000 triangles, half of them almost flat | `robust` 1.2.0 | 107 µs | 54.1 µs | 1.97 |
| [`roff`](../pkgs/roff) `render` | 2,000 pieces of text | `roff` 1.1.1 | 259 µs | 50.2 µs | 5.16 |
| [`ron`](../pkgs/ron) `parse` | 300 records | `ron` 0.12.3 | 992 µs | 287 µs | 3.45 |
| [`ron`](../pkgs/ron) `print` | 300 records | `ron` 0.12.3 | 379 µs | 223 µs | 1.70 |
| [`rope`](../pkgs/rope) `edit` | 1,000 insertions and removals in 64 KiB | `ropey` 1.6.1 | 164 µs | 131 µs | 1.25 |
| [`rope`](../pkgs/rope) `lines` | Read 500 lines and their positions in 64 KiB | `ropey` 1.6.1 | 176 µs | 166 µs | 1.06 |
| [`rtree`](../pkgs/rtree) `bulk` | Build a tree of 5,000 points | `rstar` 0.14.0 | 543 µs | 439 µs | 1.24 |
| [`rtree`](../pkgs/rtree) `insert` | Insert 1,000 points one by one | `rstar` 0.14.0 | 500 µs | 219 µs | 2.29 |
| [`rtree`](../pkgs/rtree) `search` | 200 rectangles and 200 nearest points among 5,000 | `rstar` 0.14.0 | 232 µs | 172 µs | 1.35 |
| [`salsa20`](../pkgs/salsa20) `secretbox` | XSalsa20-Poly1305 of 64 KiB | `crypto_secretbox` 0.1.1 | 101 µs | 42.0 µs | 2.41 |
| [`salsa20`](../pkgs/salsa20) `stream` | 64 KiB | `salsa20` 0.11.0 | 88.8 µs | 30.8 µs | 2.88 |
| [`scale`](../pkgs/scale) `read` | 1,000 records | `parity-scale-codec` 3.8.0 | 136 µs | 113 µs | 1.21 |
| [`scale`](../pkgs/scale) `write` | 1,000 records | `parity-scale-codec` 3.8.0 | 56.2 µs | 28.9 µs | 1.95 |
| [`seahash`](../pkgs/seahash) `hash` | 64 KiB | `seahash` 4.1.0 | 11.3 µs | 11.4 µs | 1.00 |
| [`security`](../pkgs/security) `level` | 500 names | `unicode-security` 0.1.3 | 93.6 µs | 69.2 µs | 1.35 |
| [`security`](../pkgs/security) `skeleton` | 32 KiB in many scripts | `unicode-security` 0.1.3 | 737 µs | 468 µs | 1.57 |
| [`segment_tree`](../pkgs/segment_tree) `fenwick` | Add to 5,000 of 4,096 numbers, sum a prefix each time | `ac-library-rs` 0.2.0 | 58.7 µs | 70.9 µs | 0.83 |
| [`segment_tree`](../pkgs/segment_tree) `join` | Set 5,000 of 4,096 numbers, ask for the least of a range each time | `ac-library-rs` 0.2.0 | 277 µs | 226 µs | 1.23 |
| [`segment_tree`](../pkgs/segment_tree) `lazy` | 2,000 changes and queries of ranges of 4,096 numbers | `ac-library-rs` 0.2.0 | 617 µs | 769 µs | 0.80 |
| [`segmentation`](../pkgs/segmentation) `sentences` | 64 KiB of text in many scripts | `unicode-segmentation` 1.14.0 | 461 µs | 271 µs | 1.70 |
| [`segmentation`](../pkgs/segmentation) `words` | 64 KiB of text in many scripts | `unicode-segmentation` 1.14.0 | 530 µs | 323 µs | 1.64 |
| [`segmentation`](../pkgs/segmentation) `words_ascii` | 64 KiB of ASCII text | `unicode-segmentation` 1.14.0 | 238 µs | 255 µs | 0.93 |
| [`selectors`](../pkgs/selectors) `select` | Four selectors on a page of 40 KiB | `scraper` 0.27.0 | 69.4 µs | 68.4 µs | 1.01 |
| [`shellexpand`](../pkgs/shellexpand) `expand` | 500 paths | `shellexpand` 3.1.2 | 54.4 µs | 43.9 µs | 1.24 |
| [`shlex`](../pkgs/shlex) `join` | Quote and join 1,000 words | `shlex` 1.3.0 | 71.7 µs | 32.0 µs | 2.24 |
| [`shlex`](../pkgs/shlex) `split` | Split 1,000 quoted words | `shlex` 1.3.0 | 75.6 µs | 51.8 µs | 1.46 |
| [`slug`](../pkgs/slug) `slugify` | Titles in many scripts, 32 KiB in all | `slug` 0.1.6 | 111 µs | 120 µs | 0.92 |
| [`smallvec`](../pkgs/smallvec) `push` | Fill 2,000 lists of 4 numbers without the heap | `smallvec` 1.16.7 | 8.02 µs | 13.2 µs | 0.61 |
| [`smallvec`](../pkgs/smallvec) `spill` | Fill 1,000 lists of 8 numbers, 4 of them without the heap | `smallvec` 1.16.7 | 21.6 µs | 25.4 µs | 0.85 |
| [`smawk`](../pkgs/smawk) `online` | Online column minima of 2,000 columns | `smawk` 0.3.3 | 59.2 µs | 62.2 µs | 0.95 |
| [`sourcemap`](../pkgs/sourcemap) `lookup` | 1,000 places among 3,000 mappings | `sourcemap` 9.3.2 | 41.7 µs | 27.7 µs | 1.51 |
| [`sourcemap`](../pkgs/sourcemap) `parse` | 3,000 mappings | `sourcemap` 9.3.2 | 122 µs | 50.7 µs | 2.41 |
| [`spdx`](../pkgs/spdx) `allows` | Parse and decide 500 expressions | `spdx` 0.13.8 | 163 µs | 112 µs | 1.46 |
| [`stats`](../pkgs/stats) `gamma_p` | 1,000 values | `statrs` 0.19.1 | 87.0 µs | 71.7 µs | 1.21 |
| [`stats`](../pkgs/stats) `normal_cdf` | 2,000 values | `statrs` 0.19.1 | 17.6 µs | 12.7 µs | 1.39 |
| [`stats`](../pkgs/stats) `student_quantile` | 200 values | `statrs` 0.19.1 | 122 µs | 102 µs | 1.19 |
| [`stemmer`](../pkgs/stemmer) `english` | 5,000 words | `rust-stemmers` 1.2.0 | 840 µs | 623 µs | 1.35 |
| [`stringprep`](../pkgs/stringprep) `saslprep` | 1,000 names in many scripts | `stringprep` 0.1.5 | 121 µs | 137 µs | 0.88 |
| [`strsim`](../pkgs/strsim) `damerau` | Damerau-Levenshtein, 200 pairs of names | `strsim` 0.11.1 | 373 µs | 184 µs | 2.02 |
| [`strsim`](../pkgs/strsim) `jaro_winkler` | 200 pairs of names | `strsim` 0.11.1 | 136 µs | 67.9 µs | 2.01 |
| [`strsim`](../pkgs/strsim) `levenshtein` | 200 pairs of names | `strsim` 0.11.1 | 120 µs | 69.5 µs | 1.72 |
| [`structured_fields`](../pkgs/structured_fields) `dictionary` | 500 headers | `sfv` 0.17.0 | 680 µs | 418 µs | 1.63 |
| [`succinct`](../pkgs/succinct) `elias_fano` | Pack 10,000 rising numbers, read them, find 5,000 others | `sucds` 0.11.0 | 791 µs | 274 µs | 2.88 |
| [`succinct`](../pkgs/succinct) `rank_select` | 10,000 ranks and selects in 256 K bits | `sucds` 0.11.0 | 155 µs | 115 µs | 1.35 |
| [`succinct`](../pkgs/succinct) `wavelet` | Ranks, selects and medians in 10,000 numbers | `sucds` 0.11.0 | 699 µs | 756 µs | 0.92 |
| [`suffix_array`](../pkgs/suffix_array) `sort` | Sort the suffixes of a text of 100 KB | `divsufsort` 2.0.0 | 3.26 ms | 2.29 ms | 1.42 |
| [`terminfo`](../pkgs/terminfo) `expand` | Move the cursor 200 times, set 200 colours | `terminfo` 0.9.0 | 98.9 µs | 39.9 µs | 2.48 |
| [`terminfo`](../pkgs/terminfo) `parse` | One entry with 133 strings | `terminfo` 0.9.0 | 20.6 µs | 7.17 µs | 2.87 |
| [`textwrap`](../pkgs/textwrap) `first_fit` | 64 KiB of English to 72 columns | `textwrap` 0.16.4 | 728 µs | 453 µs | 1.61 |
| [`textwrap`](../pkgs/textwrap) `optimal_fit` | 64 KiB of English to 72 columns | `textwrap` 0.16.4 | 2.21 ms | 1.26 ms | 1.75 |
| [`tiff`](../pkgs/tiff) `read` | 200 x 200 pixels in RGB, LZW | `tiff` 0.11.3 | 632 µs | 446 µs | 1.42 |
| [`tinytemplate`](../pkgs/tinytemplate) `render` | A table of 200 rows | `tinytemplate` 1.2.1 | 63.6 µs | 54.8 µs | 1.16 |
| [`tree`](../pkgs/tree) `show` | 1,000 nodes | `termtree` 1.0.0 | 33.9 µs | 20.5 µs | 1.66 |
| [`truncate`](../pkgs/truncate) `end` | 1,000 names to 12 columns | `unicode-truncate` 2.0.1 | 63.6 µs | 58.8 µs | 1.08 |
| [`ttf`](../pkgs/ttf) `outline` | Outlines of 200 characters | `ttf-parser` 0.25.1 | 73.0 µs | 73.1 µs | 1.00 |
| [`twofish`](../pkgs/twofish) `cbc` | Twofish-256-CBC of 64 KiB | `twofish` 0.8.0 | 23.7 ms | 370 µs | 64.03 |
| [`ucd`](../pkgs/ucd) `identifiers` | Which characters of 64 KiB can start or continue a name | `unicode-ident` 1.0.27 | 116 µs | 228 µs | 0.51 |
| [`ucd`](../pkgs/ucd) `script` | The script of each character in 64 KiB | `unicode-script` 0.5.9 | 759 µs | 190 µs | 4.00 |
| [`ulid`](../pkgs/ulid) `format` | 1,000 identifiers | `ulid` 3.0.0 | 29.4 µs | 23.0 µs | 1.28 |
| [`ulid`](../pkgs/ulid) `parse` | 1,000 identifiers | `ulid` 3.0.0 | 9.65 µs | 8.78 µs | 1.10 |
| [`unescaper`](../pkgs/unescaper) `unescape` | 64 KiB with an escape in most sentences | `unescaper` 0.2.0 | 272 µs | 42.6 µs | 6.38 |
| [`union_find`](../pkgs/union_find) `union` | 10,000 unions of 10,000 keys, then find each | `ena` 0.14.4 | 277 µs | 235 µs | 1.18 |
| [`unit_prefix`](../pkgs/unit_prefix) `decimal` | 10,000 numbers | `unit-prefix` 0.5.2 | 62.3 µs | 63.7 µs | 0.98 |
| [`version`](../pkgs/version) `compare` | 1,000 pairs | `version-compare` 0.2.2 | 104 µs | 26.4 µs | 3.95 |
| [`wildmatch`](../pkgs/wildmatch) `matches` | Two patterns against 1,000 names | `wildmatch` 2.7.0 | 90.3 µs | 85.1 µs | 1.06 |
| [`winnow`](../pkgs/winnow) `sum` | Evaluate 16 KiB of nested sums | `winnow` 1.0.5 | 56.4 µs | 62.9 µs | 0.90 |
| [`y4m`](../pkgs/y4m) `copy` | Read and write 20 frames of 160 x 120 | `y4m` 0.8.0 | 52.8 µs | 39.7 µs | 1.33 |
| [`z85`](../pkgs/z85) `decode` | 80 KiB of text | `z85` 3.0.7 | 48.5 µs | 36.3 µs | 1.33 |
| [`z85`](../pkgs/z85) `encode` | 64 KiB | `z85` 3.0.7 | 63.9 µs | 66.0 µs | 0.97 |
| [`zerotrie`](../pkgs/zerotrie) `build` | Build a trie of 4,000 paths | `zerotrie` 0.2.5 | 2.66 ms | 1.21 ms | 2.20 |
| [`zerotrie`](../pkgs/zerotrie) `get` | Look up 4,000 paths | `zerotrie` 0.2.5 | 555 µs | 490 µs | 1.13 |
| [`zopfli`](../pkgs/zopfli) `deflate` | 8 KiB of text, 5 iterations | `zopfli` 0.8.4 | 16.0 ms | 15.5 ms | 1.03 |
<!-- /results -->

## What made ports slow, and what fixed them

In the first measurement, 68 scenes took more than twice as long as the crate, and the median ratio was 0.78. Now it is 7 scenes, all of them AES, and the median is 1.24. The instructions each function executes were counted with Valgrind, and the code was read. Most of the slow ones had one of these causes. The numbers are the ratios before and after the change, so they can differ a little from the table above, which was measured later.

| Cause | Scenes | Change |
| --- | --- | --- |
| Copied the rest of the input for every token, so that the time grew with the square of its length | `winnow.sum` 0.06 → 1.05, `segmentation.words` 0.36 → 1.72, `ron.parse` 0.25 → 3.5 | Search from a position, or borrow the bytes |
| Built, copied or searched the same table for every call | `bip39.encode` 0.04 → 2.3, `fax.decode` 0.24 → 2.7, `stemmer.english` 0.14 → 1.32, `cvss.score` 0.24 → 2.9, `spdx.allows` 0.31 → 1.26 | Constants computed by the compiler, with numbers in place of texts |
| Wrote one byte or one character at a time | `z85.encode` 0.21 → 1.17, `z85.decode` 0.10 → 1.27, `multibase.base32` 0.13 → 1.77, `multibase.base32_decode` 0.08 → 1.89, `ulid.format` 0.12 → 1.23, `num_format.integer` 0.27 → 0.96, `encoding.latin_decode` 0.09 → 1.03, `data_url.parse` 0.19 → 10, `mail.parse` 0.25 → 1.34 | Whole runs or groups at once, into space reserved before |
| Counted, compared or multiplied one element at a time | `rope.edit` 0.007 → 1.40, `rope.lines` 0.06 → 2.0, `ndarray.dot` 0.05 → 1.09, `interner.intern` 0.40 → 1.03 | SIMD, and an order that follows the memory |
| Copied nodes, and looked at all of them | `rtree.insert` 0.08 → 2.2, `rtree.bulk` 0.38 → 1.28, `rtree.search` 0.46 → 1.86, `atlas.allocate` 0.28 → 1.19, `pretty.render` 0.63 → 1.03 | Children kept in place, and only those that can matter are looked at |
| Took the smallest possible steps through codes, checksums and letters | `crc.32` 0.98 → 4.1, `ogg.read` 0.96 → 3.1, `ogg.write` 0.98 → 3.3, `heck.snake` 0.96 → 2.8, `bzip2.decompress` 0.82 → 1.13 | Tables for several bits or bytes at once, and a way of its own for ASCII |
| Prepared or read things before it was known that they matter | `maxminddb.lookup` 0.35 → 1.09, `selectors.select` 0.64 → 1.15, `public_suffix.domain` 0.76 → 1.03, `demangle.demangle` 0.86 → 1.06 | Look first, then copy. Skip the parts of a record that nobody asked for |
| Kept the position of a writer in memory | `borsh.write` 0.32 → 0.84, `bincode.write` 0.53 → 0.84, `bincode.postcard` 0.87 → 1.83 | Small methods that are always inlined, a step that grows the buffer without seeing the writer, and several numbers in one write |
| Decided letter by letter with comparisons that random data makes hard to guess | `sourcemap.parse` 0.90 → 2.0, `json_comments.strip` 0.58 → 2.3, `cesu8.decode` 0.65 → 4.8, `bzip2.compress` 0.85 → 1.12 | A table with one entry per byte, blocks without special bytes at once, and sums in place of jumps |
| Copied values, or reserved lists, only to look at them | `email.parse` 0.95 → 3.2, `terminfo.expand` 0.83 → 2.3, `strsim.damerau` 0.74 → 2.3, `ttf.outline` 0.77 → 1.00, `textwrap.first_fit` 0.85 → 1.22, `demangle.demangle` 0.87 → 1.27 | Numbers that say where the value is, views, and one list in place of several |
| Went over the same memory again and again | `ndarray.fold_axis` 0.79 → 1.33, `rangemap.insert` 0.91 → 1.02, `smawk.online` 0.82 → 0.91 | Four levels in one pass, an entry overwritten in place, work space made once by the caller |
| Took the exact but long way for every value | `robust.orient2d` 0.13 → 2.0, `ddsketch.add` 0.49 → 1.10, `stats.student_quantile` 0.24 → 1.08, `stats.normal_cdf` 0.65 → 1.34 | A short way that settles nearly all cases first |
| Computed AES one block at a time, bit by bit | `cipher.ccm` 0.21 → 0.26, `aes.ctr` 0.001 → 0.13, `cipher.cbc_decrypt` 0.001 → 0.24, `cipher.cbc_encrypt` 0.004 → 0.17, `cipher.cmac` 0.003 → 0.16, `gcm_siv.seal` 0.001 → 0.18 | 16 blocks at once in bit planes, or table lookups within a SIMD register. CCM encrypts the block of the checksum and the one of the key stream together |

[The guide to Blood](../docs/using-blood.md#what-brought-the-ports-up-to-the-crates) lists what to write instead of what, with the gain of each.

Four scenes were changed as well, because the Blood side did more work than the Rust side: `css.parse` copied the body of each rule, `nanoid.generate` filled its buffer one byte at a time, the sums in `ndarray.fold_axis` checked for overflow, and `ucd.identifiers` counted with branches.

Three more use a function that was added to the port for this. `maxminddb.lookup` calls `lookup_path`, which reads one field, and the crate its `decode_path`, which does the same. `borsh.write` and `scale.write` use `Writer` in place of the functions that append to a `Vec<u8>`, and `borsh.write` writes each list of numbers with `u16s`. With the functions they used before, their ratios were 0.35, 0.32 and 0.85. The function with which both sides add up their results is now always inlined, as it is in Rust. Before, some scenes with very short steps measured that call.

## Why some are still slower

- **`aes` and what is built on it** (`cipher`, `gcm_siv`). The crate uses the AES instructions of the processor. Blood gives these only to its own standard library, so the port has to compute the rounds with ordinary SIMD. It never looks up a table at a place that depends on the key. Where each block needs the result of the one before, as in CBC encryption and CMAC, blocks can't be computed side by side either.
- **`borsh.write`, `bincode.write`.** Every value checks whether there is room, and the lengths of the texts are random, so the processor often guesses the next branch wrong.
- **`json_schema`.** The port counts its steps so that a schema can't run for ever, and `std.json` keeps numbers as text until they are compared.
- **`ucd.identifiers`, `complex.exp`.** Most of the time is in `str.chars`, `exp` and `sin_cos` of the standard library.
- **`litemap.insert`.** Everything behind the new pair has to move. The standard library moves many elements at once only for types that are `Copy`, so the port moves them one by one.
- **`segment_tree`.** Each step up or down the tree is a few additions, and Blood checks each of them for overflow, and each place for the bounds.
- **`persistent`.** A node of the sorted map is found by its number in a list, and its keys are in a `Vec` of their own. So each step down loads two more addresses and checks a bound, where the crate follows one pointer to a node that holds its keys.
- **`smallvec`, `langid`.** No single place stands out. These are short operations, where a check of the bounds or a value read back from memory already shows.

## Why some are faster

- `twofish` first prepares tables that depend on the key. The crate computes every byte again.
- `bimap` in Rust uses the maps of the standard library, whose SipHash resists chosen keys but is slow for small numbers.
- A port often does less than the crate. The READMEs of the ports say how they differ. Read a high ratio as "fast enough", not as "better".

## How much the version and the options matter

This was measured before the ports were made faster. With Blood 0.0.22 instead of 0.0.23, their times changed by less than 5% in 153 of the 201 scenes, but 6 took more than 1.5 times as long with 0.0.23, and 4 less than two thirds of the time. One of these 4, `ndarray` `fold_axis`, had to be rewritten for 0.0.23. Blood compiles a program as many object files, and a small function that ends up in another file than its caller is no longer inlined. That split can differ between versions. `--lto thin` inlines across the files, and brings back 4 of the 6:

| Port | 0.0.22 | 0.0.23 | 0.0.23 with `--lto thin` |
| --- | ---: | ---: | ---: |
| `approx` `near` | 14.1 µs | 34.2 µs | 14.1 µs |
| `rtree` `insert` | 4.87 ms | 8.07 ms | 5.08 ms |
| `borsh` `write` | 24.8 µs | 40.1 µs | 23.2 µs |
| `itertools` `combinations` | 68.7 µs | 106 µs | 71.4 µs |
| `shlex` `join` | 94.5 µs | 156 µs | 138 µs |
| `sourcemap` `lookup` | 39.1 µs | 65.2 µs | 67.3 µs |

It is not faster everywhere. The median of all scenes changed by 1%, 46 became more than 1.1 times as fast and 23 more than 1.1 times slower. `ndarray` `fold_axis`, `distr` `gamma`, `half` `from_f32` and `rng` `xoshiro256` took more than twice as long. The table above is without it, as that is what `--release` does. Read a ratio near 1 as "about the same", and measure your own program before choosing.

## Conditions of the comparison

- [`roracle`](https://crates.io/crates/roracle) checks the outputs and decides the order. It runs the crate once and keeps its output. Before measuring, and again after every sample, it compares the output of both sides with it. The order of the two changes with each sample.
- The ports are compiled to a static library and linked into [the Rust program](../tests/crates/src/bin/bench/main.rs) that calls the crates. The clock starts after the input is ready and stops before the result is written out for the comparison. Each sample repeats the work for about 2 ms. Freeing the results is part of the time.
- Everything is measured in several rounds, one after the other. Other work on the machine can last for seconds and slow one side more than the other, so for each scene the round with the shortest sum of the two medians is kept. The table is from 10 rounds of 10 samples.
- [The Blood side](../tests/crates/bench/bench.blood) is built with `--release --opt 3`. The Rust side uses `opt-level = 3`, fat LTO and one codegen unit, with the same instruction set (`x86-64-v3` on x86-64). Blood checks integers for overflow and Rust does not, as is usual for release builds of each.
- Both sides call what a user of the package would call.
- Floating point results that go through a mathematical library are compared after rounding to `f32`, because the last few digits differ. So are the values that `delaunay` reads between points, as it may add up the same numbers in another order. `robust` is compared by sign, which is what it promises. The input for `ron` leaves out combining characters: the crate writes them as `\u{…}`, and the port as they are.
- These are single scenes with made-up input, on one machine. A different input can change a ratio a lot. [The comparison of the outputs](../CRATES.md#comparing-with-the-original-crates) covers far more inputs than this page.

Not measured, because they are not ports of one crate or only help other packages: `cff`, `flatbuffers`, `http_text`, `ifd`, `json_place`, `json_value`, `kv_store`, `outline`, `packed`, `parquet_columns`, `pixelmatch`, `plan`, `png`, `rigid`, `ripple`, `sand`, `snapshot`, `sqlite`, `wasm`, `wasm_bind` and `wit_bind`. Some of them have pages of their own [in this directory](README.md).
