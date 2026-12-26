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
278 scenes from 155 packages. The port is more than 1.1 times as fast in 185, about the same in 60, and slower in 33, of which 5 are more than 5 times slower. The median ratio is 1.33.

| Package and scene | What is measured | Original | Its time | Port | Ratio |
| --- | --- | --- | ---: | ---: | ---: |
| [`aes`](../pkgs/aes) `ctr` | AES-128-CTR of 64 KiB | `aes` 0.9.4 | 8.83 µs | 67.0 µs | 0.13 |
| [`aho_corasick`](../pkgs/aho_corasick) `build` | Build a finder for 4,000 paths | `daachorse` 5.1.0 | 6.26 ms | 5.20 ms | 1.20 |
| [`aho_corasick`](../pkgs/aho_corasick) `chars` | Find 500 words in 100 KB of Japanese | `daachorse` 5.1.0 | 261 µs | 299 µs | 0.87 |
| [`aho_corasick`](../pkgs/aho_corasick) `find` | Find 500 words in 100 KB of English | `daachorse` 5.1.0 | 395 µs | 442 µs | 0.89 |
| [`aho_corasick`](../pkgs/aho_corasick) `rare` | Find 20 rare words in 100 KB of English | `daachorse` 5.1.0 | 51.9 µs | 40.3 µs | 1.29 |
| [`approx`](../pkgs/approx) `near` | Compare 5,000 pairs | `approx` 0.5.1 | 9.77 µs | 8.17 µs | 1.20 |
| [`arraydeque`](../pkgs/arraydeque) `queue` | 10,000 pushes and pops at both ends | `arraydeque` 0.5.1 | 60.4 µs | 70.2 µs | 0.86 |
| [`atlas`](../pkgs/atlas) `allocate` | Place 500 rectangles in 1024 x 1024 | `etagere` 0.3.1 | 13.4 µs | 10.6 µs | 1.27 |
| [`bech32`](../pkgs/bech32) `decode` | 200 keys of 32 bytes | `bech32` 0.12.0 | 89.5 µs | 43.8 µs | 2.04 |
| [`bech32`](../pkgs/bech32) `encode` | 200 keys of 32 bytes | `bech32` 0.12.0 | 66.6 µs | 30.1 µs | 2.21 |
| [`bidi`](../pkgs/bidi) `levels` | 64 KiB of Hebrew, Arabic and English | `unicode-bidi` 0.3.18 | 2.39 ms | 1.33 ms | 1.80 |
| [`bimap`](../pkgs/bimap) `insert` | Insert 5,000 pairs, look each up both ways | `bimap` 0.6.3 | 759 µs | 92.4 µs | 8.21 |
| [`bincode`](../pkgs/bincode) `postcard` | Write 1,000 records | `postcard` 1.2.0 | 37.5 µs | 20.9 µs | 1.79 |
| [`bincode`](../pkgs/bincode) `read` | 1,000 records in the standard format of version 2 | `bincode` 2.0.1 | 104 µs | 63.2 µs | 1.64 |
| [`bincode`](../pkgs/bincode) `write` | 1,000 records in the standard format of version 2 | `bincode` 2.0.1 | 17.5 µs | 17.5 µs | 1.00 |
| [`bip39`](../pkgs/bip39) `encode` | 200 phrases of 24 words | `bip39` 3.0.0 | 116 µs | 24.2 µs | 4.79 |
| [`bip39`](../pkgs/bip39) `seed` | One seed, 2,048 rounds of HMAC-SHA-512 | `bip39` 3.0.0 | 830 µs | 765 µs | 1.09 |
| [`bit_packing`](../pkgs/bit_packing) `pack` | Pack 10,240 numbers in rising order | `bitpacking` 0.9.3 | 3.03 µs | 2.91 µs | 1.04 |
| [`bit_packing`](../pkgs/bit_packing) `unpack` | Unpack 10,240 numbers in rising order | `bitpacking` 0.9.3 | 2.38 µs | 1.93 µs | 1.23 |
| [`bit_vec`](../pkgs/bit_vec) `logic` | Or, and, xor and count of 100,000 bits | `bit-vec` 0.8.0 | 1.53 µs | 1.23 µs | 1.24 |
| [`bit_vec`](../pkgs/bit_vec) `push` | Push 20,000 bits and set 5,000 | `bit-vec` 0.8.0 | 37.6 µs | 22.1 µs | 1.70 |
| [`bit_vec`](../pkgs/bit_vec) `read` | Read 100,000 bits one by one | `bit-vec` 0.8.0 | 65.3 µs | 62.0 µs | 1.05 |
| [`blowfish`](../pkgs/blowfish) `bcrypt` | bcrypt with cost 5 | `bcrypt` 0.19.3 | 1.75 ms | 1.79 ms | 0.98 |
| [`blowfish`](../pkgs/blowfish) `cbc` | Blowfish-CBC of 64 KiB | `blowfish` 0.10.0 | 494 µs | 489 µs | 1.01 |
| [`bm25`](../pkgs/bm25) `search` | 20 searches among 300 documents | `bm25` 2.3.2 | 1.93 ms | 679 µs | 2.85 |
| [`borsh`](../pkgs/borsh) `read` | 1,000 records | `borsh` 1.9.0 | 80.7 µs | 31.1 µs | 2.60 |
| [`borsh`](../pkgs/borsh) `write` | 1,000 records | `borsh` 1.9.0 | 7.75 µs | 9.37 µs | 0.83 |
| [`bs58`](../pkgs/bs58) `decode` | 200 keys of 32 bytes | `bs58` 0.5.1 | 69.6 µs | 20.6 µs | 3.38 |
| [`bs58`](../pkgs/bs58) `encode` | 200 keys of 32 bytes | `bs58` 0.5.1 | 149 µs | 96.2 µs | 1.55 |
| [`bson`](../pkgs/bson) `decode` | 300 records | `bson` 3.1.0 | 487 µs | 179 µs | 2.72 |
| [`bson`](../pkgs/bson) `encode` | 300 records | `bson` 3.1.0 | 48.5 µs | 43.3 µs | 1.12 |
| [`bzip2`](../pkgs/bzip2) `compress` | 128 KiB of English text, level 9 | `bzip2` 0.6.1 | 7.57 ms | 5.82 ms | 1.30 |
| [`bzip2`](../pkgs/bzip2) `decompress` | 128 KiB of English text | `bzip2` 0.6.1 | 1.94 ms | 1.76 ms | 1.10 |
| [`caseless`](../pkgs/caseless) `compatibility` | Compare 8 KiB with its upper case | `caseless` 0.2.2 | 504 µs | 405 µs | 1.24 |
| [`caseless`](../pkgs/caseless) `fold` | 64 KiB in many scripts | `caseless` 0.2.2 | 502 µs | 402 µs | 1.25 |
| [`cassowary`](../pkgs/cassowary) `layout` | A row of 30 boxes, resized 20 times | `cassowary` 0.3.0 | 1.01 ms | 379 µs | 2.66 |
| [`cesu8`](../pkgs/cesu8) `decode` | 64 KiB in many scripts | `cesu8` 1.1.0 | 113 µs | 24.4 µs | 4.63 |
| [`cesu8`](../pkgs/cesu8) `encode` | 64 KiB in many scripts | `cesu8` 1.1.0 | 131 µs | 72.0 µs | 1.82 |
| [`cfb`](../pkgs/cfb) `read` | 40 streams, 105 KiB | `cfb` 0.17.0 | 65.4 µs | 36.8 µs | 1.78 |
| [`cipher`](../pkgs/cipher) `cbc_decrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 7.12 µs | 85.8 µs | 0.08 |
| [`cipher`](../pkgs/cipher) `cbc_encrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 52.6 µs | 335 µs | 0.16 |
| [`cipher`](../pkgs/cipher) `ccm` | AES-128-CCM of 64 KiB | `ccm` 0.6.1 | 50.5 µs | 241 µs | 0.21 |
| [`cipher`](../pkgs/cipher) `cmac` | AES-128-CMAC of 64 KiB | `cmac` 0.8.0 | 34.8 µs | 218 µs | 0.16 |
| [`cipher`](../pkgs/cipher) `key_wrap` | Wrap 200 keys of 32 bytes | `aes-kw` 0.3.1 | 70.1 µs | 295 µs | 0.24 |
| [`cityhash`](../pkgs/cityhash) `128` | 64 KiB, version 1.1.0 | `cityhash-rs` 1.0.1 | 3.40 µs | 3.42 µs | 0.99 |
| [`cobs`](../pkgs/cobs) `decode` | 64 KiB | `cobs` 0.5.1 | 62.3 µs | 29.5 µs | 2.11 |
| [`cobs`](../pkgs/cobs) `encode` | 64 KiB | `cobs` 0.5.1 | 37.8 µs | 12.2 µs | 3.11 |
| [`color_quant`](../pkgs/color_quant) `learn` | 256 colours for 128 x 128 pixels | `color_quant` 1.1.0 | 993 µs | 751 µs | 1.32 |
| [`complex`](../pkgs/complex) `arithmetic` | 10,000 steps of z * w + c, then a division | `num-complex` 0.4.6 | 85.1 µs | 87.2 µs | 0.98 |
| [`complex`](../pkgs/complex) `exp` | exp and ln of 1,000 numbers | `num-complex` 0.4.6 | 44.7 µs | 52.3 µs | 0.86 |
| [`crc`](../pkgs/crc) `16` | CRC-16/XMODEM of 64 KiB | `crc` 3.4.0 | 159 µs | 36.2 µs | 4.39 |
| [`crc`](../pkgs/crc) `32` | CRC-32/ISO-HDLC of 64 KiB | `crc` 3.4.0 | 130 µs | 32.1 µs | 4.06 |
| [`css`](../pkgs/css) `parse` | 600 rules, 100 KiB | `cssparser` 0.37.0 | 1.15 ms | 1.21 ms | 0.95 |
| [`css`](../pkgs/css) `tokenize` | 600 rules, 100 KiB | `cssparser` 0.37.0 | 1.03 ms | 866 µs | 1.19 |
| [`cvss`](../pkgs/cvss) `score` | 500 vectors | `cvss` 3.0.0 | 226 µs | 72.0 µs | 3.14 |
| [`data_url`](../pkgs/data_url) `parse` | 64 KiB in base64 | `data-url` 0.3.2 | 95.5 µs | 12.7 µs | 7.50 |
| [`ddsketch`](../pkgs/ddsketch) `add` | Add 10,000 numbers, read 4 quantiles | `sketches-ddsketch` 0.4.2 | 61.4 µs | 60.4 µs | 1.02 |
| [`demangle`](../pkgs/demangle) `demangle` | 1,000 symbols, old and new | `rustc-demangle` 0.1.28 | 348 µs | 250 µs | 1.39 |
| [`des`](../pkgs/des) `triple_cbc` | 3DES-CBC of 16 KiB | `des` 0.9.0 | 1.24 ms | 939 µs | 1.32 |
| [`deunicode`](../pkgs/deunicode) `ascii` | 64 KiB in many scripts | `deunicode` 1.6.2 | 249 µs | 175 µs | 1.43 |
| [`diagnostic`](../pkgs/diagnostic) `render` | One error with 3 labels in 40 lines | `annotate-snippets` 0.12.18 | 4.10 µs | 4.18 µs | 0.98 |
| [`distr`](../pkgs/distr) `gamma` | 10,000 numbers | `rand_distr` 0.6.0 | 43.5 µs | 48.8 µs | 0.89 |
| [`distr`](../pkgs/distr) `normal` | 10,000 numbers | `rand_distr` 0.6.0 | 21.2 µs | 21.1 µs | 1.00 |
| [`double_array`](../pkgs/double_array) `build` | Build a double array of 4,000 paths | `yada` 0.7.0 | 32.2 ms | 3.69 ms | 8.74 |
| [`double_array`](../pkgs/double_array) `get` | Look up 4,000 paths | `yada` 0.7.0 | 170 µs | 166 µs | 1.03 |
| [`double_array`](../pkgs/double_array) `prefixes` | Find the words at every place of 10 kB of text | `yada` 0.7.0 | 65.9 µs | 36.9 µs | 1.78 |
| [`ego_tree`](../pkgs/ego_tree) `build` | Append 5,000 nodes to parents all over the tree | `ego-tree` 0.11.1 | 56.9 µs | 72.7 µs | 0.78 |
| [`ego_tree`](../pkgs/ego_tree) `move` | Move 5,000 nodes under the root | `ego-tree` 0.11.1 | 36.9 µs | 39.9 µs | 0.93 |
| [`ego_tree`](../pkgs/ego_tree) `walk` | Visit 5,000 nodes in order | `ego-tree` 0.11.1 | 32.9 µs | 38.7 µs | 0.85 |
| [`email`](../pkgs/email) `parse` | 1,000 addresses | `email_address` 0.2.10 | 275 µs | 81.0 µs | 3.40 |
| [`encoding`](../pkgs/encoding) `latin_decode` | 64 KiB of windows-1252 | `encoding_rs` 0.8.44 | 21.6 µs | 19.4 µs | 1.11 |
| [`encoding`](../pkgs/encoding) `sjis_decode` | 48 KiB of Japanese in Shift_JIS | `encoding_rs` 0.8.44 | 115 µs | 82.6 µs | 1.39 |
| [`encoding`](../pkgs/encoding) `sjis_encode` | 64 KiB of Japanese to Shift_JIS | `encoding_rs` 0.8.44 | 623 µs | 154 µs | 4.03 |
| [`fax`](../pkgs/fax) `decode` | 512 x 400 pixels, Group 4 | `fax` 0.2.7 | 783 µs | 318 µs | 2.46 |
| [`fax`](../pkgs/fax) `encode` | 512 x 400 pixels, Group 4 | `fax` 0.2.7 | 769 µs | 371 µs | 2.08 |
| [`fst`](../pkgs/fst) `build` | Build a map of 4,000 paths | `fst` 0.4.7 | 2.82 ms | 1.02 ms | 2.75 |
| [`fst`](../pkgs/fst) `fuzzy` | Find 5 words within 2 changes among 4,000 paths | `fst` 0.4.7 | 46.7 µs | 60.5 µs | 0.77 |
| [`fst`](../pkgs/fst) `get` | Look up 4,000 paths | `fst` 0.4.7 | 845 µs | 1.17 ms | 0.72 |
| [`fst`](../pkgs/fst) `stream` | Go through a map of 4,000 paths | `fst` 0.4.7 | 710 µs | 602 µs | 1.18 |
| [`fst`](../pkgs/fst) `union` | Merge three maps of 2,000 paths | `fst` 0.4.7 | 1.50 ms | 1.18 ms | 1.27 |
| [`fuse_filter`](../pkgs/fuse_filter) `build` | Build a filter of 50,000 numbers | `xorf` 0.13.0 | 968 µs | 1.14 ms | 0.85 |
| [`fuse_filter`](../pkgs/fuse_filter) `contains` | Ask for 50,000 numbers | `xorf` 0.13.0 | 132 µs | 129 µs | 1.02 |
| [`gcm_siv`](../pkgs/gcm_siv) `seal` | AES-256-GCM-SIV of 64 KiB | `aes-gcm-siv` 0.12.1 | 13.7 µs | 107 µs | 0.13 |
| [`graphql`](../pkgs/graphql) `parse` | 150 queries, 30 KiB | `graphql-parser` 0.4.1 | 1.10 ms | 359 µs | 3.06 |
| [`graphql`](../pkgs/graphql) `print` | 150 queries, 30 KiB | `graphql-parser` 0.4.1 | 29.6 µs | 31.7 µs | 0.93 |
| [`grid`](../pkgs/grid) `insert` | Insert 20 columns and 20 rows, take 20 away | `grid` 0.18.0 | 343 µs | 402 µs | 0.85 |
| [`grid`](../pkgs/grid) `turn` | Turn a grid of 100 by 80 and flip it | `grid` 0.18.0 | 4.69 µs | 8.89 µs | 0.53 |
| [`half`](../pkgs/half) `from_f32` | 10,000 numbers to binary16 | `half` 2.7.1 | 10.3 µs | 10.4 µs | 0.99 |
| [`half`](../pkgs/half) `to_f32` | 10,000 numbers from binary16 | `half` 2.7.1 | 19.0 µs | 19.2 µs | 0.99 |
| [`handlebars`](../pkgs/handlebars) `render` | A table of 200 rows | `handlebars` 6.4.4 | 176 µs | 70.7 µs | 2.50 |
| [`hashbag`](../pkgs/hashbag) `count` | Count 10,000 numbers of 1,000 kinds | `hashbag` 0.1.13 | 103 µs | 50.8 µs | 2.03 |
| [`hashbag`](../pkgs/hashbag) `difference` | What one bag of 5,000 has more than another | `hashbag` 0.1.13 | 51.6 µs | 22.4 µs | 2.30 |
| [`hdr`](../pkgs/hdr) `encode` | Write a histogram of 10,000 values | `hdrhistogram` 7.6.0 | 4.01 µs | 4.30 µs | 0.93 |
| [`hdr`](../pkgs/hdr) `record` | Record 10,000 values, read 4 quantiles | `hdrhistogram` 7.6.0 | 31.9 µs | 31.8 µs | 1.00 |
| [`heck`](../pkgs/heck) `camel` | 1,000 names to UpperCamelCase | `heck` 0.5.0 | 370 µs | 107 µs | 3.47 |
| [`heck`](../pkgs/heck) `snake` | 1,000 names to snake_case | `heck` 0.5.0 | 367 µs | 114 µs | 3.21 |
| [`html_parser`](../pkgs/html_parser) `parse` | A page of 40 KiB | `html5ever` 0.39.0 | 756 µs | 355 µs | 2.13 |
| [`http_auth`](../pkgs/http_auth) `parse` | 500 headers | `http-auth` 0.1.10 | 858 µs | 335 µs | 2.56 |
| [`http_range`](../pkgs/http_range) `parse` | 1,000 headers | `http-range-header` 0.4.2 | 104 µs | 92.1 µs | 1.13 |
| [`humantime`](../pkgs/humantime) `format` | 1,000 durations | `humantime` 2.4.0 | 242 µs | 197 µs | 1.23 |
| [`humantime`](../pkgs/humantime) `parse` | 1,000 durations | `humantime` 2.4.0 | 63.1 µs | 54.1 µs | 1.17 |
| [`inflector`](../pkgs/inflector) `plural` | 1,000 words | `Inflector` 0.11.4 | 880 µs | 367 µs | 2.40 |
| [`inflector`](../pkgs/inflector) `table_case` | 1,000 names | `Inflector` 0.11.4 | 1.08 ms | 531 µs | 2.03 |
| [`ini`](../pkgs/ini) `parse` | 2,000 entries in 100 sections | `rust-ini` 0.21.3 | 673 µs | 349 µs | 1.93 |
| [`interner`](../pkgs/interner) `intern` | 10,000 words, 1,000 of them different | `string-interner` 0.20.0 | 118 µs | 127 µs | 0.93 |
| [`interval_tree`](../pkgs/interval_tree) `build` | Build a tree of 5,000 intervals | `sif-itree` 0.4.1 | 73.6 µs | 93.5 µs | 0.79 |
| [`interval_tree`](../pkgs/interval_tree) `query` | 2,000 queries of 5,000 intervals | `sif-itree` 0.4.1 | 193 µs | 261 µs | 0.74 |
| [`iri`](../pkgs/iri) `parse` | 500 addresses, normalized | `iri-string` 0.7.16 | 252 µs | 245 µs | 1.03 |
| [`iso8601`](../pkgs/iso8601) `parse` | 1,000 moments | `ixdtf` 0.6.7 | 30.1 µs | 31.1 µs | 0.97 |
| [`itertools`](../pkgs/itertools) `combinations` | 4 out of 24 items, 10,626 combinations | `itertools` 0.14.0 | 128 µs | 50.1 µs | 2.56 |
| [`itertools`](../pkgs/itertools) `kmerge` | Merge 64 sorted lists of 128 numbers | `itertools` 0.14.0 | 178 µs | 196 µs | 0.91 |
| [`itertools`](../pkgs/itertools) `unique` | Unique values of 10,000 numbers | `itertools` 0.14.0 | 172 µs | 84.3 µs | 2.04 |
| [`js_number`](../pkgs/js_number) `format` | 10,000 numbers | `ryu-js` 1.0.4 | 526 µs | 321 µs | 1.64 |
| [`json5`](../pkgs/json5) `parse` | 90 KiB with comments | `json5` 1.3.8 | 534 µs | 411 µs | 1.30 |
| [`json5`](../pkgs/json5) `print` | 300 records | `json5` 1.3.8 | 562 µs | 172 µs | 3.27 |
| [`json_canonical`](../pkgs/json_canonical) `print` | 300 records | `serde_json_canonicalizer` 0.4.1 | 550 µs | 123 µs | 4.46 |
| [`json_comments`](../pkgs/json_comments) `strip` | 90 KiB with comments | `json-strip-comments` 3.1.3 | 72.6 µs | 28.5 µs | 2.55 |
| [`json_patch`](../pkgs/json_patch) `apply` | 600 changes to 200 records | `json-patch` 4.2.0 | 295 µs | 203 µs | 1.45 |
| [`json_patch`](../pkgs/json_patch) `merge` | One object of 200 members onto another | `json-patch` 4.2.0 | 52.5 µs | 33.1 µs | 1.59 |
| [`json_schema`](../pkgs/json_schema) `accepts` | 300 records | `jsonschema` 0.46.10 | 38.0 µs | 65.5 µs | 0.58 |
| [`jsonpath`](../pkgs/jsonpath) `query` | Three queries on 300 records | `jsonpath-rust` 1.0.13 | 430 µs | 70.9 µs | 6.07 |
| [`lab`](../pkgs/lab) `ciede2000` | 1,000 pairs of colours | `deltae` 0.3.2 | 152 µs | 138 µs | 1.10 |
| [`langid`](../pkgs/langid) `parse` | Parse and maximise 1,000 tags | `unic-langid` 0.9.6 | 90.0 µs | 89.6 µs | 1.00 |
| [`linebreak`](../pkgs/linebreak) `find` | 64 KiB of English text | `icu_segmenter` 2.4.0 | 622 µs | 323 µs | 1.92 |
| [`linked_list`](../pkgs/linked_list) `move` | Move each of 5,000 items after another, remove half, walk | `dlv-list` 0.6.0 | 69.5 µs | 68.2 µs | 1.02 |
| [`linkify`](../pkgs/linkify) `links` | 70 KiB of text with 300 links | `linkify` 0.12.0 | 28.2 µs | 19.5 µs | 1.44 |
| [`litemap`](../pkgs/litemap) `build` | Collect 5,000 pairs in any order | `litemap` 0.8.3 | 67.1 µs | 88.6 µs | 0.76 |
| [`litemap`](../pkgs/litemap) `get` | Look up 5,000 keys in a map of 5,000 | `litemap` 0.8.3 | 108 µs | 150 µs | 0.72 |
| [`litemap`](../pkgs/litemap) `insert` | Insert 1,000 pairs one by one | `litemap` 0.8.3 | 46.6 µs | 97.6 µs | 0.48 |
| [`louds`](../pkgs/louds) `build` | Build a trie of 4,000 paths | `trie-rs` 0.4.2 | 5.64 ms | 1.49 ms | 3.78 |
| [`louds`](../pkgs/louds) `children` | Visit the children of 20,000 nodes | `louds-rs` 0.7.0 | 9.85 ms | 269 µs | 36.62 |
| [`louds`](../pkgs/louds) `get` | Look up 4,000 paths | `trie-rs` 0.4.2 | 46.9 ms | 1.40 ms | 33.59 |
| [`louds`](../pkgs/louds) `parents` | Go up to the root from 2,000 nodes of 20,000 | `louds-rs` 0.7.0 | 12.8 ms | 609 µs | 21.01 |
| [`louds`](../pkgs/louds) `parse` | Read the shape of a tree of 20,000 nodes | `louds-rs` 0.7.0 | 524 µs | 109 µs | 4.80 |
| [`louds`](../pkgs/louds) `prefixes` | Find the words at every place of 10 kB of text | `trie-rs` 0.4.2 | 12.7 ms | 367 µs | 34.59 |
| [`louds`](../pkgs/louds) `starts` | Find the paths that start with each of 43 words, 4,000 in all | `trie-rs` 0.4.2 | 18.9 ms | 297 µs | 63.61 |
| [`louds`](../pkgs/louds) `type` | Type 500 paths, and ask after each letter what it is | `trie-rs` 0.4.2 | 10.0 ms | 205 µs | 48.90 |
| [`lzw`](../pkgs/lzw) `decode` | 256 x 256 pixels in 16 colours, GIF order | `weezl` 0.1.12 | 158 µs | 80.6 µs | 1.96 |
| [`lzw`](../pkgs/lzw) `encode` | 256 x 256 pixels in 16 colours, GIF order | `weezl` 0.1.12 | 837 µs | 459 µs | 1.82 |
| [`mail`](../pkgs/mail) `parse` | Text and an attachment, 100 KiB | `mailparse` 0.19.0 | 118 µs | 102 µs | 1.16 |
| [`mail_word`](../pkgs/mail_word) `encode` | 500 subjects in many scripts | `email-encoding` 0.4.4 | 79.8 µs | 63.5 µs | 1.26 |
| [`maxminddb`](../pkgs/maxminddb) `lookup` | 1,000 addresses, 200 networks | `maxminddb` 0.34.1 | 65.7 µs | 60.3 µs | 1.09 |
| [`min_max_heap`](../pkgs/min_max_heap) `build` | Heap order for 10,000 numbers | `min-max-heap` 1.3.0 | 48.5 µs | 45.8 µs | 1.06 |
| [`min_max_heap`](../pkgs/min_max_heap) `push_pop` | Push 5,000 and pop from both ends | `min-max-heap` 1.3.0 | 313 µs | 188 µs | 1.67 |
| [`multibase`](../pkgs/multibase) `base32` | Encode 64 KiB | `multibase` 0.9.3 | 30.6 µs | 19.4 µs | 1.58 |
| [`multibase`](../pkgs/multibase) `base32_decode` | Decode 102 KiB of text | `multibase` 0.9.3 | 32.3 µs | 14.9 µs | 2.16 |
| [`multibase`](../pkgs/multibase) `base62` | 1,000 numbers | `base62` 2.3.0 | 22.8 µs | 9.61 µs | 2.37 |
| [`multibase`](../pkgs/multibase) `varint` | Write and read 10,000 numbers | `unsigned-varint` 0.8.0 | 88.2 µs | 62.8 µs | 1.40 |
| [`multipart`](../pkgs/multipart) `parse` | 10 files, 64 KiB in all | `multer` 3.1.0 | 11.7 µs | 7.53 µs | 1.55 |
| [`murmur3`](../pkgs/murmur3) `128` | 64 KiB | `murmur3` 0.6.1 | 9.67 µs | 10.0 µs | 0.96 |
| [`murmur3`](../pkgs/murmur3) `32` | 64 KiB | `murmur3` 0.6.1 | 21.7 µs | 21.8 µs | 0.99 |
| [`nanoid`](../pkgs/nanoid) `generate` | 1,000 identifiers of 21 letters | `nanoid` 0.5.0 | 37.5 µs | 18.7 µs | 2.00 |
| [`natord`](../pkgs/natord) `sort` | Sort 1,000 file names | `natord` 1.0.9 | 366 µs | 205 µs | 1.78 |
| [`ndarray`](../pkgs/ndarray) `dot` | Multiply 64 x 64 matrices | `ndarray` 0.17.2 | 11.9 µs | 11.7 µs | 1.01 |
| [`ndarray`](../pkgs/ndarray) `fold_axis` | Sum the columns of a 256 x 256 array | `ndarray` 0.17.2 | 9.50 µs | 5.30 µs | 1.79 |
| [`nested_query`](../pkgs/nested_query) `parse` | 200 queries | `serde_qs` 1.1.3 | 292 µs | 217 µs | 1.35 |
| [`normalization`](../pkgs/normalization) `nfc` | 64 KiB of text in many scripts | `unicode-normalization` 0.1.26 | 553 µs | 309 µs | 1.79 |
| [`normalization`](../pkgs/normalization) `nfd` | 64 KiB of text in many scripts | `unicode-normalization` 0.1.26 | 403 µs | 291 µs | 1.38 |
| [`normalization`](../pkgs/normalization) `nfkc_ascii` | 64 KiB of ASCII text | `unicode-normalization` 0.1.26 | 581 µs | 100 µs | 5.81 |
| [`num_format`](../pkgs/num_format) `integer` | 2,000 numbers | `num-format` 0.4.4 | 73.3 µs | 69.8 µs | 1.05 |
| [`ogg`](../pkgs/ogg) `read` | 200 packets, 120 KiB | `ogg` 0.9.2 | 277 µs | 89.2 µs | 3.11 |
| [`ogg`](../pkgs/ogg) `write` | 200 packets, 120 KiB | `ogg` 0.9.2 | 276 µs | 84.1 µs | 3.28 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `build` | Append 5,000 values under 1,000 keys | `ordered-multimap` 0.7.3 | 161 µs | 57.7 µs | 2.78 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `read` | All values of 1,000 keys, then of the whole map | `ordered-multimap` 0.7.3 | 44.7 µs | 31.4 µs | 1.42 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `remove` | Build, then remove 500 keys | `ordered-multimap` 0.7.3 | 199 µs | 95.0 µs | 2.10 |
| [`otp`](../pkgs/otp) `totp` | 500 codes with SHA-1 | `totp-rs` 6.0.0 | 111 µs | 85.5 µs | 1.29 |
| [`permutation`](../pkgs/permutation) `apply` | Move 5,000 numbers to an order and back | `permutation` 0.4.1 | 31.6 µs | 24.3 µs | 1.30 |
| [`permutation`](../pkgs/permutation) `sort` | The order that sorts 5,000 numbers | `permutation` 0.4.1 | 54.6 µs | 44.0 µs | 1.24 |
| [`persistent`](../pkgs/persistent) `hash_get` | Look up 10,000 keys in a hash map of 10,000 | `imbl` 7.1.0 | 132 µs | 78.8 µs | 1.67 |
| [`persistent`](../pkgs/persistent) `hash_insert` | Put 10,000 keys into a hash map | `imbl` 7.1.0 | 465 µs | 447 µs | 1.04 |
| [`persistent`](../pkgs/persistent) `hash_remove` | Take 10,000 keys out of a hash map | `imbl` 7.1.0 | 503 µs | 447 µs | 1.13 |
| [`persistent`](../pkgs/persistent) `hash_union` | Put two hash maps of 10,000 together | `imbl` 7.1.0 | 1.20 ms | 1.12 ms | 1.07 |
| [`persistent`](../pkgs/persistent) `hash_versions` | Change a hash map of 10,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 1.15 ms | 587 µs | 1.97 |
| [`persistent`](../pkgs/persistent) `hash_walk` | Visit 10,000 keys of a hash map | `imbl` 7.1.0 | 47.0 µs | 11.3 µs | 4.16 |
| [`persistent`](../pkgs/persistent) `hash_words` | Count 20,000 words in a hash map | `imbl` 7.1.0 | 1.18 ms | 527 µs | 2.23 |
| [`persistent`](../pkgs/persistent) `list_edit` | Put 1,000 numbers into a list of 20,000 and take 1,000 out | `imbl` 7.1.0 | 27.0 ms | 242 µs | 111.51 |
| [`persistent`](../pkgs/persistent) `list_get` | Read 10,000 places in a list of 100,000 | `imbl` 7.1.0 | 132 µs | 133 µs | 1.00 |
| [`persistent`](../pkgs/persistent) `list_join` | Cut a list of 20,000 in two and join it the other way round, 200 times | `imbl` 7.1.0 | 2.57 ms | 162 µs | 15.85 |
| [`persistent`](../pkgs/persistent) `list_push` | Add 20,000 numbers to a list, and take them out in front | `imbl` 7.1.0 | 439 µs | 201 µs | 2.18 |
| [`persistent`](../pkgs/persistent) `list_versions` | Change a list of 20,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 1.61 ms | 304 µs | 5.29 |
| [`persistent`](../pkgs/persistent) `sorted_diff` | Find 20 changes between two versions of a sorted map of 10,000 | `imbl` 7.1.0 | 1.10 µs | 1.61 µs | 0.68 |
| [`persistent`](../pkgs/persistent) `sorted_get` | Look up 10,000 keys in a sorted map of 10,000 | `imbl` 7.1.0 | 354 µs | 423 µs | 0.84 |
| [`persistent`](../pkgs/persistent) `sorted_insert` | Put 10,000 keys into a sorted map | `imbl` 7.1.0 | 792 µs | 826 µs | 0.96 |
| [`persistent`](../pkgs/persistent) `sorted_remove` | Take 10,000 keys out of a sorted map | `imbl` 7.1.0 | 953 µs | 1.03 ms | 0.92 |
| [`persistent`](../pkgs/persistent) `sorted_union` | Put two sorted maps of 10,000 together | `imbl` 7.1.0 | 1.74 ms | 1.02 ms | 1.71 |
| [`persistent`](../pkgs/persistent) `sorted_versions` | Change a sorted map of 10,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 715 µs | 675 µs | 1.06 |
| [`persistent`](../pkgs/persistent) `sorted_walk` | Visit 10,000 keys in order | `imbl` 7.1.0 | 22.1 µs | 14.8 µs | 1.49 |
| [`plist`](../pkgs/plist) `parse_binary` | 300 records | `plist` 1.11.0 | 543 µs | 486 µs | 1.12 |
| [`plist`](../pkgs/plist) `parse_xml` | 300 records | `plist` 1.11.0 | 1.22 ms | 1.25 ms | 0.98 |
| [`plist`](../pkgs/plist) `write_binary` | 300 records | `plist` 1.11.0 | 313 µs | 235 µs | 1.33 |
| [`pretty`](../pkgs/pretty) `render` | Nested calls, 100 columns | `pretty` 0.12.5 | 3.70 ms | 3.22 ms | 1.15 |
| [`pretty_hex`](../pkgs/pretty_hex) `dump` | 16 KiB | `pretty-hex` 0.5.2 | 391 µs | 219 µs | 1.78 |
| [`primes`](../pkgs/primes) `is_prime` | 1,000 odd numbers of 56 bits | `primal-check` 0.3.4 | 539 µs | 153 µs | 3.52 |
| [`priority_queue`](../pkgs/priority_queue) `push_pop` | Push 5,000 items, raise each, pop them all | `priority-queue` 2.7.0 | 812 µs | 736 µs | 1.10 |
| [`public_suffix`](../pkgs/public_suffix) `domain` | 1,000 names | `publicsuffix` 2.3.0 | 55.9 µs | 41.6 µs | 1.35 |
| [`public_suffix`](../pkgs/public_suffix) `parse` | 1,700 rules | `publicsuffix` 2.3.0 | 543 µs | 269 µs | 2.02 |
| [`quoted_printable`](../pkgs/quoted_printable) `decode` | 64 KiB of UTF-8 text, encoded | `quoted_printable` 0.5.2 | 370 µs | 212 µs | 1.74 |
| [`quoted_printable`](../pkgs/quoted_printable) `encode` | 64 KiB of UTF-8 text | `quoted_printable` 0.5.2 | 304 µs | 258 µs | 1.18 |
| [`rangemap`](../pkgs/rangemap) `insert` | Insert 2,000 ranges, look up 2,000 keys | `rangemap` 1.10.0 | 626 µs | 587 µs | 1.07 |
| [`ranked_set`](../pkgs/ranked_set) `insert` | Insert 5,000 items, find each by value and by position | `skiplist` 2.0.1 | 2.24 ms | 839 µs | 2.67 |
| [`resolv_conf`](../pkgs/resolv_conf) `parse` | One file of 12 lines | `resolv-conf` 0.7.6 | 786 ns | 602 ns | 1.31 |
| [`ripemd`](../pkgs/ripemd) `hash` | RIPEMD-160 of 64 KiB | `ripemd` 0.2.0 | 204 µs | 155 µs | 1.31 |
| [`rlp`](../pkgs/rlp) `decode` | 500 lists of 9 values | `rlp` 0.6.1 | 260 µs | 192 µs | 1.36 |
| [`rlp`](../pkgs/rlp) `encode` | 500 lists of 9 values | `rlp` 0.6.1 | 79.1 µs | 40.8 µs | 1.94 |
| [`rng`](../pkgs/rng) `pcg64` | 10,000 numbers | `rand_pcg` 0.10.3 | 13.7 µs | 13.7 µs | 1.00 |
| [`rng`](../pkgs/rng) `xoshiro256` | 10,000 numbers | `rand_xoshiro` 0.8.2 | 10.7 µs | 10.7 µs | 0.99 |
| [`robust`](../pkgs/robust) `orient2d` | 10,000 triangles, half of them almost flat | `robust` 1.2.0 | 104 µs | 58.9 µs | 1.77 |
| [`roff`](../pkgs/roff) `render` | 2,000 pieces of text | `roff` 1.1.1 | 257 µs | 51.0 µs | 5.04 |
| [`ron`](../pkgs/ron) `parse` | 300 records | `ron` 0.12.3 | 1.03 ms | 290 µs | 3.54 |
| [`ron`](../pkgs/ron) `print` | 300 records | `ron` 0.12.3 | 378 µs | 221 µs | 1.71 |
| [`rope`](../pkgs/rope) `edit` | 1,000 insertions and removals in 64 KiB | `ropey` 1.6.1 | 162 µs | 128 µs | 1.27 |
| [`rope`](../pkgs/rope) `lines` | Read 500 lines and their positions in 64 KiB | `ropey` 1.6.1 | 171 µs | 164 µs | 1.04 |
| [`rtree`](../pkgs/rtree) `bulk` | Build a tree of 5,000 points | `rstar` 0.14.0 | 535 µs | 447 µs | 1.20 |
| [`rtree`](../pkgs/rtree) `insert` | Insert 1,000 points one by one | `rstar` 0.14.0 | 508 µs | 220 µs | 2.30 |
| [`rtree`](../pkgs/rtree) `search` | 200 rectangles and 200 nearest points among 5,000 | `rstar` 0.14.0 | 236 µs | 175 µs | 1.35 |
| [`salsa20`](../pkgs/salsa20) `secretbox` | XSalsa20-Poly1305 of 64 KiB | `crypto_secretbox` 0.1.1 | 102 µs | 43.5 µs | 2.34 |
| [`salsa20`](../pkgs/salsa20) `stream` | 64 KiB | `salsa20` 0.11.0 | 88.4 µs | 30.7 µs | 2.88 |
| [`scale`](../pkgs/scale) `read` | 1,000 records | `parity-scale-codec` 3.8.0 | 136 µs | 113 µs | 1.21 |
| [`scale`](../pkgs/scale) `write` | 1,000 records | `parity-scale-codec` 3.8.0 | 52.8 µs | 27.5 µs | 1.92 |
| [`seahash`](../pkgs/seahash) `hash` | 64 KiB | `seahash` 4.1.0 | 11.3 µs | 11.3 µs | 1.00 |
| [`security`](../pkgs/security) `level` | 500 names | `unicode-security` 0.1.3 | 93.3 µs | 70.2 µs | 1.33 |
| [`security`](../pkgs/security) `skeleton` | 32 KiB in many scripts | `unicode-security` 0.1.3 | 743 µs | 484 µs | 1.54 |
| [`segment_tree`](../pkgs/segment_tree) `fenwick` | Add to 5,000 of 4,096 numbers, sum a prefix each time | `ac-library-rs` 0.2.0 | 75.7 µs | 85.1 µs | 0.89 |
| [`segment_tree`](../pkgs/segment_tree) `join` | Set 5,000 of 4,096 numbers, ask for the least of a range each time | `ac-library-rs` 0.2.0 | 262 µs | 224 µs | 1.17 |
| [`segment_tree`](../pkgs/segment_tree) `lazy` | 2,000 changes and queries of ranges of 4,096 numbers | `ac-library-rs` 0.2.0 | 628 µs | 766 µs | 0.82 |
| [`segmentation`](../pkgs/segmentation) `sentences` | 64 KiB of text in many scripts | `unicode-segmentation` 1.14.0 | 490 µs | 272 µs | 1.80 |
| [`segmentation`](../pkgs/segmentation) `words` | 64 KiB of text in many scripts | `unicode-segmentation` 1.14.0 | 537 µs | 347 µs | 1.55 |
| [`segmentation`](../pkgs/segmentation) `words_ascii` | 64 KiB of ASCII text | `unicode-segmentation` 1.14.0 | 236 µs | 261 µs | 0.90 |
| [`selectors`](../pkgs/selectors) `select` | Four selectors on a page of 40 KiB | `scraper` 0.27.0 | 75.2 µs | 74.5 µs | 1.01 |
| [`shellexpand`](../pkgs/shellexpand) `expand` | 500 paths | `shellexpand` 3.1.2 | 56.4 µs | 46.1 µs | 1.22 |
| [`shlex`](../pkgs/shlex) `join` | Quote and join 1,000 words | `shlex` 1.3.0 | 73.9 µs | 31.9 µs | 2.32 |
| [`shlex`](../pkgs/shlex) `split` | Split 1,000 quoted words | `shlex` 1.3.0 | 74.4 µs | 51.3 µs | 1.45 |
| [`slug`](../pkgs/slug) `slugify` | Titles in many scripts, 32 KiB in all | `slug` 0.1.6 | 111 µs | 122 µs | 0.91 |
| [`smallvec`](../pkgs/smallvec) `push` | Fill 2,000 lists of 4 numbers without the heap | `smallvec` 1.16.7 | 8.06 µs | 13.5 µs | 0.60 |
| [`smallvec`](../pkgs/smallvec) `spill` | Fill 1,000 lists of 8 numbers, 4 of them without the heap | `smallvec` 1.16.7 | 22.4 µs | 24.1 µs | 0.93 |
| [`smawk`](../pkgs/smawk) `online` | Online column minima of 2,000 columns | `smawk` 0.3.3 | 59.9 µs | 60.9 µs | 0.98 |
| [`sourcemap`](../pkgs/sourcemap) `lookup` | 1,000 places among 3,000 mappings | `sourcemap` 9.3.2 | 44.7 µs | 29.4 µs | 1.52 |
| [`sourcemap`](../pkgs/sourcemap) `parse` | 3,000 mappings | `sourcemap` 9.3.2 | 137 µs | 55.0 µs | 2.49 |
| [`spdx`](../pkgs/spdx) `allows` | Parse and decide 500 expressions | `spdx` 0.13.8 | 173 µs | 119 µs | 1.46 |
| [`stats`](../pkgs/stats) `gamma_p` | 1,000 values | `statrs` 0.19.1 | 86.5 µs | 71.3 µs | 1.21 |
| [`stats`](../pkgs/stats) `normal_cdf` | 2,000 values | `statrs` 0.19.1 | 20.0 µs | 13.0 µs | 1.54 |
| [`stats`](../pkgs/stats) `student_quantile` | 200 values | `statrs` 0.19.1 | 123 µs | 105 µs | 1.18 |
| [`stemmer`](../pkgs/stemmer) `english` | 5,000 words | `rust-stemmers` 1.2.0 | 859 µs | 600 µs | 1.43 |
| [`stringprep`](../pkgs/stringprep) `saslprep` | 1,000 names in many scripts | `stringprep` 0.1.5 | 127 µs | 120 µs | 1.06 |
| [`strsim`](../pkgs/strsim) `damerau` | Damerau-Levenshtein, 200 pairs of names | `strsim` 0.11.1 | 372 µs | 182 µs | 2.05 |
| [`strsim`](../pkgs/strsim) `jaro_winkler` | 200 pairs of names | `strsim` 0.11.1 | 134 µs | 66.0 µs | 2.03 |
| [`strsim`](../pkgs/strsim) `levenshtein` | 200 pairs of names | `strsim` 0.11.1 | 123 µs | 69.1 µs | 1.78 |
| [`structured_fields`](../pkgs/structured_fields) `dictionary` | 500 headers | `sfv` 0.17.0 | 660 µs | 409 µs | 1.61 |
| [`succinct`](../pkgs/succinct) `elias_fano` | Pack 10,000 rising numbers, read them, find 5,000 others | `sucds` 0.11.0 | 831 µs | 245 µs | 3.39 |
| [`succinct`](../pkgs/succinct) `rank_select` | 10,000 ranks and selects in 256 K bits | `sucds` 0.11.0 | 160 µs | 123 µs | 1.30 |
| [`succinct`](../pkgs/succinct) `wavelet` | Ranks, selects and medians in 10,000 numbers | `sucds` 0.11.0 | 758 µs | 811 µs | 0.93 |
| [`suffix_array`](../pkgs/suffix_array) `sort` | Sort the suffixes of a text of 100 KB | `divsufsort` 2.0.0 | 3.43 ms | 2.40 ms | 1.43 |
| [`terminfo`](../pkgs/terminfo) `expand` | Move the cursor 200 times, set 200 colours | `terminfo` 0.9.0 | 103 µs | 41.0 µs | 2.52 |
| [`terminfo`](../pkgs/terminfo) `parse` | One entry with 133 strings | `terminfo` 0.9.0 | 21.6 µs | 7.32 µs | 2.94 |
| [`textwrap`](../pkgs/textwrap) `first_fit` | 64 KiB of English to 72 columns | `textwrap` 0.16.4 | 742 µs | 460 µs | 1.61 |
| [`textwrap`](../pkgs/textwrap) `optimal_fit` | 64 KiB of English to 72 columns | `textwrap` 0.16.4 | 2.10 ms | 1.22 ms | 1.73 |
| [`tiff`](../pkgs/tiff) `read` | 200 x 200 pixels in RGB, LZW | `tiff` 0.11.3 | 671 µs | 479 µs | 1.40 |
| [`tinytemplate`](../pkgs/tinytemplate) `render` | A table of 200 rows | `tinytemplate` 1.2.1 | 64.6 µs | 56.4 µs | 1.14 |
| [`tree`](../pkgs/tree) `show` | 1,000 nodes | `termtree` 1.0.0 | 36.6 µs | 20.7 µs | 1.77 |
| [`truncate`](../pkgs/truncate) `end` | 1,000 names to 12 columns | `unicode-truncate` 2.0.1 | 68.5 µs | 61.1 µs | 1.12 |
| [`ttf`](../pkgs/ttf) `outline` | Outlines of 200 characters | `ttf-parser` 0.25.1 | 78.5 µs | 77.7 µs | 1.01 |
| [`twofish`](../pkgs/twofish) `cbc` | Twofish-256-CBC of 64 KiB | `twofish` 0.8.0 | 24.1 ms | 372 µs | 64.77 |
| [`ucd`](../pkgs/ucd) `identifiers` | Which characters of 64 KiB can start or continue a name | `unicode-ident` 1.0.27 | 114 µs | 185 µs | 0.62 |
| [`ucd`](../pkgs/ucd) `script` | The script of each character in 64 KiB | `unicode-script` 0.5.9 | 760 µs | 187 µs | 4.07 |
| [`ulid`](../pkgs/ulid) `format` | 1,000 identifiers | `ulid` 3.0.0 | 30.3 µs | 22.8 µs | 1.33 |
| [`ulid`](../pkgs/ulid) `parse` | 1,000 identifiers | `ulid` 3.0.0 | 10.0 µs | 9.23 µs | 1.09 |
| [`unescaper`](../pkgs/unescaper) `unescape` | 64 KiB with an escape in most sentences | `unescaper` 0.2.0 | 266 µs | 42.4 µs | 6.27 |
| [`union_find`](../pkgs/union_find) `union` | 10,000 unions of 10,000 keys, then find each | `ena` 0.14.4 | 266 µs | 237 µs | 1.12 |
| [`unit_prefix`](../pkgs/unit_prefix) `decimal` | 10,000 numbers | `unit-prefix` 0.5.2 | 64.7 µs | 64.9 µs | 1.00 |
| [`version`](../pkgs/version) `compare` | 1,000 pairs | `version-compare` 0.2.2 | 103 µs | 26.1 µs | 3.95 |
| [`wildmatch`](../pkgs/wildmatch) `matches` | Two patterns against 1,000 names | `wildmatch` 2.7.0 | 96.0 µs | 84.7 µs | 1.13 |
| [`winnow`](../pkgs/winnow) `sum` | Evaluate 16 KiB of nested sums | `winnow` 1.0.5 | 63.7 µs | 61.5 µs | 1.04 |
| [`y4m`](../pkgs/y4m) `copy` | Read and write 20 frames of 160 x 120 | `y4m` 0.8.0 | 58.0 µs | 43.6 µs | 1.33 |
| [`z85`](../pkgs/z85) `decode` | 80 KiB of text | `z85` 3.0.7 | 48.8 µs | 36.4 µs | 1.34 |
| [`z85`](../pkgs/z85) `encode` | 64 KiB | `z85` 3.0.7 | 64.1 µs | 66.8 µs | 0.96 |
| [`zerotrie`](../pkgs/zerotrie) `build` | Build a trie of 4,000 paths | `zerotrie` 0.2.5 | 2.71 ms | 1.23 ms | 2.20 |
| [`zerotrie`](../pkgs/zerotrie) `get` | Look up 4,000 paths | `zerotrie` 0.2.5 | 528 µs | 480 µs | 1.10 |
| [`zopfli`](../pkgs/zopfli) `deflate` | 8 KiB of text, 5 iterations | `zopfli` 0.8.4 | 16.5 ms | 16.4 ms | 1.01 |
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
- Floating point results that go through a mathematical library are compared after rounding to `f32`, because the last few digits differ. `robust` is compared by sign, which is what it promises. The input for `ron` leaves out combining characters: the crate writes them as `\u{…}`, and the port as they are.
- These are single scenes with made-up input, on one machine. A different input can change a ratio a lot. [The comparison of the outputs](../CRATES.md#comparing-with-the-original-crates) covers far more inputs than this page.

Not measured, because they are not ports of one crate or only help other packages: `cff`, `flatbuffers`, `http_text`, `ifd`, `json_place`, `json_value`, `kv_store`, `outline`, `packed`, `parquet_columns`, `pixelmatch`, `plan`, `png`, `rigid`, `ripple`, `sand`, `snapshot`, `sqlite`, `wasm`, `wasm_bind` and `wit_bind`. Some of them have pages of their own [in this directory](README.md).
