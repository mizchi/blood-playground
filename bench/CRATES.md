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
282 scenes from 156 packages. The port is more than 1.1 times as fast in 184, about the same in 63, and slower in 35, of which 6 are more than 5 times slower. The median ratio is 1.35.

| Package and scene | What is measured | Original | Its time | Port | Ratio |
| --- | --- | --- | ---: | ---: | ---: |
| [`aes`](../pkgs/aes) `ctr` | AES-128-CTR of 64 KiB | `aes` 0.9.4 | 8.54 µs | 64.9 µs | 0.13 |
| [`aho_corasick`](../pkgs/aho_corasick) `build` | Build a finder for 4,000 paths | `daachorse` 5.1.0 | 5.73 ms | 5.23 ms | 1.09 |
| [`aho_corasick`](../pkgs/aho_corasick) `chars` | Find 500 words in 100 KB of Japanese | `daachorse` 5.1.0 | 259 µs | 297 µs | 0.87 |
| [`aho_corasick`](../pkgs/aho_corasick) `find` | Find 500 words in 100 KB of English | `daachorse` 5.1.0 | 382 µs | 428 µs | 0.89 |
| [`aho_corasick`](../pkgs/aho_corasick) `rare` | Find 20 rare words in 100 KB of English | `daachorse` 5.1.0 | 50.3 µs | 39.1 µs | 1.29 |
| [`approx`](../pkgs/approx) `near` | Compare 5,000 pairs | `approx` 0.5.1 | 9.79 µs | 8.22 µs | 1.19 |
| [`arraydeque`](../pkgs/arraydeque) `queue` | 10,000 pushes and pops at both ends | `arraydeque` 0.5.1 | 60.6 µs | 71.0 µs | 0.85 |
| [`atlas`](../pkgs/atlas) `allocate` | Place 500 rectangles in 1024 x 1024 | `etagere` 0.3.1 | 13.5 µs | 10.2 µs | 1.33 |
| [`bech32`](../pkgs/bech32) `decode` | 200 keys of 32 bytes | `bech32` 0.12.0 | 89.4 µs | 43.2 µs | 2.07 |
| [`bech32`](../pkgs/bech32) `encode` | 200 keys of 32 bytes | `bech32` 0.12.0 | 67.5 µs | 30.3 µs | 2.23 |
| [`bidi`](../pkgs/bidi) `levels` | 64 KiB of Hebrew, Arabic and English | `unicode-bidi` 0.3.18 | 2.41 ms | 1.36 ms | 1.77 |
| [`bimap`](../pkgs/bimap) `insert` | Insert 5,000 pairs, look each up both ways | `bimap` 0.6.3 | 800 µs | 96.6 µs | 8.28 |
| [`bincode`](../pkgs/bincode) `postcard` | Write 1,000 records | `postcard` 1.2.0 | 37.5 µs | 21.1 µs | 1.78 |
| [`bincode`](../pkgs/bincode) `read` | 1,000 records in the standard format of version 2 | `bincode` 2.0.1 | 105 µs | 63.6 µs | 1.65 |
| [`bincode`](../pkgs/bincode) `write` | 1,000 records in the standard format of version 2 | `bincode` 2.0.1 | 16.8 µs | 17.2 µs | 0.98 |
| [`bip39`](../pkgs/bip39) `encode` | 200 phrases of 24 words | `bip39` 3.0.0 | 109 µs | 24.5 µs | 4.43 |
| [`bip39`](../pkgs/bip39) `seed` | One seed, 2,048 rounds of HMAC-SHA-512 | `bip39` 3.0.0 | 837 µs | 766 µs | 1.09 |
| [`bit_packing`](../pkgs/bit_packing) `pack` | Pack 10,240 numbers in rising order | `bitpacking` 0.9.3 | 3.09 µs | 2.96 µs | 1.04 |
| [`bit_packing`](../pkgs/bit_packing) `unpack` | Unpack 10,240 numbers in rising order | `bitpacking` 0.9.3 | 2.41 µs | 2.12 µs | 1.14 |
| [`bit_vec`](../pkgs/bit_vec) `logic` | Or, and, xor and count of 100,000 bits | `bit-vec` 0.8.0 | 1.57 µs | 1.26 µs | 1.25 |
| [`bit_vec`](../pkgs/bit_vec) `push` | Push 20,000 bits and set 5,000 | `bit-vec` 0.8.0 | 42.2 µs | 23.0 µs | 1.83 |
| [`bit_vec`](../pkgs/bit_vec) `read` | Read 100,000 bits one by one | `bit-vec` 0.8.0 | 63.1 µs | 59.7 µs | 1.06 |
| [`blowfish`](../pkgs/blowfish) `bcrypt` | bcrypt with cost 5 | `bcrypt` 0.19.3 | 1.74 ms | 1.78 ms | 0.98 |
| [`blowfish`](../pkgs/blowfish) `cbc` | Blowfish-CBC of 64 KiB | `blowfish` 0.10.0 | 482 µs | 477 µs | 1.01 |
| [`bm25`](../pkgs/bm25) `search` | 20 searches among 300 documents | `bm25` 2.3.2 | 1.92 ms | 650 µs | 2.95 |
| [`borsh`](../pkgs/borsh) `read` | 1,000 records | `borsh` 1.9.0 | 81.1 µs | 30.5 µs | 2.66 |
| [`borsh`](../pkgs/borsh) `write` | 1,000 records | `borsh` 1.9.0 | 8.29 µs | 9.36 µs | 0.89 |
| [`bs58`](../pkgs/bs58) `decode` | 200 keys of 32 bytes | `bs58` 0.5.1 | 73.4 µs | 21.4 µs | 3.42 |
| [`bs58`](../pkgs/bs58) `encode` | 200 keys of 32 bytes | `bs58` 0.5.1 | 157 µs | 98.8 µs | 1.59 |
| [`bson`](../pkgs/bson) `decode` | 300 records | `bson` 3.1.0 | 472 µs | 167 µs | 2.83 |
| [`bson`](../pkgs/bson) `encode` | 300 records | `bson` 3.1.0 | 47.7 µs | 42.1 µs | 1.13 |
| [`bzip2`](../pkgs/bzip2) `compress` | 128 KiB of English text, level 9 | `bzip2` 0.6.1 | 7.70 ms | 5.85 ms | 1.32 |
| [`bzip2`](../pkgs/bzip2) `decompress` | 128 KiB of English text | `bzip2` 0.6.1 | 1.95 ms | 1.84 ms | 1.06 |
| [`caseless`](../pkgs/caseless) `compatibility` | Compare 8 KiB with its upper case | `caseless` 0.2.2 | 510 µs | 410 µs | 1.24 |
| [`caseless`](../pkgs/caseless) `fold` | 64 KiB in many scripts | `caseless` 0.2.2 | 480 µs | 402 µs | 1.19 |
| [`cassowary`](../pkgs/cassowary) `layout` | A row of 30 boxes, resized 20 times | `cassowary` 0.3.0 | 970 µs | 367 µs | 2.64 |
| [`cesu8`](../pkgs/cesu8) `decode` | 64 KiB in many scripts | `cesu8` 1.1.0 | 117 µs | 24.3 µs | 4.83 |
| [`cesu8`](../pkgs/cesu8) `encode` | 64 KiB in many scripts | `cesu8` 1.1.0 | 134 µs | 71.0 µs | 1.89 |
| [`cfb`](../pkgs/cfb) `read` | 40 streams, 105 KiB | `cfb` 0.17.0 | 64.9 µs | 36.4 µs | 1.78 |
| [`cipher`](../pkgs/cipher) `cbc_decrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 7.10 µs | 85.1 µs | 0.08 |
| [`cipher`](../pkgs/cipher) `cbc_encrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 51.6 µs | 328 µs | 0.16 |
| [`cipher`](../pkgs/cipher) `ccm` | AES-128-CCM of 64 KiB | `ccm` 0.6.1 | 53.1 µs | 251 µs | 0.21 |
| [`cipher`](../pkgs/cipher) `cmac` | AES-128-CMAC of 64 KiB | `cmac` 0.8.0 | 34.7 µs | 218 µs | 0.16 |
| [`cipher`](../pkgs/cipher) `key_wrap` | Wrap 200 keys of 32 bytes | `aes-kw` 0.3.1 | 70.3 µs | 439 µs | 0.16 |
| [`cityhash`](../pkgs/cityhash) `128` | 64 KiB, version 1.1.0 | `cityhash-rs` 1.0.1 | 3.40 µs | 3.26 µs | 1.04 |
| [`cobs`](../pkgs/cobs) `decode` | 64 KiB | `cobs` 0.5.1 | 64.9 µs | 31.1 µs | 2.09 |
| [`cobs`](../pkgs/cobs) `encode` | 64 KiB | `cobs` 0.5.1 | 40.5 µs | 12.5 µs | 3.24 |
| [`color_quant`](../pkgs/color_quant) `learn` | 256 colours for 128 x 128 pixels | `color_quant` 1.1.0 | 1.01 ms | 757 µs | 1.33 |
| [`complex`](../pkgs/complex) `arithmetic` | 10,000 steps of z * w + c, then a division | `num-complex` 0.4.6 | 90.0 µs | 91.6 µs | 0.98 |
| [`complex`](../pkgs/complex) `exp` | exp and ln of 1,000 numbers | `num-complex` 0.4.6 | 46.8 µs | 54.7 µs | 0.85 |
| [`crc`](../pkgs/crc) `16` | CRC-16/XMODEM of 64 KiB | `crc` 3.4.0 | 167 µs | 37.9 µs | 4.40 |
| [`crc`](../pkgs/crc) `32` | CRC-32/ISO-HDLC of 64 KiB | `crc` 3.4.0 | 137 µs | 33.9 µs | 4.04 |
| [`css`](../pkgs/css) `parse` | 600 rules, 100 KiB | `cssparser` 0.37.0 | 1.15 ms | 1.14 ms | 1.01 |
| [`css`](../pkgs/css) `tokenize` | 600 rules, 100 KiB | `cssparser` 0.37.0 | 999 µs | 795 µs | 1.26 |
| [`cvss`](../pkgs/cvss) `score` | 500 vectors | `cvss` 3.0.0 | 225 µs | 71.2 µs | 3.17 |
| [`data_url`](../pkgs/data_url) `parse` | 64 KiB in base64 | `data-url` 0.3.2 | 99.3 µs | 13.3 µs | 7.48 |
| [`ddsketch`](../pkgs/ddsketch) `add` | Add 10,000 numbers, read 4 quantiles | `sketches-ddsketch` 0.4.2 | 61.1 µs | 60.8 µs | 1.00 |
| [`demangle`](../pkgs/demangle) `demangle` | 1,000 symbols, old and new | `rustc-demangle` 0.1.28 | 336 µs | 251 µs | 1.34 |
| [`des`](../pkgs/des) `triple_cbc` | 3DES-CBC of 16 KiB | `des` 0.9.0 | 1.24 ms | 941 µs | 1.32 |
| [`deunicode`](../pkgs/deunicode) `ascii` | 64 KiB in many scripts | `deunicode` 1.6.2 | 251 µs | 172 µs | 1.46 |
| [`diagnostic`](../pkgs/diagnostic) `render` | One error with 3 labels in 40 lines | `annotate-snippets` 0.12.18 | 4.00 µs | 4.12 µs | 0.97 |
| [`distr`](../pkgs/distr) `gamma` | 10,000 numbers | `rand_distr` 0.6.0 | 43.1 µs | 48.9 µs | 0.88 |
| [`distr`](../pkgs/distr) `normal` | 10,000 numbers | `rand_distr` 0.6.0 | 20.0 µs | 20.3 µs | 0.99 |
| [`double_array`](../pkgs/double_array) `build` | Build a double array of 4,000 paths | `yada` 0.7.0 | 32.6 ms | 3.69 ms | 8.84 |
| [`double_array`](../pkgs/double_array) `get` | Look up 4,000 paths | `yada` 0.7.0 | 175 µs | 166 µs | 1.05 |
| [`double_array`](../pkgs/double_array) `prefixes` | Find the words at every place of 10 kB of text | `yada` 0.7.0 | 62.5 µs | 36.4 µs | 1.72 |
| [`ego_tree`](../pkgs/ego_tree) `build` | Append 5,000 nodes to parents all over the tree | `ego-tree` 0.11.1 | 57.3 µs | 71.6 µs | 0.80 |
| [`ego_tree`](../pkgs/ego_tree) `move` | Move 5,000 nodes under the root | `ego-tree` 0.11.1 | 37.9 µs | 41.1 µs | 0.92 |
| [`ego_tree`](../pkgs/ego_tree) `walk` | Visit 5,000 nodes in order | `ego-tree` 0.11.1 | 33.3 µs | 40.0 µs | 0.83 |
| [`email`](../pkgs/email) `parse` | 1,000 addresses | `email_address` 0.2.10 | 285 µs | 86.0 µs | 3.31 |
| [`encoding`](../pkgs/encoding) `latin_decode` | 64 KiB of windows-1252 | `encoding_rs` 0.8.44 | 20.6 µs | 19.8 µs | 1.04 |
| [`encoding`](../pkgs/encoding) `sjis_decode` | 48 KiB of Japanese in Shift_JIS | `encoding_rs` 0.8.44 | 121 µs | 86.2 µs | 1.40 |
| [`encoding`](../pkgs/encoding) `sjis_encode` | 64 KiB of Japanese to Shift_JIS | `encoding_rs` 0.8.44 | 663 µs | 160 µs | 4.15 |
| [`fax`](../pkgs/fax) `decode` | 512 x 400 pixels, Group 4 | `fax` 0.2.7 | 796 µs | 318 µs | 2.50 |
| [`fax`](../pkgs/fax) `encode` | 512 x 400 pixels, Group 4 | `fax` 0.2.7 | 787 µs | 370 µs | 2.13 |
| [`fsst`](../pkgs/fsst) `compress` | Compress 4,000 paths, 74 KB in all | `fsst` 15.0.0 | 1.06 ms | 705 µs | 1.50 |
| [`fsst`](../pkgs/fsst) `compress_text` | Compress 1 MB of English, line by line | `fsst` 15.0.0 | 3.32 ms | 1.50 ms | 2.21 |
| [`fsst`](../pkgs/fsst) `decompress` | Decompress 1 MB of English | `fsst` 15.0.0 | 164 µs | 200 µs | 0.82 |
| [`fsst`](../pkgs/fsst) `get` | Read 4,000 compressed paths one by one, in any order | `fsst` 15.0.0 | 110 µs | 80.2 µs | 1.37 |
| [`fst`](../pkgs/fst) `build` | Build a map of 4,000 paths | `fst` 0.4.7 | 2.61 ms | 1.03 ms | 2.54 |
| [`fst`](../pkgs/fst) `fuzzy` | Find 5 words within 2 changes among 4,000 paths | `fst` 0.4.7 | 47.2 µs | 52.8 µs | 0.89 |
| [`fst`](../pkgs/fst) `get` | Look up 4,000 paths | `fst` 0.4.7 | 850 µs | 1.18 ms | 0.72 |
| [`fst`](../pkgs/fst) `stream` | Go through a map of 4,000 paths | `fst` 0.4.7 | 667 µs | 621 µs | 1.07 |
| [`fst`](../pkgs/fst) `union` | Merge three maps of 2,000 paths | `fst` 0.4.7 | 1.47 ms | 1.24 ms | 1.18 |
| [`fuse_filter`](../pkgs/fuse_filter) `build` | Build a filter of 50,000 numbers | `xorf` 0.13.0 | 967 µs | 1.19 ms | 0.81 |
| [`fuse_filter`](../pkgs/fuse_filter) `contains` | Ask for 50,000 numbers | `xorf` 0.13.0 | 135 µs | 137 µs | 0.99 |
| [`gcm_siv`](../pkgs/gcm_siv) `seal` | AES-256-GCM-SIV of 64 KiB | `aes-gcm-siv` 0.12.1 | 13.7 µs | 104 µs | 0.13 |
| [`graphql`](../pkgs/graphql) `parse` | 150 queries, 30 KiB | `graphql-parser` 0.4.1 | 1.03 ms | 340 µs | 3.04 |
| [`graphql`](../pkgs/graphql) `print` | 150 queries, 30 KiB | `graphql-parser` 0.4.1 | 30.1 µs | 30.4 µs | 0.99 |
| [`grid`](../pkgs/grid) `insert` | Insert 20 columns and 20 rows, take 20 away | `grid` 0.18.0 | 342 µs | 400 µs | 0.85 |
| [`grid`](../pkgs/grid) `turn` | Turn a grid of 100 by 80 and flip it | `grid` 0.18.0 | 4.45 µs | 8.81 µs | 0.50 |
| [`half`](../pkgs/half) `from_f32` | 10,000 numbers to binary16 | `half` 2.7.1 | 10.4 µs | 10.7 µs | 0.98 |
| [`half`](../pkgs/half) `to_f32` | 10,000 numbers from binary16 | `half` 2.7.1 | 18.6 µs | 18.5 µs | 1.00 |
| [`handlebars`](../pkgs/handlebars) `render` | A table of 200 rows | `handlebars` 6.4.4 | 177 µs | 70.5 µs | 2.51 |
| [`hashbag`](../pkgs/hashbag) `count` | Count 10,000 numbers of 1,000 kinds | `hashbag` 0.1.13 | 103 µs | 48.7 µs | 2.11 |
| [`hashbag`](../pkgs/hashbag) `difference` | What one bag of 5,000 has more than another | `hashbag` 0.1.13 | 50.3 µs | 22.9 µs | 2.19 |
| [`hdr`](../pkgs/hdr) `encode` | Write a histogram of 10,000 values | `hdrhistogram` 7.6.0 | 4.03 µs | 4.29 µs | 0.94 |
| [`hdr`](../pkgs/hdr) `record` | Record 10,000 values, read 4 quantiles | `hdrhistogram` 7.6.0 | 31.9 µs | 31.6 µs | 1.01 |
| [`heck`](../pkgs/heck) `camel` | 1,000 names to UpperCamelCase | `heck` 0.5.0 | 389 µs | 115 µs | 3.39 |
| [`heck`](../pkgs/heck) `snake` | 1,000 names to snake_case | `heck` 0.5.0 | 393 µs | 128 µs | 3.08 |
| [`html_parser`](../pkgs/html_parser) `parse` | A page of 40 KiB | `html5ever` 0.39.0 | 755 µs | 346 µs | 2.18 |
| [`http_auth`](../pkgs/http_auth) `parse` | 500 headers | `http-auth` 0.1.10 | 829 µs | 334 µs | 2.48 |
| [`http_range`](../pkgs/http_range) `parse` | 1,000 headers | `http-range-header` 0.4.2 | 101 µs | 94.2 µs | 1.07 |
| [`humantime`](../pkgs/humantime) `format` | 1,000 durations | `humantime` 2.4.0 | 259 µs | 205 µs | 1.26 |
| [`humantime`](../pkgs/humantime) `parse` | 1,000 durations | `humantime` 2.4.0 | 62.4 µs | 57.3 µs | 1.09 |
| [`inflector`](../pkgs/inflector) `plural` | 1,000 words | `Inflector` 0.11.4 | 925 µs | 354 µs | 2.62 |
| [`inflector`](../pkgs/inflector) `table_case` | 1,000 names | `Inflector` 0.11.4 | 1.10 ms | 521 µs | 2.12 |
| [`ini`](../pkgs/ini) `parse` | 2,000 entries in 100 sections | `rust-ini` 0.21.3 | 704 µs | 336 µs | 2.09 |
| [`interner`](../pkgs/interner) `intern` | 10,000 words, 1,000 of them different | `string-interner` 0.20.0 | 119 µs | 127 µs | 0.94 |
| [`interval_tree`](../pkgs/interval_tree) `build` | Build a tree of 5,000 intervals | `sif-itree` 0.4.1 | 66.0 µs | 91.3 µs | 0.72 |
| [`interval_tree`](../pkgs/interval_tree) `query` | 2,000 queries of 5,000 intervals | `sif-itree` 0.4.1 | 190 µs | 250 µs | 0.76 |
| [`iri`](../pkgs/iri) `parse` | 500 addresses, normalized | `iri-string` 0.7.16 | 258 µs | 249 µs | 1.04 |
| [`iso8601`](../pkgs/iso8601) `parse` | 1,000 moments | `ixdtf` 0.6.7 | 29.2 µs | 31.1 µs | 0.94 |
| [`itertools`](../pkgs/itertools) `combinations` | 4 out of 24 items, 10,626 combinations | `itertools` 0.14.0 | 135 µs | 52.4 µs | 2.57 |
| [`itertools`](../pkgs/itertools) `kmerge` | Merge 64 sorted lists of 128 numbers | `itertools` 0.14.0 | 188 µs | 206 µs | 0.91 |
| [`itertools`](../pkgs/itertools) `unique` | Unique values of 10,000 numbers | `itertools` 0.14.0 | 182 µs | 87.7 µs | 2.07 |
| [`js_number`](../pkgs/js_number) `format` | 10,000 numbers | `ryu-js` 1.0.4 | 528 µs | 308 µs | 1.71 |
| [`json5`](../pkgs/json5) `parse` | 90 KiB with comments | `json5` 1.3.8 | 534 µs | 409 µs | 1.31 |
| [`json5`](../pkgs/json5) `print` | 300 records | `json5` 1.3.8 | 558 µs | 172 µs | 3.25 |
| [`json_canonical`](../pkgs/json_canonical) `print` | 300 records | `serde_json_canonicalizer` 0.4.1 | 558 µs | 128 µs | 4.36 |
| [`json_comments`](../pkgs/json_comments) `strip` | 90 KiB with comments | `json-strip-comments` 3.1.3 | 71.9 µs | 28.9 µs | 2.48 |
| [`json_patch`](../pkgs/json_patch) `apply` | 600 changes to 200 records | `json-patch` 4.2.0 | 285 µs | 199 µs | 1.44 |
| [`json_patch`](../pkgs/json_patch) `merge` | One object of 200 members onto another | `json-patch` 4.2.0 | 52.9 µs | 32.5 µs | 1.63 |
| [`json_schema`](../pkgs/json_schema) `accepts` | 300 records | `jsonschema` 0.46.10 | 42.9 µs | 68.4 µs | 0.63 |
| [`jsonpath`](../pkgs/jsonpath) `query` | Three queries on 300 records | `jsonpath-rust` 1.0.13 | 437 µs | 71.0 µs | 6.16 |
| [`lab`](../pkgs/lab) `ciede2000` | 1,000 pairs of colours | `deltae` 0.3.2 | 149 µs | 136 µs | 1.10 |
| [`langid`](../pkgs/langid) `parse` | Parse and maximise 1,000 tags | `unic-langid` 0.9.6 | 85.8 µs | 87.3 µs | 0.98 |
| [`linebreak`](../pkgs/linebreak) `find` | 64 KiB of English text | `icu_segmenter` 2.4.0 | 632 µs | 335 µs | 1.88 |
| [`linked_list`](../pkgs/linked_list) `move` | Move each of 5,000 items after another, remove half, walk | `dlv-list` 0.6.0 | 72.4 µs | 93.8 µs | 0.77 |
| [`linkify`](../pkgs/linkify) `links` | 70 KiB of text with 300 links | `linkify` 0.12.0 | 25.1 µs | 19.5 µs | 1.29 |
| [`litemap`](../pkgs/litemap) `build` | Collect 5,000 pairs in any order | `litemap` 0.8.3 | 66.3 µs | 90.4 µs | 0.73 |
| [`litemap`](../pkgs/litemap) `get` | Look up 5,000 keys in a map of 5,000 | `litemap` 0.8.3 | 112 µs | 154 µs | 0.73 |
| [`litemap`](../pkgs/litemap) `insert` | Insert 1,000 pairs one by one | `litemap` 0.8.3 | 46.6 µs | 96.3 µs | 0.48 |
| [`louds`](../pkgs/louds) `build` | Build a trie of 4,000 paths | `trie-rs` 0.4.2 | 5.29 ms | 1.41 ms | 3.75 |
| [`louds`](../pkgs/louds) `children` | Visit the children of 20,000 nodes | `louds-rs` 0.7.0 | 9.90 ms | 273 µs | 36.21 |
| [`louds`](../pkgs/louds) `get` | Look up 4,000 paths | `trie-rs` 0.4.2 | 46.9 ms | 1.41 ms | 33.34 |
| [`louds`](../pkgs/louds) `parents` | Go up to the root from 2,000 nodes of 20,000 | `louds-rs` 0.7.0 | 12.8 ms | 612 µs | 20.88 |
| [`louds`](../pkgs/louds) `parse` | Read the shape of a tree of 20,000 nodes | `louds-rs` 0.7.0 | 517 µs | 116 µs | 4.46 |
| [`louds`](../pkgs/louds) `prefixes` | Find the words at every place of 10 kB of text | `trie-rs` 0.4.2 | 13.3 ms | 388 µs | 34.38 |
| [`louds`](../pkgs/louds) `starts` | Find the paths that start with each of 43 words, 4,000 in all | `trie-rs` 0.4.2 | 19.2 ms | 306 µs | 62.86 |
| [`louds`](../pkgs/louds) `type` | Type 500 paths, and ask after each letter what it is | `trie-rs` 0.4.2 | 10.6 ms | 219 µs | 48.35 |
| [`lzw`](../pkgs/lzw) `decode` | 256 x 256 pixels in 16 colours, GIF order | `weezl` 0.1.12 | 162 µs | 83.3 µs | 1.94 |
| [`lzw`](../pkgs/lzw) `encode` | 256 x 256 pixels in 16 colours, GIF order | `weezl` 0.1.12 | 866 µs | 473 µs | 1.83 |
| [`mail`](../pkgs/mail) `parse` | Text and an attachment, 100 KiB | `mailparse` 0.19.0 | 122 µs | 102 µs | 1.20 |
| [`mail_word`](../pkgs/mail_word) `encode` | 500 subjects in many scripts | `email-encoding` 0.4.4 | 77.8 µs | 61.6 µs | 1.26 |
| [`maxminddb`](../pkgs/maxminddb) `lookup` | 1,000 addresses, 200 networks | `maxminddb` 0.34.1 | 65.6 µs | 59.1 µs | 1.11 |
| [`min_max_heap`](../pkgs/min_max_heap) `build` | Heap order for 10,000 numbers | `min-max-heap` 1.3.0 | 46.8 µs | 42.3 µs | 1.11 |
| [`min_max_heap`](../pkgs/min_max_heap) `push_pop` | Push 5,000 and pop from both ends | `min-max-heap` 1.3.0 | 318 µs | 187 µs | 1.70 |
| [`multibase`](../pkgs/multibase) `base32` | Encode 64 KiB | `multibase` 0.9.3 | 29.3 µs | 19.2 µs | 1.53 |
| [`multibase`](../pkgs/multibase) `base32_decode` | Decode 102 KiB of text | `multibase` 0.9.3 | 31.9 µs | 14.9 µs | 2.14 |
| [`multibase`](../pkgs/multibase) `base62` | 1,000 numbers | `base62` 2.3.0 | 22.5 µs | 9.65 µs | 2.34 |
| [`multibase`](../pkgs/multibase) `varint` | Write and read 10,000 numbers | `unsigned-varint` 0.8.0 | 86.2 µs | 58.9 µs | 1.46 |
| [`multipart`](../pkgs/multipart) `parse` | 10 files, 64 KiB in all | `multer` 3.1.0 | 11.6 µs | 7.38 µs | 1.57 |
| [`murmur3`](../pkgs/murmur3) `128` | 64 KiB | `murmur3` 0.6.1 | 9.59 µs | 9.81 µs | 0.98 |
| [`murmur3`](../pkgs/murmur3) `32` | 64 KiB | `murmur3` 0.6.1 | 21.2 µs | 21.5 µs | 0.99 |
| [`nanoid`](../pkgs/nanoid) `generate` | 1,000 identifiers of 21 letters | `nanoid` 0.5.0 | 37.4 µs | 18.0 µs | 2.08 |
| [`natord`](../pkgs/natord) `sort` | Sort 1,000 file names | `natord` 1.0.9 | 369 µs | 211 µs | 1.75 |
| [`ndarray`](../pkgs/ndarray) `dot` | Multiply 64 x 64 matrices | `ndarray` 0.17.2 | 11.9 µs | 12.2 µs | 0.97 |
| [`ndarray`](../pkgs/ndarray) `fold_axis` | Sum the columns of a 256 x 256 array | `ndarray` 0.17.2 | 6.74 µs | 5.36 µs | 1.26 |
| [`nested_query`](../pkgs/nested_query) `parse` | 200 queries | `serde_qs` 1.1.3 | 293 µs | 213 µs | 1.38 |
| [`normalization`](../pkgs/normalization) `nfc` | 64 KiB of text in many scripts | `unicode-normalization` 0.1.26 | 606 µs | 325 µs | 1.87 |
| [`normalization`](../pkgs/normalization) `nfd` | 64 KiB of text in many scripts | `unicode-normalization` 0.1.26 | 440 µs | 315 µs | 1.40 |
| [`normalization`](../pkgs/normalization) `nfkc_ascii` | 64 KiB of ASCII text | `unicode-normalization` 0.1.26 | 640 µs | 105 µs | 6.08 |
| [`num_format`](../pkgs/num_format) `integer` | 2,000 numbers | `num-format` 0.4.4 | 72.8 µs | 66.0 µs | 1.10 |
| [`ogg`](../pkgs/ogg) `read` | 200 packets, 120 KiB | `ogg` 0.9.2 | 274 µs | 87.2 µs | 3.14 |
| [`ogg`](../pkgs/ogg) `write` | 200 packets, 120 KiB | `ogg` 0.9.2 | 277 µs | 84.0 µs | 3.30 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `build` | Append 5,000 values under 1,000 keys | `ordered-multimap` 0.7.3 | 165 µs | 59.9 µs | 2.75 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `read` | All values of 1,000 keys, then of the whole map | `ordered-multimap` 0.7.3 | 50.2 µs | 34.4 µs | 1.46 |
| [`ordered_multimap`](../pkgs/ordered_multimap) `remove` | Build, then remove 500 keys | `ordered-multimap` 0.7.3 | 203 µs | 92.4 µs | 2.20 |
| [`otp`](../pkgs/otp) `totp` | 500 codes with SHA-1 | `totp-rs` 6.0.0 | 106 µs | 81.7 µs | 1.30 |
| [`permutation`](../pkgs/permutation) `apply` | Move 5,000 numbers to an order and back | `permutation` 0.4.1 | 32.3 µs | 24.9 µs | 1.30 |
| [`permutation`](../pkgs/permutation) `sort` | The order that sorts 5,000 numbers | `permutation` 0.4.1 | 55.0 µs | 45.5 µs | 1.21 |
| [`persistent`](../pkgs/persistent) `hash_get` | Look up 10,000 keys in a hash map of 10,000 | `imbl` 7.1.0 | 132 µs | 78.0 µs | 1.69 |
| [`persistent`](../pkgs/persistent) `hash_insert` | Put 10,000 keys into a hash map | `imbl` 7.1.0 | 446 µs | 429 µs | 1.04 |
| [`persistent`](../pkgs/persistent) `hash_remove` | Take 10,000 keys out of a hash map | `imbl` 7.1.0 | 495 µs | 448 µs | 1.11 |
| [`persistent`](../pkgs/persistent) `hash_union` | Put two hash maps of 10,000 together | `imbl` 7.1.0 | 1.19 ms | 1.11 ms | 1.07 |
| [`persistent`](../pkgs/persistent) `hash_versions` | Change a hash map of 10,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 1.12 ms | 514 µs | 2.17 |
| [`persistent`](../pkgs/persistent) `hash_walk` | Visit 10,000 keys of a hash map | `imbl` 7.1.0 | 48.0 µs | 11.7 µs | 4.12 |
| [`persistent`](../pkgs/persistent) `hash_words` | Count 20,000 words in a hash map | `imbl` 7.1.0 | 1.15 ms | 535 µs | 2.15 |
| [`persistent`](../pkgs/persistent) `list_edit` | Put 1,000 numbers into a list of 20,000 and take 1,000 out | `imbl` 7.1.0 | 27.1 ms | 245 µs | 110.86 |
| [`persistent`](../pkgs/persistent) `list_get` | Read 10,000 places in a list of 100,000 | `imbl` 7.1.0 | 133 µs | 132 µs | 1.01 |
| [`persistent`](../pkgs/persistent) `list_join` | Cut a list of 20,000 in two and join it the other way round, 200 times | `imbl` 7.1.0 | 2.54 ms | 159 µs | 15.94 |
| [`persistent`](../pkgs/persistent) `list_push` | Add 20,000 numbers to a list, and take them out in front | `imbl` 7.1.0 | 439 µs | 205 µs | 2.14 |
| [`persistent`](../pkgs/persistent) `list_versions` | Change a list of 20,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 1.51 ms | 292 µs | 5.16 |
| [`persistent`](../pkgs/persistent) `sorted_diff` | Find 20 changes between two versions of a sorted map of 10,000 | `imbl` 7.1.0 | 1.10 µs | 1.56 µs | 0.71 |
| [`persistent`](../pkgs/persistent) `sorted_get` | Look up 10,000 keys in a sorted map of 10,000 | `imbl` 7.1.0 | 355 µs | 419 µs | 0.85 |
| [`persistent`](../pkgs/persistent) `sorted_insert` | Put 10,000 keys into a sorted map | `imbl` 7.1.0 | 787 µs | 817 µs | 0.96 |
| [`persistent`](../pkgs/persistent) `sorted_remove` | Take 10,000 keys out of a sorted map | `imbl` 7.1.0 | 962 µs | 1.02 ms | 0.94 |
| [`persistent`](../pkgs/persistent) `sorted_union` | Put two sorted maps of 10,000 together | `imbl` 7.1.0 | 1.67 ms | 956 µs | 1.75 |
| [`persistent`](../pkgs/persistent) `sorted_versions` | Change a sorted map of 10,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 688 µs | 580 µs | 1.19 |
| [`persistent`](../pkgs/persistent) `sorted_walk` | Visit 10,000 keys in order | `imbl` 7.1.0 | 21.9 µs | 14.8 µs | 1.48 |
| [`plist`](../pkgs/plist) `parse_binary` | 300 records | `plist` 1.11.0 | 516 µs | 418 µs | 1.23 |
| [`plist`](../pkgs/plist) `parse_xml` | 300 records | `plist` 1.11.0 | 1.19 ms | 1.27 ms | 0.94 |
| [`plist`](../pkgs/plist) `write_binary` | 300 records | `plist` 1.11.0 | 311 µs | 239 µs | 1.30 |
| [`pretty`](../pkgs/pretty) `render` | Nested calls, 100 columns | `pretty` 0.12.5 | 3.42 ms | 3.44 ms | 0.99 |
| [`pretty_hex`](../pkgs/pretty_hex) `dump` | 16 KiB | `pretty-hex` 0.5.2 | 383 µs | 252 µs | 1.52 |
| [`primes`](../pkgs/primes) `is_prime` | 1,000 odd numbers of 56 bits | `primal-check` 0.3.4 | 540 µs | 152 µs | 3.55 |
| [`priority_queue`](../pkgs/priority_queue) `push_pop` | Push 5,000 items, raise each, pop them all | `priority-queue` 2.7.0 | 784 µs | 720 µs | 1.09 |
| [`public_suffix`](../pkgs/public_suffix) `domain` | 1,000 names | `publicsuffix` 2.3.0 | 53.9 µs | 41.9 µs | 1.29 |
| [`public_suffix`](../pkgs/public_suffix) `parse` | 1,700 rules | `publicsuffix` 2.3.0 | 545 µs | 267 µs | 2.04 |
| [`quoted_printable`](../pkgs/quoted_printable) `decode` | 64 KiB of UTF-8 text, encoded | `quoted_printable` 0.5.2 | 352 µs | 205 µs | 1.71 |
| [`quoted_printable`](../pkgs/quoted_printable) `encode` | 64 KiB of UTF-8 text | `quoted_printable` 0.5.2 | 356 µs | 258 µs | 1.38 |
| [`rangemap`](../pkgs/rangemap) `insert` | Insert 2,000 ranges, look up 2,000 keys | `rangemap` 1.10.0 | 608 µs | 581 µs | 1.05 |
| [`ranked_set`](../pkgs/ranked_set) `insert` | Insert 5,000 items, find each by value and by position | `skiplist` 2.0.1 | 2.21 ms | 848 µs | 2.60 |
| [`resolv_conf`](../pkgs/resolv_conf) `parse` | One file of 12 lines | `resolv-conf` 0.7.6 | 830 ns | 596 ns | 1.39 |
| [`ripemd`](../pkgs/ripemd) `hash` | RIPEMD-160 of 64 KiB | `ripemd` 0.2.0 | 203 µs | 154 µs | 1.32 |
| [`rlp`](../pkgs/rlp) `decode` | 500 lists of 9 values | `rlp` 0.6.1 | 263 µs | 185 µs | 1.42 |
| [`rlp`](../pkgs/rlp) `encode` | 500 lists of 9 values | `rlp` 0.6.1 | 79.1 µs | 41.5 µs | 1.91 |
| [`rng`](../pkgs/rng) `pcg64` | 10,000 numbers | `rand_pcg` 0.10.3 | 13.7 µs | 13.6 µs | 1.01 |
| [`rng`](../pkgs/rng) `xoshiro256` | 10,000 numbers | `rand_xoshiro` 0.8.2 | 10.3 µs | 10.3 µs | 1.00 |
| [`robust`](../pkgs/robust) `orient2d` | 10,000 triangles, half of them almost flat | `robust` 1.2.0 | 105 µs | 57.8 µs | 1.82 |
| [`roff`](../pkgs/roff) `render` | 2,000 pieces of text | `roff` 1.1.1 | 263 µs | 49.9 µs | 5.28 |
| [`ron`](../pkgs/ron) `parse` | 300 records | `ron` 0.12.3 | 1.00 ms | 291 µs | 3.44 |
| [`ron`](../pkgs/ron) `print` | 300 records | `ron` 0.12.3 | 382 µs | 226 µs | 1.69 |
| [`rope`](../pkgs/rope) `edit` | 1,000 insertions and removals in 64 KiB | `ropey` 1.6.1 | 166 µs | 131 µs | 1.27 |
| [`rope`](../pkgs/rope) `lines` | Read 500 lines and their positions in 64 KiB | `ropey` 1.6.1 | 173 µs | 161 µs | 1.07 |
| [`rtree`](../pkgs/rtree) `bulk` | Build a tree of 5,000 points | `rstar` 0.14.0 | 499 µs | 426 µs | 1.17 |
| [`rtree`](../pkgs/rtree) `insert` | Insert 1,000 points one by one | `rstar` 0.14.0 | 501 µs | 217 µs | 2.30 |
| [`rtree`](../pkgs/rtree) `search` | 200 rectangles and 200 nearest points among 5,000 | `rstar` 0.14.0 | 235 µs | 172 µs | 1.37 |
| [`salsa20`](../pkgs/salsa20) `secretbox` | XSalsa20-Poly1305 of 64 KiB | `crypto_secretbox` 0.1.1 | 99.6 µs | 42.1 µs | 2.37 |
| [`salsa20`](../pkgs/salsa20) `stream` | 64 KiB | `salsa20` 0.11.0 | 86.4 µs | 29.9 µs | 2.89 |
| [`scale`](../pkgs/scale) `read` | 1,000 records | `parity-scale-codec` 3.8.0 | 135 µs | 112 µs | 1.21 |
| [`scale`](../pkgs/scale) `write` | 1,000 records | `parity-scale-codec` 3.8.0 | 52.7 µs | 27.6 µs | 1.90 |
| [`seahash`](../pkgs/seahash) `hash` | 64 KiB | `seahash` 4.1.0 | 11.3 µs | 11.5 µs | 0.98 |
| [`security`](../pkgs/security) `level` | 500 names | `unicode-security` 0.1.3 | 93.7 µs | 71.2 µs | 1.32 |
| [`security`](../pkgs/security) `skeleton` | 32 KiB in many scripts | `unicode-security` 0.1.3 | 743 µs | 490 µs | 1.52 |
| [`segment_tree`](../pkgs/segment_tree) `fenwick` | Add to 5,000 of 4,096 numbers, sum a prefix each time | `ac-library-rs` 0.2.0 | 75.8 µs | 76.1 µs | 1.00 |
| [`segment_tree`](../pkgs/segment_tree) `join` | Set 5,000 of 4,096 numbers, ask for the least of a range each time | `ac-library-rs` 0.2.0 | 275 µs | 236 µs | 1.16 |
| [`segment_tree`](../pkgs/segment_tree) `lazy` | 2,000 changes and queries of ranges of 4,096 numbers | `ac-library-rs` 0.2.0 | 663 µs | 799 µs | 0.83 |
| [`segmentation`](../pkgs/segmentation) `sentences` | 64 KiB of text in many scripts | `unicode-segmentation` 1.14.0 | 499 µs | 285 µs | 1.75 |
| [`segmentation`](../pkgs/segmentation) `words` | 64 KiB of text in many scripts | `unicode-segmentation` 1.14.0 | 538 µs | 346 µs | 1.55 |
| [`segmentation`](../pkgs/segmentation) `words_ascii` | 64 KiB of ASCII text | `unicode-segmentation` 1.14.0 | 258 µs | 270 µs | 0.96 |
| [`selectors`](../pkgs/selectors) `select` | Four selectors on a page of 40 KiB | `scraper` 0.27.0 | 74.9 µs | 74.9 µs | 1.00 |
| [`shellexpand`](../pkgs/shellexpand) `expand` | 500 paths | `shellexpand` 3.1.2 | 53.5 µs | 42.3 µs | 1.26 |
| [`shlex`](../pkgs/shlex) `join` | Quote and join 1,000 words | `shlex` 1.3.0 | 78.3 µs | 34.7 µs | 2.26 |
| [`shlex`](../pkgs/shlex) `split` | Split 1,000 quoted words | `shlex` 1.3.0 | 93.5 µs | 55.1 µs | 1.70 |
| [`slug`](../pkgs/slug) `slugify` | Titles in many scripts, 32 KiB in all | `slug` 0.1.6 | 102 µs | 116 µs | 0.88 |
| [`smallvec`](../pkgs/smallvec) `push` | Fill 2,000 lists of 4 numbers without the heap | `smallvec` 1.16.7 | 8.50 µs | 13.7 µs | 0.62 |
| [`smallvec`](../pkgs/smallvec) `spill` | Fill 1,000 lists of 8 numbers, 4 of them without the heap | `smallvec` 1.16.7 | 22.5 µs | 27.7 µs | 0.81 |
| [`smawk`](../pkgs/smawk) `online` | Online column minima of 2,000 columns | `smawk` 0.3.3 | 63.0 µs | 63.8 µs | 0.99 |
| [`sourcemap`](../pkgs/sourcemap) `lookup` | 1,000 places among 3,000 mappings | `sourcemap` 9.3.2 | 44.9 µs | 29.4 µs | 1.53 |
| [`sourcemap`](../pkgs/sourcemap) `parse` | 3,000 mappings | `sourcemap` 9.3.2 | 134 µs | 54.2 µs | 2.48 |
| [`spdx`](../pkgs/spdx) `allows` | Parse and decide 500 expressions | `spdx` 0.13.8 | 172 µs | 121 µs | 1.42 |
| [`stats`](../pkgs/stats) `gamma_p` | 1,000 values | `statrs` 0.19.1 | 87.9 µs | 71.0 µs | 1.24 |
| [`stats`](../pkgs/stats) `normal_cdf` | 2,000 values | `statrs` 0.19.1 | 19.5 µs | 13.6 µs | 1.43 |
| [`stats`](../pkgs/stats) `student_quantile` | 200 values | `statrs` 0.19.1 | 122 µs | 103 µs | 1.19 |
| [`stemmer`](../pkgs/stemmer) `english` | 5,000 words | `rust-stemmers` 1.2.0 | 831 µs | 612 µs | 1.36 |
| [`stringprep`](../pkgs/stringprep) `saslprep` | 1,000 names in many scripts | `stringprep` 0.1.5 | 124 µs | 119 µs | 1.04 |
| [`strsim`](../pkgs/strsim) `damerau` | Damerau-Levenshtein, 200 pairs of names | `strsim` 0.11.1 | 393 µs | 192 µs | 2.05 |
| [`strsim`](../pkgs/strsim) `jaro_winkler` | 200 pairs of names | `strsim` 0.11.1 | 139 µs | 71.2 µs | 1.95 |
| [`strsim`](../pkgs/strsim) `levenshtein` | 200 pairs of names | `strsim` 0.11.1 | 127 µs | 72.8 µs | 1.75 |
| [`structured_fields`](../pkgs/structured_fields) `dictionary` | 500 headers | `sfv` 0.17.0 | 616 µs | 401 µs | 1.54 |
| [`succinct`](../pkgs/succinct) `elias_fano` | Pack 10,000 rising numbers, read them, find 5,000 others | `sucds` 0.11.0 | 825 µs | 293 µs | 2.81 |
| [`succinct`](../pkgs/succinct) `rank_select` | 10,000 ranks and selects in 256 K bits | `sucds` 0.11.0 | 168 µs | 122 µs | 1.38 |
| [`succinct`](../pkgs/succinct) `wavelet` | Ranks, selects and medians in 10,000 numbers | `sucds` 0.11.0 | 774 µs | 810 µs | 0.96 |
| [`suffix_array`](../pkgs/suffix_array) `sort` | Sort the suffixes of a text of 100 KB | `divsufsort` 2.0.0 | 3.39 ms | 2.39 ms | 1.42 |
| [`terminfo`](../pkgs/terminfo) `expand` | Move the cursor 200 times, set 200 colours | `terminfo` 0.9.0 | 108 µs | 42.1 µs | 2.56 |
| [`terminfo`](../pkgs/terminfo) `parse` | One entry with 133 strings | `terminfo` 0.9.0 | 21.3 µs | 7.57 µs | 2.82 |
| [`textwrap`](../pkgs/textwrap) `first_fit` | 64 KiB of English to 72 columns | `textwrap` 0.16.4 | 784 µs | 456 µs | 1.72 |
| [`textwrap`](../pkgs/textwrap) `optimal_fit` | 64 KiB of English to 72 columns | `textwrap` 0.16.4 | 2.18 ms | 1.22 ms | 1.79 |
| [`tiff`](../pkgs/tiff) `read` | 200 x 200 pixels in RGB, LZW | `tiff` 0.11.3 | 666 µs | 481 µs | 1.39 |
| [`tinytemplate`](../pkgs/tinytemplate) `render` | A table of 200 rows | `tinytemplate` 1.2.1 | 66.4 µs | 56.5 µs | 1.17 |
| [`tree`](../pkgs/tree) `show` | 1,000 nodes | `termtree` 1.0.0 | 34.6 µs | 20.7 µs | 1.67 |
| [`truncate`](../pkgs/truncate) `end` | 1,000 names to 12 columns | `unicode-truncate` 2.0.1 | 63.2 µs | 58.7 µs | 1.08 |
| [`ttf`](../pkgs/ttf) `outline` | Outlines of 200 characters | `ttf-parser` 0.25.1 | 78.1 µs | 79.3 µs | 0.98 |
| [`twofish`](../pkgs/twofish) `cbc` | Twofish-256-CBC of 64 KiB | `twofish` 0.8.0 | 23.8 ms | 362 µs | 65.94 |
| [`ucd`](../pkgs/ucd) `identifiers` | Which characters of 64 KiB can start or continue a name | `unicode-ident` 1.0.27 | 114 µs | 184 µs | 0.62 |
| [`ucd`](../pkgs/ucd) `script` | The script of each character in 64 KiB | `unicode-script` 0.5.9 | 758 µs | 191 µs | 3.98 |
| [`ulid`](../pkgs/ulid) `format` | 1,000 identifiers | `ulid` 3.0.0 | 29.3 µs | 21.8 µs | 1.35 |
| [`ulid`](../pkgs/ulid) `parse` | 1,000 identifiers | `ulid` 3.0.0 | 10.0 µs | 9.13 µs | 1.10 |
| [`unescaper`](../pkgs/unescaper) `unescape` | 64 KiB with an escape in most sentences | `unescaper` 0.2.0 | 280 µs | 44.2 µs | 6.32 |
| [`union_find`](../pkgs/union_find) `union` | 10,000 unions of 10,000 keys, then find each | `ena` 0.14.4 | 261 µs | 228 µs | 1.14 |
| [`unit_prefix`](../pkgs/unit_prefix) `decimal` | 10,000 numbers | `unit-prefix` 0.5.2 | 67.3 µs | 63.6 µs | 1.06 |
| [`version`](../pkgs/version) `compare` | 1,000 pairs | `version-compare` 0.2.2 | 104 µs | 26.5 µs | 3.91 |
| [`wildmatch`](../pkgs/wildmatch) `matches` | Two patterns against 1,000 names | `wildmatch` 2.7.0 | 96.6 µs | 89.0 µs | 1.09 |
| [`winnow`](../pkgs/winnow) `sum` | Evaluate 16 KiB of nested sums | `winnow` 1.0.5 | 64.9 µs | 65.1 µs | 1.00 |
| [`y4m`](../pkgs/y4m) `copy` | Read and write 20 frames of 160 x 120 | `y4m` 0.8.0 | 49.2 µs | 35.5 µs | 1.38 |
| [`z85`](../pkgs/z85) `decode` | 80 KiB of text | `z85` 3.0.7 | 48.7 µs | 36.1 µs | 1.35 |
| [`z85`](../pkgs/z85) `encode` | 64 KiB | `z85` 3.0.7 | 64.0 µs | 66.1 µs | 0.97 |
| [`zerotrie`](../pkgs/zerotrie) `build` | Build a trie of 4,000 paths | `zerotrie` 0.2.5 | 2.62 ms | 1.20 ms | 2.19 |
| [`zerotrie`](../pkgs/zerotrie) `get` | Look up 4,000 paths | `zerotrie` 0.2.5 | 520 µs | 469 µs | 1.11 |
| [`zopfli`](../pkgs/zopfli) `deflate` | 8 KiB of text, 5 iterations | `zopfli` 0.8.4 | 16.7 ms | 16.4 ms | 1.01 |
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
