# Packages

Every folder here is a package of its own. Its README says how to add it to a project, how to use it, and how it differs from the original. [The README of the repository](../README.md) groups the packages by field.

This page shows how fast they are next to the Rust crates they come from.

- [Ports of Rust crates](#ports-of-rust-crates)
  - [Slower than the crate](#slower-than-the-crate)
  - [All ports](#all-ports)
- [Other packages compared with Rust](#other-packages-compared-with-rust)
- [Packages not compared with Rust](#packages-not-compared-with-rust)

## Ports of Rust crates

The speed of the crate is 1: **above 1 the port is faster, below 1 it is slower**. The port and the crate got the same input, and gave the same output. The speed of a package is the median of its scenes. The crates named here are those that were measured; some packages cover more, which [the list by rank](../CRATES.md#ported-crates) shows. [How it was measured](../bench/CRATES.md), with the times, the machine and [why some are slower](../bench/CRATES.md#why-some-are-still-slower).

<!-- results -->
270 scenes from 154 packages. The port is more than 1.1 times as fast in 172, about the same in 62, and slower in 36, of which 5 are more than 5 times slower. The median ratio is 1.32.

### Slower than the crate

The scenes in which the port takes more than 1.1 times as long, the slowest first.

| Package and scene | What is measured | Crate | Speed |
| --- | --- | --- | ---: |
| [`cipher`](cipher#speed) `cbc_decrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 0.09 |
| [`gcm_siv`](gcm_siv#speed) `seal` | AES-256-GCM-SIV of 64 KiB | `aes-gcm-siv` 0.12.1 | 0.13 |
| [`aes`](aes#speed) `ctr` | AES-128-CTR of 64 KiB | `aes` 0.9.4 | 0.14 |
| [`cipher`](cipher#speed) `cbc_encrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 0.16 |
| [`cipher`](cipher#speed) `cmac` | AES-128-CMAC of 64 KiB | `cmac` 0.8.0 | 0.16 |
| [`cipher`](cipher#speed) `ccm` | AES-128-CCM of 64 KiB | `ccm` 0.6.1 | 0.21 |
| [`cipher`](cipher#speed) `key_wrap` | Wrap 200 keys of 32 bytes | `aes-kw` 0.3.1 | 0.24 |
| [`grid`](grid#speed) `turn` | Turn a grid of 100 by 80 and flip it | `grid` 0.18.0 | 0.48 |
| [`litemap`](litemap#speed) `insert` | Insert 1,000 pairs one by one | `litemap` 0.8.3 | 0.49 |
| [`json_schema`](json_schema#speed) `accepts` | 300 records | `jsonschema` 0.46.10 | 0.58 |
| [`smallvec`](smallvec#speed) `push` | Fill 2,000 lists of 4 numbers without the heap | `smallvec` 1.16.7 | 0.61 |
| [`ucd`](ucd#speed) `identifiers` | Which characters of 64 KiB can start or continue a name | `unicode-ident` 1.0.27 | 0.62 |
| [`borsh`](borsh#speed) `write` | 1,000 records | `borsh` 1.9.0 | 0.66 |
| [`arraydeque`](arraydeque#speed) `queue` | 10,000 pushes and pops at both ends | `arraydeque` 0.5.1 | 0.67 |
| [`persistent`](persistent#speed) `sorted_diff` | Find 20 changes between two versions of a sorted map of 10,000 | `imbl` 7.1.0 | 0.71 |
| [`fst`](fst#speed) `get` | Look up 4,000 paths | `fst` 0.4.7 | 0.72 |
| [`segment_tree`](segment_tree#speed) `fenwick` | Add to 5,000 of 4,096 numbers, sum a prefix each time | `ac-library-rs` 0.2.0 | 0.75 |
| [`interval_tree`](interval_tree#speed) `query` | 2,000 queries of 5,000 intervals | `sif-itree` 0.4.1 | 0.76 |
| [`fst`](fst#speed) `fuzzy` | Find 5 words within 2 changes among 4,000 paths | `fst` 0.4.7 | 0.77 |
| [`litemap`](litemap#speed) `build` | Collect 5,000 pairs in any order | `litemap` 0.8.3 | 0.77 |
| [`ego_tree`](ego_tree#speed) `build` | Append 5,000 nodes to parents all over the tree | `ego-tree` 0.11.1 | 0.78 |
| [`interval_tree`](interval_tree#speed) `build` | Build a tree of 5,000 intervals | `sif-itree` 0.4.1 | 0.78 |
| [`litemap`](litemap#speed) `get` | Look up 5,000 keys in a map of 5,000 | `litemap` 0.8.3 | 0.80 |
| [`plist`](plist#speed) `parse_xml` | 300 records | `plist` 1.11.0 | 0.80 |
| [`fuse_filter`](fuse_filter#speed) `build` | Build a filter of 50,000 numbers | `xorf` 0.13.0 | 0.81 |
| [`persistent`](persistent#speed) `sorted_get` | Look up 10,000 keys in a sorted map of 10,000 | `imbl` 7.1.0 | 0.82 |
| [`bincode`](bincode#speed) `write` | 1,000 records in the standard format of version 2 | `bincode` 2.0.1 | 0.83 |
| [`pretty`](pretty#speed) `render` | Nested calls, 100 columns | `pretty` 0.12.5 | 0.83 |
| [`segment_tree`](segment_tree#speed) `lazy` | 2,000 changes and queries of ranges of 4,096 numbers | `ac-library-rs` 0.2.0 | 0.83 |
| [`complex`](complex#speed) `exp` | exp and ln of 1,000 numbers | `num-complex` 0.4.6 | 0.85 |
| [`grid`](grid#speed) `insert` | Insert 20 columns and 20 rows, take 20 away | `grid` 0.18.0 | 0.86 |
| [`persistent`](persistent#speed) `hash_union` | Put two hash maps of 10,000 together | `imbl` 7.1.0 | 0.87 |
| [`aho_corasick`](aho_corasick#speed) `find` | Find 500 words in 100 KB of English | `daachorse` 5.1.0 | 0.88 |
| [`succinct`](succinct#speed) `wavelet` | Ranks, selects and medians in 10,000 numbers | `sucds` 0.11.0 | 0.88 |
| [`smallvec`](smallvec#speed) `spill` | Fill 1,000 lists of 8 numbers, 4 of them without the heap | `smallvec` 1.16.7 | 0.89 |
| [`interner`](interner#speed) `intern` | 10,000 words, 1,000 of them different | `string-interner` 0.20.0 | 0.90 |

### All ports

| Package | Crate | Speed | Each scene | What it does |
| --- | --- | ---: | --- | --- |
| [`aes`](aes#speed) | `aes` 0.9.4 | 0.14 | `ctr` 0.14 | The AES-128, 192 and 256 block ciphers |
| [`aho_corasick`](aho_corasick#speed) | `daachorse` 5.1.0 | 1.03 | `build` 1.15, `chars` 0.91, `find` 0.88, `rare` 1.27 | Finds many words in a text in one pass |
| [`approx`](approx#speed) | `approx` 0.5.1 | 1.19 | `near` 1.19 | Whether two floating point numbers are about equal |
| [`arraydeque`](arraydeque#speed) | `arraydeque` 0.5.1 | 0.67 | `queue` 0.67 | A queue with a fixed capacity and two ends |
| [`atlas`](atlas#speed) | `etagere` 0.3.1 | 1.29 | `allocate` 1.29 | Allocates small rectangles inside a large area, in shelves |
| [`bech32`](bech32#speed) | `bech32` 0.12.0 | 2.10 | `decode` 1.97, `encode` 2.23 | Bech32, Bech32m and segwit addresses |
| [`bidi`](bidi#speed) | `unicode-bidi` 0.3.18 | 1.75 | `levels` 1.75 | Reorders lines that mix in text written from right to left |
| [`bimap`](bimap#speed) | `bimap` 0.6.3 | 8.64 | `insert` 8.64 | A one-to-one table that can be looked up by the value on either side |
| [`bincode`](bincode#speed) | `postcard` 1.2.0, `bincode` 2.0.1 | 1.40 | `postcard` 1.75, `read` 1.40, `write` 0.83 | The binary data that Rust programs write with serde |
| [`bip39`](bip39#speed) | `bip39` 3.0.0 | 2.87 | `encode` 4.68, `seed` 1.06 | Turns random numbers into a list of English words |
| [`bit_packing`](bit_packing#speed) | `bitpacking` 0.9.3 | 1.07 | `pack` 1.06, `unpack` 1.09 | Lists of small or rising numbers in as few bits as they need |
| [`bit_vec`](bit_vec#speed) | `bit-vec` 0.8.0 | 1.25 | `logic` 1.25, `push` 1.83, `read` 1.06 | A growing list of bits, with logic on whole lists |
| [`blowfish`](blowfish#speed) | `bcrypt` 0.19.3, `blowfish` 0.10.0 | 1.00 | `bcrypt` 0.99, `cbc` 1.00 | Blowfish. Password hashes |
| [`bm25`](bm25#speed) | `bm25` 2.3.2 | 2.87 | `search` 2.87 | Ranks documents by how well they match the words of a query (Okapi BM25) |
| [`borsh`](borsh#speed) | `borsh` 1.9.0 | 1.64 | `read` 2.62, `write` 0.66 | The Borsh of NEAR and Solana |
| [`bs58`](bs58#speed) | `bs58` 0.5.1 | 2.48 | `decode` 3.38, `encode` 1.58 | Base58, and Base58Check with its checksum |
| [`bson`](bson#speed) | `bson` 3.1.0 | 2.09 | `decode` 3.02, `encode` 1.16 | The documents of MongoDB |
| [`bzip2`](bzip2#speed) | `bzip2` 0.6.1 | 1.23 | `compress` 1.32, `decompress` 1.14 | Compresses and decompresses bzip2 |
| [`caseless`](caseless#speed) | `caseless` 0.2.2 | 1.22 | `compatibility` 1.24, `fold` 1.20 | Compares while ignoring case, as Unicode defines it |
| [`cassowary`](cassowary#speed) | `cassowary` 0.3.0 | 2.58 | `layout` 2.58 | Solves linear constraints of different strengths |
| [`cesu8`](cesu8#speed) | `cesu8` 1.1.0 | 3.34 | `decode` 4.88, `encode` 1.80 | CESU-8, and the modified UTF-8 that Java class files and JNI use |
| [`cfb`](cfb#speed) | `cfb` 0.17.0 | 1.63 | `read` 1.63 | Reads and writes compound files (the container of DOC, XLS, MSG and MSI) |
| [`cipher`](cipher#speed) | `cbc` 0.2.1, `ccm` 0.6.1, `cmac` 0.8.0, `aes-kw` 0.3.1 | 0.16 | `cbc_decrypt` 0.09, `cbc_encrypt` 0.16, `ccm` 0.21, `cmac` 0.16, `key_wrap` 0.24 | Modes for block ciphers. CCM, which also authenticates. Authentication codes made with a block cipher. Wraps one key with another (RFC 3394 and 5649) |
| [`cityhash`](cityhash#speed) | `cityhash-rs` 1.0.1 | 1.03 | `128` 1.03 | The 128-bit version of CityHash |
| [`cobs`](cobs#speed) | `cobs` 0.5.1 | 2.58 | `decode` 2.08, `encode` 3.07 | Turns bytes into bytes without zeros |
| [`color_quant`](color_quant#speed) | `color_quant` 1.1.0 | 1.31 | `learn` 1.31 | Reduces the colours of an image to 256 or fewer (NeuQuant) |
| [`complex`](complex#speed) | `num-complex` 0.4.6 | 0.92 | `arithmetic` 0.98, `exp` 0.85 | Complex numbers |
| [`crc`](crc#speed) | `crc` 3.4.0 | 4.25 | `16` 4.40, `32` 4.09 | CRCs from 3 to 64 bits wide |
| [`css`](css#speed) | `cssparser` 0.37.0 | 1.04 | `parse` 0.94, `tokenize` 1.13 | The tokens of CSS, its rules and declarations, and `2n+1` |
| [`cvss`](cvss#speed) | `cvss` 3.0.0 | 3.01 | `score` 3.01 | Reads the notation of CVSS 2.0, 3.0, 3.1 and 4.0, the severity of vulnerabilities, and computes the score |
| [`data_url`](data_url#speed) | `data-url` 0.3.2 | 6.94 | `parse` 6.94 | Reads `data:` URLs by the same rules as browsers (WHATWG) |
| [`ddsketch`](ddsketch#speed) | `sketches-ddsketch` 0.4.2 | 1.05 | `add` 1.05 | Estimates quantiles in little memory |
| [`demangle`](demangle#speed) | `rustc-demangle` 0.1.28 | 1.30 | `demangle` 1.30 | Turns Rust symbol names back into readable form |
| [`des`](des#speed) | `des` 0.9.0 | 1.32 | `triple_cbc` 1.32 | DES and 3DES |
| [`deunicode`](deunicode#speed) | `deunicode` 1.6.2 | 1.47 | `ascii` 1.47 | Turns any character into ASCII that reads much the same |
| [`diagnostic`](diagnostic#speed) | `annotate-snippets` 0.12.18 | 1.00 | `render` 1.00 | Error reports that point at places in the source text |
| [`distr`](distr#speed) | `rand_distr` 0.6.0 | 0.96 | `gamma` 0.92, `normal` 0.99 | Normal, gamma, Poisson and other distributions, and weighted choice |
| [`double_array`](double_array#speed) | `yada` 0.7.0 | 1.65 | `build` 8.76, `get` 1.02, `prefixes` 1.65 | Finds every key at the start of a text, for the dictionaries of tokenisers |
| [`ego_tree`](ego_tree#speed) | `ego-tree` 0.11.1 | 0.95 | `build` 0.78, `move` 0.95, `walk` 1.09 | A tree whose nodes are named by number, and moved in constant time |
| [`email`](email#speed) | `email_address` 0.2.10 | 3.36 | `parse` 3.36 | Validates email addresses and splits them into parts |
| [`encoding`](encoding#speed) | `encoding_rs` 0.8.44 | 1.37 | `latin_decode` 1.07, `sjis_decode` 1.37, `sjis_encode` 4.23 | Reads and writes the 39 character encodings of the WHATWG standard |
| [`fax`](fax#speed) | `fax` 0.2.7 | 2.36 | `decode` 2.50, `encode` 2.21 | Reads and writes the black and white images of fax machines (CCITT Group 3 and Group 4) |
| [`fst`](fst#speed) | `fst` 0.4.7 | 1.20 | `build` 2.50, `fuzzy` 0.77, `get` 0.72, `stream` 1.20, `union` 1.26 | Sorted sets and maps in a few bytes, searched by range, by prefix and for near matches |
| [`fuse_filter`](fuse_filter#speed) | `xorf` 0.13.0 | 0.91 | `build` 0.81, `contains` 1.00 | A set that is smaller and quicker than a Bloom filter, and is wrong as seldom |
| [`gcm_siv`](gcm_siv#speed) | `aes-gcm-siv` 0.12.1 | 0.13 | `seal` 0.13 | Authenticated encryption that holds up better when a nonce is reused (RFC 8452) |
| [`graphql`](graphql#speed) | `graphql-parser` 0.4.1 | 1.93 | `parse` 2.90, `print` 0.97 | Reads and writes GraphQL queries and schemas |
| [`grid`](grid#speed) | `grid` 0.18.0 | 0.67 | `insert` 0.86, `turn` 0.48 | A two-dimensional grid that grows by rows and columns, and turns |
| [`half`](half#speed) | `half` 2.7.1 | 0.99 | `from_f32` 0.98, `to_f32` 0.99 | 16-bit floating point numbers (IEEE 754 binary16 and bfloat16) |
| [`handlebars`](handlebars#speed) | `handlebars` 6.4.4 | 2.45 | `render` 2.45 | Handlebars templates |
| [`hashbag`](hashbag#speed) | `hashbag` 0.1.13 | 2.11 | `count` 2.05, `difference` 2.17 | A set that counts how often each item is in it |
| [`hdr`](hdr#speed) | `hdrhistogram` 7.6.0 | 0.99 | `encode` 0.96, `record` 1.01 | A histogram that counts values over a wide range with a fixed number of significant digits |
| [`heck`](heck#speed) | `heck` 0.5.0 | 3.42 | `camel` 3.61, `snake` 3.22 | Changes the case style of names |
| [`html_parser`](html_parser#speed) | `html5ever` 0.39.0 | 2.11 | `parse` 2.11 | Parses HTML into a tree by the same rules as browsers, and writes it back out |
| [`http_auth`](http_auth#speed) | `http-auth` 0.1.10 | 2.48 | `parse` 2.48 | Reads `WWW-Authenticate` and makes the answers for Basic and Digest (MD5, SHA-256, `-sess`, `auth-int`, `userhash`) |
| [`http_range`](http_range#speed) | `http-range-header` 0.4.2 | 1.04 | `parse` 1.04 | Reads the `Range` header and turns it into ranges for the size of the file |
| [`humantime`](humantime#speed) | `humantime` 2.4.0 | 1.22 | `format` 1.32, `parse` 1.11 | Reads and writes durations such as `1h 30m` |
| [`inflector`](inflector#speed) | `Inflector` 0.11.4 | 2.26 | `plural` 2.48, `table_case` 2.04 | English plurals, singulars and ordinals, and the names of tables, classes and foreign keys |
| [`ini`](ini#speed) | `rust-ini` 0.21.3 | 2.31 | `parse` 2.31 | INI files |
| [`interner`](interner#speed) | `string-interner` 0.20.0 | 0.90 | `intern` 0.90 | Gives equal strings the same small number |
| [`interval_tree`](interval_tree#speed) | `sif-itree` 0.4.1 | 0.77 | `build` 0.78, `query` 0.76 | Finds which of many intervals overlap a point or a range |
| [`iri`](iri#speed) | `iri-string` 0.7.16 | 1.00 | `parse` 1.00 | Reads the URIs of RFC 3986 and the IRIs of RFC 3987, resolves relative references and normalizes |
| [`iso8601`](iso8601#speed) | `ixdtf` 0.6.7 | 0.94 | `parse` 0.94 | Reads date-times with the annotations of RFC 9557 (time zone, calendar). Reads ISO 8601 dates (calendar, week and ordinal), times and durations |
| [`itertools`](itertools#speed) | `itertools` 0.14.0 | 2.04 | `combinations` 2.35, `kmerge` 0.91, `unique` 2.04 | Adjacent items, combinations, permutations and handling of duplicates |
| [`js_number`](js_number#speed) | `ryu-js` 1.0.4 | 1.72 | `format` 1.72 | Writes numbers the way JavaScript does |
| [`json5`](json5#speed) | `json5` 1.3.8 | 2.21 | `parse` 1.26, `print` 3.17 | JSON for writing by hand |
| [`json_canonical`](json_canonical#speed) | `serde_json_canonicalizer` 0.4.1 | 4.39 | `print` 4.39 | The canonical form of RFC 8785 |
| [`json_comments`](json_comments#speed) | `json-strip-comments` 3.1.3 | 2.56 | `strip` 2.56 | Blanks out comments and trailing commas in the JSON of configuration files |
| [`json_patch`](json_patch#speed) | `json-patch` 4.2.0 | 1.24 | `apply` 1.33, `merge` 1.15 | Makes and applies JSON patches (RFC 6902, and Merge Patch, RFC 7396). Points at places inside JSON in the form `/a/0/b` (RFC 6901) |
| [`json_schema`](json_schema#speed) | `jsonschema` 0.46.10 | 0.58 | `accepts` 0.58 | Checks a JSON value against the rules of a JSON Schema (draft 2020-12) and returns where rules are broken |
| [`jsonpath`](jsonpath#speed) | `jsonpath-rust` 1.0.13 | 6.24 | `query` 6.24 | Picks values, or where they are, out of JSON with JSONPath (RFC 9535) |
| [`lab`](lab#speed) | `deltae` 0.3.2 | 1.08 | `ciede2000` 1.08 | How different two colours look (CIEDE2000, CIE94, CMC and CIE76), and conversion between L\*a\*b\*, LCh and XYZ |
| [`langid`](langid#speed) | `unic-langid` 0.9.6 | 1.02 | `parse` 1.02 | Reads language tags such as `zh-Hant-TW` (BCP 47), writes them in canonical form, matches them, and fills in the missing parts (CLDR 44) |
| [`linebreak`](linebreak#speed) | `icu_segmenter` 2.4.0 | 1.78 | `find` 1.78 | Where a line may be broken (UAX #14) |
| [`linked_list`](linked_list#speed) | `dlv-list` 0.6.0 | 1.03 | `move` 1.03 | A doubly linked list with handles that stay valid |
| [`linkify`](linkify#speed) | `linkify` 0.12.0 | 1.43 | `links` 1.43 | The ranges of URLs and email addresses in text |
| [`litemap`](litemap#speed) | `litemap` 0.8.3 | 0.77 | `build` 0.77, `get` 0.80, `insert` 0.49 | A map kept as one sorted `Vec` |
| [`lzw`](lzw#speed) | `weezl` 0.1.12 | 1.88 | `decode` 1.97, `encode` 1.79 | The LZW compression of GIF and TIFF |
| [`mail`](mail#speed) | `mailparse` 0.19.0 | 1.15 | `parse` 1.15 | Reads the headers, MIME tree, bodies, dates and address lists of emails |
| [`mail_word`](mail_word#speed) | `email-encoding` 0.4.4 | 1.23 | `encode` 1.23 | Puts Japanese and other non-ASCII text into email headers (RFC 2047) |
| [`maxminddb`](maxminddb#speed) | `maxminddb` 0.34.1 | 0.98 | `lookup` 0.98 | Looks up the country or organization of an IP address in `.mmdb` files such as GeoLite2 |
| [`min_max_heap`](min_max_heap#speed) | `min-max-heap` 1.3.0 | 1.39 | `build` 1.14, `push_pop` 1.64 | A priority queue that gives both the smallest and the largest |
| [`multibase`](multibase#speed) | `multibase` 0.9.3, `base62` 2.3.0, `unsigned-varint` 0.8.0 | 1.83 | `base32` 1.52, `base32_decode` 2.13, `base62` 2.45, `varint` 1.50 | Variable-length numbers, 7 bits at a time. Hashes prefixed with their kind and length. Encodings whose first character tells the base. Writes numbers briefly, with letters and digits only |
| [`multipart`](multipart#speed) | `multer` 3.1.0 | 1.59 | `parse` 1.59 | Reads multipart/form-data, which browsers use to send files |
| [`murmur3`](murmur3#speed) | `murmur3` 0.6.1 | 0.98 | `128` 0.98, `32` 0.99 | The 32-bit version of MurmurHash3 and its 128-bit version for x64 |
| [`nanoid`](nanoid#speed) | `nanoid` 0.5.0 | 2.02 | `generate` 2.02 | Short random identifiers that are safe in URLs |
| [`natord`](natord#speed) | `natord` 1.0.9 | 1.92 | `sort` 1.92 | Compares the numbers inside names by value |
| [`ndarray`](ndarray#speed) | `ndarray` 0.17.2 | 1.23 | `dot` 1.02, `fold_axis` 1.44 | Multi-dimensional arrays |
| [`nested_query`](nested_query#speed) | `serde_qs` 1.1.3 | 1.33 | `parse` 1.33 | Converts between nested query strings such as `a[b][]=1` and `std.json.Value` |
| [`normalization`](normalization#speed) | `unicode-normalization` 0.1.26 | 1.71 | `nfc` 1.71, `nfd` 1.31, `nfkc_ascii` 5.65 | NFC, NFD, NFKC and NFKD |
| [`num_format`](num_format#speed) | `num-format` 0.4.4 | 1.07 | `integer` 1.07 | Digit grouping for 542 locales |
| [`ogg`](ogg#speed) | `ogg` 0.9.2 | 3.21 | `read` 3.15, `write` 3.26 | The Ogg container |
| [`ordered_multimap`](ordered_multimap#speed) | `ordered-multimap` 0.7.3 | 2.15 | `build` 2.72, `read` 1.42, `remove` 2.15 | A map with many values for a key that keeps the order of insertion |
| [`otp`](otp#speed) | `totp-rs` 6.0.0 | 1.27 | `totp` 1.27 | The 6-digit codes of authenticator apps (HOTP and TOTP) |
| [`permutation`](permutation#speed) | `permutation` 0.4.1 | 1.32 | `apply` 1.33, `sort` 1.30 | The order that sorts a list, to apply to other lists, undo and combine |
| [`persistent`](persistent#speed) | `imbl` 7.1.0 | 1.49 | `hash_get` 1.77, `hash_insert` 1.06, `hash_remove` 1.10, `hash_union` 0.87, `hash_versions` 2.21, `hash_walk` 4.07, `hash_words` 2.30, `list_edit` 108.60, `list_get` 1.01, `list_join` 15.65, `list_push` 2.16, `list_versions` 6.15, `sorted_diff` 0.71, `sorted_get` 0.82, `sorted_insert` 0.94, `sorted_remove` 0.94, `sorted_union` 1.70, `sorted_versions` 1.08, `sorted_walk` 1.49 | Lists, maps and sets that keep their old versions, and share with them what has not changed |
| [`plist`](plist#speed) | `plist` 1.11.0 | 0.93 | `parse_binary` 0.93, `parse_xml` 0.80, `write_binary` 1.32 | Reads and writes the settings files of Apple (plist), both as XML and in binary form |
| [`pretty`](pretty#speed) | `pretty` 0.12.5 | 0.83 | `render` 0.83 | A pretty printer that chooses where to break lines to fit a width (Wadler's method) |
| [`pretty_hex`](pretty_hex#speed) | `pretty-hex` 0.5.2 | 1.84 | `dump` 1.84 | Shows bytes in hexadecimal with addresses and characters |
| [`primes`](primes#speed) | `primal-check` 0.3.4 | 3.53 | `is_prime` 3.53 | Primality tests for 64-bit integers (never wrong), factorization, and detection of perfect powers |
| [`priority_queue`](priority_queue#speed) | `priority-queue` 2.7.0 | 1.09 | `push_pop` 1.09 | A priority queue whose waiting items can be found by key, given another priority or removed |
| [`public_suffix`](public_suffix#speed) | `publicsuffix` 2.3.0 | 1.64 | `domain` 1.32, `parse` 1.96 | Where the part of a domain that anyone can register under ends |
| [`quoted_printable`](quoted_printable#speed) | `quoted_printable` 0.5.2 | 1.49 | `decode` 1.65, `encode` 1.32 | An encoding for the bodies of emails |
| [`rangemap`](rangemap#speed) | `rangemap` 1.10.0 | 1.05 | `insert` 1.05 | Maps and sets keyed by ranges |
| [`ranked_set`](ranked_set#speed) | `skiplist` 2.0.1 | 2.58 | `insert` 2.58 | A sorted set that also knows positions |
| [`resolv_conf`](resolv_conf#speed) | `resolv-conf` 0.7.6 | 1.21 | `parse` 1.21 | Reads `/etc/resolv.conf`: which name servers to ask, and how |
| [`ripemd`](ripemd#speed) | `ripemd` 0.2.0 | 1.32 | `hash` 1.32 | RIPEMD-160 |
| [`rlp`](rlp#speed) | `rlp` 0.6.1 | 1.67 | `decode` 1.36, `encode` 1.97 | The RLP of Ethereum |
| [`rng`](rng#speed) | `rand_pcg` 0.10.3, `rand_xoshiro` 0.8.2 | 1.01 | `pcg64` 1.02, `xoshiro256` 1.00 | Random numbers that give the same sequence for the same seed |
| [`robust`](robust#speed) | `robust` 1.2.0 | 1.92 | `orient2d` 1.92 | Decides the orientation of points, and whether a point is inside a circle or sphere, without being misled by rounding errors (Shewchuk's predicates) |
| [`roff`](roff#speed) | `roff` 1.1.1 | 5.08 | `render` 5.08 | Builds man pages |
| [`ron`](ron#speed) | `ron` 0.12.3 | 2.48 | `parse` 3.29, `print` 1.67 | Reads and writes RON, the notation for Rust data, as a tree of named values |
| [`rope`](rope#speed) | `ropey` 1.6.1 | 1.17 | `edit` 1.27, `lines` 1.06 | A string suited to editing long documents |
| [`rtree`](rtree#speed) | `rstar` 0.14.0 | 1.38 | `bulk` 1.23, `insert` 2.31, `search` 1.38 | An R*-tree |
| [`salsa20`](salsa20#speed) | `crypto_secretbox` 0.1.1, `salsa20` 0.11.0 | 2.63 | `secretbox` 2.40, `stream` 2.87 | Salsa20, XSalsa20 and the secretbox of NaCl |
| [`scale`](scale#speed) | `parity-scale-codec` 3.8.0 | 1.61 | `read` 1.20, `write` 2.01 | The SCALE of Polkadot |
| [`seahash`](seahash#speed) | `seahash` 4.1.0 | 1.00 | `hash` 1.00 | A fast, non-cryptographic hash |
| [`security`](security#speed) | `unicode-security` 0.1.3 | 1.41 | `level` 1.33, `skeleton` 1.48 | Finds identifiers that cannot be told apart by eye (UTS #39) |
| [`segment_tree`](segment_tree#speed) | `ac-library-rs` 0.2.0 | 0.83 | `fenwick` 0.75, `join` 1.15, `lazy` 0.83 | Sums, minimums and the like over any part of a list that changes |
| [`segmentation`](segmentation#speed) | `unicode-segmentation` 1.14.0 | 1.65 | `sentences` 1.77, `words` 1.65, `words_ascii` 0.99 | Word and sentence boundaries |
| [`selectors`](selectors#speed) | `scraper` 0.27.0 | 0.99 | `select` 0.99 | Finds nodes in a tree with CSS selectors |
| [`shellexpand`](shellexpand#speed) | `shellexpand` 3.1.2 | 1.16 | `expand` 1.16 | Expands `~`, `$NAME` and `${NAME:-default}` |
| [`shlex`](shlex#speed) | `shlex` 1.3.0 | 1.92 | `join` 2.36, `split` 1.48 | Splits text into words by the rules of the shell, and quotes words |
| [`slug`](slug#speed) | `slug` 0.1.6 | 0.94 | `slugify` 0.94 | Makes a name for a URL out of a title |
| [`smallvec`](smallvec#speed) | `smallvec` 1.16.7 | 0.75 | `push` 0.61, `spill` 0.89 | An array that does not touch the heap while it is small (`SmallVec`), and an array with a fixed capacity (`ArrayVec`) |
| [`smawk`](smawk#speed) | `smawk` 0.3.3 | 0.97 | `online` 0.97 | Finds where the minimum of each column of a totally monotone matrix is, in linear time |
| [`sourcemap`](sourcemap#speed) | `sourcemap` 9.3.2 | 1.97 | `lookup` 1.52, `parse` 2.42 | Reads and writes source maps, the tables that lead from places in minified JavaScript or CSS to the original |
| [`spdx`](spdx#speed) | `spdx` 0.13.8 | 1.47 | `allows` 1.47 | Reads licence expressions and checks whether the licences you accept are enough |
| [`stats`](stats#speed) | `statrs` 0.19.1 | 1.22 | `gamma_p` 1.22, `normal_cdf` 1.57, `student_quantile` 1.18 | The density, cumulative probability, quantiles, mean and variance of 22 distributions (normal, gamma, beta, t, F, binomial, Poisson and others), and the gamma, beta and error functions with their inverses |
| [`stemmer`](stemmer#speed) | `rust-stemmers` 1.2.0 | 1.40 | `english` 1.40 | Strips the endings of words so that a search can group them (Snowball) |
| [`stringprep`](stringprep#speed) | `stringprep` 0.1.5 | 1.05 | `saslprep` 1.05 | Normalizes names and passwords for authentication and XMPP |
| [`strsim`](strsim#speed) | `strsim` 0.11.1 | 2.02 | `damerau` 2.06, `jaro_winkler` 2.02, `levenshtein` 1.85 | How similar two strings are |
| [`structured_fields`](structured_fields#speed) | `sfv` 0.17.0 | 1.52 | `dictionary` 1.52 | The syntax that newer HTTP headers share (RFC 9651) |
| [`succinct`](succinct#speed) | `sucds` 0.11.0 | 1.18 | `elias_fano` 3.06, `rank_select` 1.18, `wavelet` 0.88 | Bits with counting, sorted numbers and wavelet matrices in hardly more room than they need |
| [`suffix_array`](suffix_array#speed) | `divsufsort` 2.0.0 | 1.42 | `sort` 1.42 | Sorts all endings of a text, to find any piece of it |
| [`terminfo`](terminfo#speed) | `terminfo` 0.9.0 | 2.63 | `expand` 2.61, `parse` 2.66 | Reads the table of what a terminal can do (compiled terminfo), and fills in the control strings for moving the cursor, setting colours and so on |
| [`textwrap`](textwrap#speed) | `textwrap` 0.16.4 | 1.67 | `first_fit` 1.59, `optimal_fit` 1.75 | Wraps paragraphs |
| [`tiff`](tiff#speed) | `tiff` 0.11.3 | 1.38 | `read` 1.38 | Reads TIFF and BigTIFF images |
| [`tinytemplate`](tinytemplate#speed) | `tinytemplate` 1.2.1 | 1.16 | `render` 1.16 | Small templates with only branches and loops |
| [`tree`](tree#speed) | `termtree` 1.0.0 | 1.76 | `show` 1.76 | Trees drawn with box characters |
| [`truncate`](truncate#speed) | `unicode-truncate` 2.0.1 | 1.08 | `end` 1.08 | Cuts and pads text by display width |
| [`ttf`](ttf#speed) | `ttf-parser` 0.25.1 | 0.98 | `outline` 0.98 | Reads the metrics, names, character map and glyph outlines of TrueType and OpenType fonts |
| [`twofish`](twofish#speed) | `twofish` 0.8.0 | 64.28 | `cbc` 64.28 | Twofish |
| [`ucd`](ucd#speed) | `unicode-ident` 1.0.27, `unicode-script` 0.5.9 | 2.37 | `identifiers` 0.62, `script` 4.12 | General category, script, and whether a character can be part of an identifier |
| [`ulid`](ulid#speed) | `ulid` 3.0.0 | 1.21 | `format` 1.28, `parse` 1.14 | 128-bit identifiers that sort by time |
| [`unescaper`](unescaper#speed) | `unescaper` 0.2.0 | 6.17 | `unescape` 6.17 | Turns `\n`, `\x41`, `\u{1f600}`, `\101` and the like back into the characters they stand for |
| [`union_find`](union_find#speed) | `ena` 0.14.4 | 1.09 | `union` 1.09 | A disjoint-set structure with a value for each set |
| [`unit_prefix`](unit_prefix#speed) | `unit-prefix` 0.5.2 | 0.97 | `decimal` 0.97 | Prefixes such as `k` and `Mi` |
| [`version`](version#speed) | `version-compare` 0.2.2 | 4.12 | `compare` 4.12 | Compares version numbers that have no fixed form |
| [`wildmatch`](wildmatch#speed) | `wildmatch` 2.7.0 | 1.08 | `matches` 1.08 | Matching with only `*` and `?` |
| [`winnow`](winnow#speed) | `winnow` 1.0.5 | 0.99 | `sum` 0.99 | Parsers for a syntax, built by combining small ones |
| [`y4m`](y4m#speed) | `y4m` 0.8.0 | 1.37 | `copy` 1.37 | Uncompressed video (YUV4MPEG2) |
| [`z85`](z85#speed) | `z85` 3.0.7 | 1.15 | `decode` 1.35, `encode` 0.96 | The Base85 of ZeroMQ |
| [`zerotrie`](zerotrie#speed) | `zerotrie` 0.2.5 | 1.65 | `build` 2.16, `get` 1.14 | A map from texts to numbers in a few bytes, read in place |
| [`zopfli`](zopfli#speed) | `zopfli` 0.8.4 | 1.03 | `deflate` 1.03 | Takes its time to make Deflate, zlib or gzip data as small as it can |
<!-- /results -->

## Other packages compared with Rust

These are not ports of a crate, but do the same work as one. The programs and machines differ from those above, and are described behind each link.

| Package | Compared with | Speed | What was measured |
| --- | --- | ---: | --- |
| [`rigid`](rigid#speed) | Rapier | 9.3–12.9 | Rigid bodies in 2D, on one thread |
| | Rapier | 9.8–11.8 | Rigid bodies in 3D, on one thread |
| | Voxel shapes in Rapier | 190 | Breakable voxels, on one thread |
| [`sand`](sand#speed) | sandengine | 13–42 | Falling particles, on one thread |
| [`wasm`](wasm#speed) | Wasmtime | 1.80 | The run time of 97 programs, as a geometric mean |
| | Wasmer | 1.79 | The same programs |
| [`wasm_bind`](wasm_bind#speed) | `wasm-bindgen` | 0.14–11 | 12 kinds of calls between JavaScript and Wasm |
| [`wit_bind`](wit_bind#speed) | `wit-bindgen` | 0.39–1.25 | 12 kinds of calls between two components, Blood to Blood against Rust to Rust |

## Packages not compared with Rust

- [`cff`](cff), [`http_text`](http_text), [`ifd`](ifd), [`json_place`](json_place), [`json_value`](json_value), [`outline`](outline) and [`packed`](packed) hold parts that the ports share. Except for `packed`, which works while compiling, they are measured as part of the ports that use them.
- [`flatbuffers`](flatbuffers#speed), [`parquet_columns`](parquet_columns#speed), [`pixelmatch`](pixelmatch#speed), [`png`](png#speed), [`ripple`](ripple#speed), [`snapshot`](snapshot#speed) and [`sqlite`](sqlite#speed) are compared with what they come from, in C, C++ or MoonBit.
- [`kv_store`](kv_store) and [`plan`](plan) have not been measured.
