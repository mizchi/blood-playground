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
261 scenes from 149 packages. The port is more than 1.1 times as fast in 168, about the same in 59, and slower in 34, of which 5 are more than 5 times slower. The median ratio is 1.32.

### Slower than the crate

The scenes in which the port takes more than 1.1 times as long, the slowest first.

| Package and scene | What is measured | Crate | Speed |
| --- | --- | --- | ---: |
| [`cipher`](cipher#speed) `cbc_decrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 0.08 |
| [`aes`](aes#speed) `ctr` | AES-128-CTR of 64 KiB | `aes` 0.9.4 | 0.12 |
| [`gcm_siv`](gcm_siv#speed) `seal` | AES-256-GCM-SIV of 64 KiB | `aes-gcm-siv` 0.12.1 | 0.13 |
| [`cipher`](cipher#speed) `cbc_encrypt` | AES-256-CBC of 64 KiB | `cbc` 0.2.1 | 0.16 |
| [`cipher`](cipher#speed) `cmac` | AES-128-CMAC of 64 KiB | `cmac` 0.8.0 | 0.16 |
| [`cipher`](cipher#speed) `ccm` | AES-128-CCM of 64 KiB | `ccm` 0.6.1 | 0.21 |
| [`cipher`](cipher#speed) `key_wrap` | Wrap 200 keys of 32 bytes | `aes-kw` 0.3.1 | 0.24 |
| [`litemap`](litemap#speed) `insert` | Insert 1,000 pairs one by one | `litemap` 0.8.3 | 0.48 |
| [`grid`](grid#speed) `turn` | Turn a grid of 100 by 80 and flip it | `grid` 0.18.0 | 0.55 |
| [`json_schema`](json_schema#speed) `accepts` | 300 records | `jsonschema` 0.46.10 | 0.61 |
| [`smallvec`](smallvec#speed) `push` | Fill 2,000 lists of 4 numbers without the heap | `smallvec` 1.16.7 | 0.61 |
| [`ucd`](ucd#speed) `identifiers` | Which characters of 64 KiB can start or continue a name | `unicode-ident` 1.0.27 | 0.64 |
| [`borsh`](borsh#speed) `write` | 1,000 records | `borsh` 1.9.0 | 0.68 |
| [`fst`](fst#speed) `get` | Look up 4,000 paths | `fst` 0.4.7 | 0.72 |
| [`persistent`](persistent#speed) `sorted_diff` | Find 20 changes between two versions of a sorted map of 10,000 | `imbl` 7.1.0 | 0.72 |
| [`litemap`](litemap#speed) `get` | Look up 5,000 keys in a map of 5,000 | `litemap` 0.8.3 | 0.73 |
| [`interval_tree`](interval_tree#speed) `build` | Build a tree of 5,000 intervals | `sif-itree` 0.4.1 | 0.74 |
| [`fst`](fst#speed) `fuzzy` | Find 5 words within 2 changes among 4,000 paths | `fst` 0.4.7 | 0.76 |
| [`interval_tree`](interval_tree#speed) `query` | 2,000 queries of 5,000 intervals | `sif-itree` 0.4.1 | 0.76 |
| [`bincode`](bincode#speed) `write` | 1,000 records in the standard format of version 2 | `bincode` 2.0.1 | 0.79 |
| [`ego_tree`](ego_tree#speed) `build` | Append 5,000 nodes to parents all over the tree | `ego-tree` 0.11.1 | 0.79 |
| [`fuse_filter`](fuse_filter#speed) `build` | Build a filter of 50,000 numbers | `xorf` 0.13.0 | 0.82 |
| [`litemap`](litemap#speed) `build` | Collect 5,000 pairs in any order | `litemap` 0.8.3 | 0.83 |
| [`persistent`](persistent#speed) `sorted_get` | Look up 10,000 keys in a sorted map of 10,000 | `imbl` 7.1.0 | 0.83 |
| [`complex`](complex#speed) `exp` | exp and ln of 1,000 numbers | `num-complex` 0.4.6 | 0.86 |
| [`grid`](grid#speed) `insert` | Insert 20 columns and 20 rows, take 20 away | `grid` 0.18.0 | 0.86 |
| [`distr`](distr#speed) `gamma` | 10,000 numbers | `rand_distr` 0.6.0 | 0.88 |
| [`ego_tree`](ego_tree#speed) `walk` | Visit 5,000 nodes in order | `ego-tree` 0.11.1 | 0.88 |
| [`plist`](plist#speed) `parse_xml` | 300 records | `plist` 1.11.0 | 0.88 |
| [`smallvec`](smallvec#speed) `spill` | Fill 1,000 lists of 8 numbers, 4 of them without the heap | `smallvec` 1.16.7 | 0.88 |
| [`arraydeque`](arraydeque#speed) `queue` | 10,000 pushes and pops at both ends | `arraydeque` 0.5.1 | 0.89 |
| [`aho_corasick`](aho_corasick#speed) `chars` | Find 500 words in 100 KB of Japanese | `daachorse` 5.1.0 | 0.90 |
| [`aho_corasick`](aho_corasick#speed) `find` | Find 500 words in 100 KB of English | `daachorse` 5.1.0 | 0.90 |
| [`interner`](interner#speed) `intern` | 10,000 words, 1,000 of them different | `string-interner` 0.20.0 | 0.90 |

### All ports

| Package | Crate | Speed | Each scene | What it does |
| --- | --- | ---: | --- | --- |
| [`aes`](aes#speed) | `aes` 0.9.4 | 0.12 | `ctr` 0.12 | The AES-128, 192 and 256 block ciphers |
| [`aho_corasick`](aho_corasick#speed) | `daachorse` 5.1.0 | 1.00 | `build` 1.09, `chars` 0.90, `find` 0.90, `rare` 1.44 | Finds many words in a text in one pass |
| [`approx`](approx#speed) | `approx` 0.5.1 | 1.20 | `near` 1.20 | Whether two floating point numbers are about equal |
| [`arraydeque`](arraydeque#speed) | `arraydeque` 0.5.1 | 0.89 | `queue` 0.89 | A queue with a fixed capacity and two ends |
| [`atlas`](atlas#speed) | `etagere` 0.3.1 | 1.33 | `allocate` 1.33 | Allocates small rectangles inside a large area, in shelves |
| [`bech32`](bech32#speed) | `bech32` 0.12.0 | 2.09 | `decode` 1.96, `encode` 2.21 | Bech32, Bech32m and segwit addresses |
| [`bidi`](bidi#speed) | `unicode-bidi` 0.3.18 | 1.73 | `levels` 1.73 | Reorders lines that mix in text written from right to left |
| [`bimap`](bimap#speed) | `bimap` 0.6.3 | 8.18 | `insert` 8.18 | A one-to-one table that can be looked up by the value on either side |
| [`bincode`](bincode#speed) | `postcard` 1.2.0, `bincode` 2.0.1 | 1.42 | `postcard` 1.76, `read` 1.42, `write` 0.79 | The binary data that Rust programs write with serde |
| [`bip39`](bip39#speed) | `bip39` 3.0.0 | 2.81 | `encode` 4.54, `seed` 1.09 | Turns random numbers into a list of English words |
| [`bit_packing`](bit_packing#speed) | `bitpacking` 0.9.3 | 1.09 | `pack` 1.08, `unpack` 1.10 | Lists of small or rising numbers in as few bits as they need |
| [`bit_vec`](bit_vec#speed) | `bit-vec` 0.8.0 | 1.28 | `logic` 1.28, `push` 1.67, `read` 1.06 | A growing list of bits, with logic on whole lists |
| [`blowfish`](blowfish#speed) | `bcrypt` 0.19.3, `blowfish` 0.10.0 | 1.00 | `bcrypt` 0.98, `cbc` 1.01 | Blowfish. Password hashes |
| [`bm25`](bm25#speed) | `bm25` 2.3.2 | 2.90 | `search` 2.90 | Ranks documents by how well they match the words of a query (Okapi BM25) |
| [`borsh`](borsh#speed) | `borsh` 1.9.0 | 1.69 | `read` 2.70, `write` 0.68 | The Borsh of NEAR and Solana |
| [`bs58`](bs58#speed) | `bs58` 0.5.1 | 2.46 | `decode` 3.37, `encode` 1.56 | Base58, and Base58Check with its checksum |
| [`bson`](bson#speed) | `bson` 3.1.0 | 1.97 | `decode` 2.84, `encode` 1.09 | The documents of MongoDB |
| [`bzip2`](bzip2#speed) | `bzip2` 0.6.1 | 1.19 | `compress` 1.33, `decompress` 1.05 | Compresses and decompresses bzip2 |
| [`caseless`](caseless#speed) | `caseless` 0.2.2 | 1.23 | `compatibility` 1.25, `fold` 1.22 | Compares while ignoring case, as Unicode defines it |
| [`cassowary`](cassowary#speed) | `cassowary` 0.3.0 | 2.56 | `layout` 2.56 | Solves linear constraints of different strengths |
| [`cesu8`](cesu8#speed) | `cesu8` 1.1.0 | 3.21 | `decode` 4.62, `encode` 1.81 | CESU-8, and the modified UTF-8 that Java class files and JNI use |
| [`cfb`](cfb#speed) | `cfb` 0.17.0 | 1.68 | `read` 1.68 | Reads and writes compound files (the container of DOC, XLS, MSG and MSI) |
| [`cipher`](cipher#speed) | `cbc` 0.2.1, `ccm` 0.6.1, `cmac` 0.8.0, `aes-kw` 0.3.1 | 0.16 | `cbc_decrypt` 0.08, `cbc_encrypt` 0.16, `ccm` 0.21, `cmac` 0.16, `key_wrap` 0.24 | Modes for block ciphers. CCM, which also authenticates. Authentication codes made with a block cipher. Wraps one key with another (RFC 3394 and 5649) |
| [`cityhash`](cityhash#speed) | `cityhash-rs` 1.0.1 | 1.03 | `128` 1.03 | The 128-bit version of CityHash |
| [`cobs`](cobs#speed) | `cobs` 0.5.1 | 2.63 | `decode` 2.07, `encode` 3.20 | Turns bytes into bytes without zeros |
| [`color_quant`](color_quant#speed) | `color_quant` 1.1.0 | 1.33 | `learn` 1.33 | Reduces the colours of an image to 256 or fewer (NeuQuant) |
| [`complex`](complex#speed) | `num-complex` 0.4.6 | 0.92 | `arithmetic` 0.98, `exp` 0.86 | Complex numbers |
| [`crc`](crc#speed) | `crc` 3.4.0 | 4.20 | `16` 4.38, `32` 4.02 | CRCs from 3 to 64 bits wide |
| [`css`](css#speed) | `cssparser` 0.37.0 | 1.08 | `parse` 1.00, `tokenize` 1.15 | The tokens of CSS, its rules and declarations, and `2n+1` |
| [`cvss`](cvss#speed) | `cvss` 3.0.0 | 2.98 | `score` 2.98 | Reads the notation of CVSS 2.0, 3.0, 3.1 and 4.0, the severity of vulnerabilities, and computes the score |
| [`data_url`](data_url#speed) | `data-url` 0.3.2 | 7.33 | `parse` 7.33 | Reads `data:` URLs by the same rules as browsers (WHATWG) |
| [`ddsketch`](ddsketch#speed) | `sketches-ddsketch` 0.4.2 | 1.01 | `add` 1.01 | Estimates quantiles in little memory |
| [`demangle`](demangle#speed) | `rustc-demangle` 0.1.28 | 1.25 | `demangle` 1.25 | Turns Rust symbol names back into readable form |
| [`des`](des#speed) | `des` 0.9.0 | 1.32 | `triple_cbc` 1.32 | DES and 3DES |
| [`deunicode`](deunicode#speed) | `deunicode` 1.6.2 | 1.35 | `ascii` 1.35 | Turns any character into ASCII that reads much the same |
| [`diagnostic`](diagnostic#speed) | `annotate-snippets` 0.12.18 | 1.00 | `render` 1.00 | Error reports that point at places in the source text |
| [`distr`](distr#speed) | `rand_distr` 0.6.0 | 0.93 | `gamma` 0.88, `normal` 0.99 | Normal, gamma, Poisson and other distributions, and weighted choice |
| [`double_array`](double_array#speed) | `yada` 0.7.0 | 1.72 | `build` 8.82, `get` 0.98, `prefixes` 1.72 | Finds every key at the start of a text, for the dictionaries of tokenisers |
| [`ego_tree`](ego_tree#speed) | `ego-tree` 0.11.1 | 0.88 | `build` 0.79, `move` 0.93, `walk` 0.88 | A tree whose nodes are named by number, and moved in constant time |
| [`email`](email#speed) | `email_address` 0.2.10 | 3.35 | `parse` 3.35 | Validates email addresses and splits them into parts |
| [`encoding`](encoding#speed) | `encoding_rs` 0.8.44 | 1.38 | `latin_decode` 1.14, `sjis_decode` 1.38, `sjis_encode` 4.06 | Reads and writes the 39 character encodings of the WHATWG standard |
| [`fax`](fax#speed) | `fax` 0.2.7 | 2.28 | `decode` 2.43, `encode` 2.13 | Reads and writes the black and white images of fax machines (CCITT Group 3 and Group 4) |
| [`fst`](fst#speed) | `fst` 0.4.7 | 1.14 | `build` 2.48, `fuzzy` 0.76, `get` 0.72, `stream` 1.14, `union` 1.29 | Sorted sets and maps in a few bytes, searched by range, by prefix and for near matches |
| [`fuse_filter`](fuse_filter#speed) | `xorf` 0.13.0 | 0.90 | `build` 0.82, `contains` 0.99 | A set that is smaller and quicker than a Bloom filter, and is wrong as seldom |
| [`gcm_siv`](gcm_siv#speed) | `aes-gcm-siv` 0.12.1 | 0.13 | `seal` 0.13 | Authenticated encryption that holds up better when a nonce is reused (RFC 8452) |
| [`graphql`](graphql#speed) | `graphql-parser` 0.4.1 | 2.01 | `parse` 3.06, `print` 0.96 | Reads and writes GraphQL queries and schemas |
| [`grid`](grid#speed) | `grid` 0.18.0 | 0.71 | `insert` 0.86, `turn` 0.55 | A two-dimensional grid that grows by rows and columns, and turns |
| [`half`](half#speed) | `half` 2.7.1 | 0.99 | `from_f32` 0.98, `to_f32` 0.99 | 16-bit floating point numbers (IEEE 754 binary16 and bfloat16) |
| [`handlebars`](handlebars#speed) | `handlebars` 6.4.4 | 2.54 | `render` 2.54 | Handlebars templates |
| [`hashbag`](hashbag#speed) | `hashbag` 0.1.13 | 2.17 | `count` 2.09, `difference` 2.26 | A set that counts how often each item is in it |
| [`hdr`](hdr#speed) | `hdrhistogram` 7.6.0 | 0.97 | `encode` 0.94, `record` 1.00 | A histogram that counts values over a wide range with a fixed number of significant digits |
| [`heck`](heck#speed) | `heck` 0.5.0 | 3.45 | `camel` 3.61, `snake` 3.28 | Changes the case style of names |
| [`html_parser`](html_parser#speed) | `html5ever` 0.39.0 | 2.15 | `parse` 2.15 | Parses HTML into a tree by the same rules as browsers, and writes it back out |
| [`http_auth`](http_auth#speed) | `http-auth` 0.1.10 | 2.47 | `parse` 2.47 | Reads `WWW-Authenticate` and makes the answers for Basic and Digest (MD5, SHA-256, `-sess`, `auth-int`, `userhash`) |
| [`http_range`](http_range#speed) | `http-range-header` 0.4.2 | 1.07 | `parse` 1.07 | Reads the `Range` header and turns it into ranges for the size of the file |
| [`humantime`](humantime#speed) | `humantime` 2.4.0 | 1.26 | `format` 1.28, `parse` 1.25 | Reads and writes durations such as `1h 30m` |
| [`inflector`](inflector#speed) | `Inflector` 0.11.4 | 2.34 | `plural` 2.53, `table_case` 2.15 | English plurals, singulars and ordinals, and the names of tables, classes and foreign keys |
| [`ini`](ini#speed) | `rust-ini` 0.21.3 | 1.99 | `parse` 1.99 | INI files |
| [`interner`](interner#speed) | `string-interner` 0.20.0 | 0.90 | `intern` 0.90 | Gives equal strings the same small number |
| [`interval_tree`](interval_tree#speed) | `sif-itree` 0.4.1 | 0.75 | `build` 0.74, `query` 0.76 | Finds which of many intervals overlap a point or a range |
| [`iri`](iri#speed) | `iri-string` 0.7.16 | 1.02 | `parse` 1.02 | Reads the URIs of RFC 3986 and the IRIs of RFC 3987, resolves relative references and normalizes |
| [`iso8601`](iso8601#speed) | `ixdtf` 0.6.7 | 0.94 | `parse` 0.94 | Reads date-times with the annotations of RFC 9557 (time zone, calendar). Reads ISO 8601 dates (calendar, week and ordinal), times and durations |
| [`itertools`](itertools#speed) | `itertools` 0.14.0 | 1.99 | `combinations` 2.36, `kmerge` 0.92, `unique` 1.99 | Adjacent items, combinations, permutations and handling of duplicates |
| [`js_number`](js_number#speed) | `ryu-js` 1.0.4 | 1.67 | `format` 1.67 | Writes numbers the way JavaScript does |
| [`json5`](json5#speed) | `json5` 1.3.8 | 2.10 | `parse` 1.26, `print` 2.95 | JSON for writing by hand |
| [`json_canonical`](json_canonical#speed) | `serde_json_canonicalizer` 0.4.1 | 4.32 | `print` 4.32 | The canonical form of RFC 8785 |
| [`json_comments`](json_comments#speed) | `json-strip-comments` 3.1.3 | 2.51 | `strip` 2.51 | Blanks out comments and trailing commas in the JSON of configuration files |
| [`json_patch`](json_patch#speed) | `json-patch` 4.2.0 | 1.23 | `apply` 1.28, `merge` 1.18 | Makes and applies JSON patches (RFC 6902, and Merge Patch, RFC 7396). Points at places inside JSON in the form `/a/0/b` (RFC 6901) |
| [`json_schema`](json_schema#speed) | `jsonschema` 0.46.10 | 0.61 | `accepts` 0.61 | Checks a JSON value against the rules of a JSON Schema (draft 2020-12) and returns where rules are broken |
| [`jsonpath`](jsonpath#speed) | `jsonpath-rust` 1.0.13 | 6.25 | `query` 6.25 | Picks values, or where they are, out of JSON with JSONPath (RFC 9535) |
| [`lab`](lab#speed) | `deltae` 0.3.2 | 1.10 | `ciede2000` 1.10 | How different two colours look (CIEDE2000, CIE94, CMC and CIE76), and conversion between L\*a\*b\*, LCh and XYZ |
| [`langid`](langid#speed) | `unic-langid` 0.9.6 | 1.00 | `parse` 1.00 | Reads language tags such as `zh-Hant-TW` (BCP 47), writes them in canonical form, matches them, and fills in the missing parts (CLDR 44) |
| [`linebreak`](linebreak#speed) | `icu_segmenter` 2.4.0 | 1.84 | `find` 1.84 | Where a line may be broken (UAX #14) |
| [`linkify`](linkify#speed) | `linkify` 0.12.0 | 1.25 | `links` 1.25 | The ranges of URLs and email addresses in text |
| [`litemap`](litemap#speed) | `litemap` 0.8.3 | 0.73 | `build` 0.83, `get` 0.73, `insert` 0.48 | A map kept as one sorted `Vec` |
| [`lzw`](lzw#speed) | `weezl` 0.1.12 | 1.95 | `decode` 2.07, `encode` 1.83 | The LZW compression of GIF and TIFF |
| [`mail`](mail#speed) | `mailparse` 0.19.0 | 1.16 | `parse` 1.16 | Reads the headers, MIME tree, bodies, dates and address lists of emails |
| [`mail_word`](mail_word#speed) | `email-encoding` 0.4.4 | 1.21 | `encode` 1.21 | Puts Japanese and other non-ASCII text into email headers (RFC 2047) |
| [`maxminddb`](maxminddb#speed) | `maxminddb` 0.34.1 | 0.98 | `lookup` 0.98 | Looks up the country or organization of an IP address in `.mmdb` files such as GeoLite2 |
| [`min_max_heap`](min_max_heap#speed) | `min-max-heap` 1.3.0 | 1.39 | `build` 1.11, `push_pop` 1.66 | A priority queue that gives both the smallest and the largest |
| [`multibase`](multibase#speed) | `multibase` 0.9.3, `base62` 2.3.0, `unsigned-varint` 0.8.0 | 1.85 | `base32` 1.55, `base32_decode` 2.14, `base62` 2.42, `varint` 1.44 | Variable-length numbers, 7 bits at a time. Hashes prefixed with their kind and length. Encodings whose first character tells the base. Writes numbers briefly, with letters and digits only |
| [`multipart`](multipart#speed) | `multer` 3.1.0 | 1.54 | `parse` 1.54 | Reads multipart/form-data, which browsers use to send files |
| [`murmur3`](murmur3#speed) | `murmur3` 0.6.1 | 0.98 | `128` 0.98, `32` 0.98 | The 32-bit version of MurmurHash3 and its 128-bit version for x64 |
| [`nanoid`](nanoid#speed) | `nanoid` 0.5.0 | 2.00 | `generate` 2.00 | Short random identifiers that are safe in URLs |
| [`natord`](natord#speed) | `natord` 1.0.9 | 1.64 | `sort` 1.64 | Compares the numbers inside names by value |
| [`ndarray`](ndarray#speed) | `ndarray` 0.17.2 | 1.28 | `dot` 1.01, `fold_axis` 1.56 | Multi-dimensional arrays |
| [`nested_query`](nested_query#speed) | `serde_qs` 1.1.3 | 1.39 | `parse` 1.39 | Converts between nested query strings such as `a[b][]=1` and `std.json.Value` |
| [`normalization`](normalization#speed) | `unicode-normalization` 0.1.26 | 1.77 | `nfc` 1.77, `nfd` 1.32, `nfkc_ascii` 5.66 | NFC, NFD, NFKC and NFKD |
| [`num_format`](num_format#speed) | `num-format` 0.4.4 | 1.03 | `integer` 1.03 | Digit grouping for 542 locales |
| [`ogg`](ogg#speed) | `ogg` 0.9.2 | 3.18 | `read` 3.12, `write` 3.25 | The Ogg container |
| [`ordered_multimap`](ordered_multimap#speed) | `ordered-multimap` 0.7.3 | 2.12 | `build` 2.71, `read` 1.37, `remove` 2.12 | A map with many values for a key that keeps the order of insertion |
| [`otp`](otp#speed) | `totp-rs` 6.0.0 | 1.25 | `totp` 1.25 | The 6-digit codes of authenticator apps (HOTP and TOTP) |
| [`permutation`](permutation#speed) | `permutation` 0.4.1 | 1.25 | `apply` 1.25, `sort` 1.24 | The order that sorts a list, to apply to other lists, undo and combine |
| [`persistent`](persistent#speed) | `imbl` 7.1.0 | 1.52 | `hash_get` 1.77, `hash_insert` 1.03, `hash_remove` 1.08, `hash_union` 1.13, `hash_versions` 2.23, `hash_walk` 4.01, `hash_words` 2.16, `list_edit` 113.03, `list_get` 1.20, `list_join` 15.51, `list_push` 2.16, `list_versions` 5.35, `sorted_diff` 0.72, `sorted_get` 0.83, `sorted_insert` 0.94, `sorted_remove` 0.93, `sorted_union` 1.85, `sorted_versions` 1.22, `sorted_walk` 1.52 | Lists, maps and sets that keep their old versions, and share with them what has not changed |
| [`plist`](plist#speed) | `plist` 1.11.0 | 1.19 | `parse_binary` 1.19, `parse_xml` 0.88, `write_binary` 1.29 | Reads and writes the settings files of Apple (plist), both as XML and in binary form |
| [`pretty`](pretty#speed) | `pretty` 0.12.5 | 1.01 | `render` 1.01 | A pretty printer that chooses where to break lines to fit a width (Wadler's method) |
| [`pretty_hex`](pretty_hex#speed) | `pretty-hex` 0.5.2 | 1.77 | `dump` 1.77 | Shows bytes in hexadecimal with addresses and characters |
| [`primes`](primes#speed) | `primal-check` 0.3.4 | 3.47 | `is_prime` 3.47 | Primality tests for 64-bit integers (never wrong), factorization, and detection of perfect powers |
| [`priority_queue`](priority_queue#speed) | `priority-queue` 2.7.0 | 1.10 | `push_pop` 1.10 | A priority queue whose waiting items can be found by key, given another priority or removed |
| [`public_suffix`](public_suffix#speed) | `publicsuffix` 2.3.0 | 1.64 | `domain` 1.31, `parse` 1.98 | Where the part of a domain that anyone can register under ends |
| [`quoted_printable`](quoted_printable#speed) | `quoted_printable` 0.5.2 | 1.50 | `decode` 1.68, `encode` 1.33 | An encoding for the bodies of emails |
| [`rangemap`](rangemap#speed) | `rangemap` 1.10.0 | 1.06 | `insert` 1.06 | Maps and sets keyed by ranges |
| [`resolv_conf`](resolv_conf#speed) | `resolv-conf` 0.7.6 | 1.30 | `parse` 1.30 | Reads `/etc/resolv.conf`: which name servers to ask, and how |
| [`ripemd`](ripemd#speed) | `ripemd` 0.2.0 | 1.32 | `hash` 1.32 | RIPEMD-160 |
| [`rlp`](rlp#speed) | `rlp` 0.6.1 | 1.85 | `decode` 1.39, `encode` 2.31 | The RLP of Ethereum |
| [`rng`](rng#speed) | `rand_pcg` 0.10.3, `rand_xoshiro` 0.8.2 | 1.01 | `pcg64` 1.02, `xoshiro256` 1.00 | Random numbers that give the same sequence for the same seed |
| [`robust`](robust#speed) | `robust` 1.2.0 | 1.93 | `orient2d` 1.93 | Decides the orientation of points, and whether a point is inside a circle or sphere, without being misled by rounding errors (Shewchuk's predicates) |
| [`roff`](roff#speed) | `roff` 1.1.1 | 4.61 | `render` 4.61 | Builds man pages |
| [`ron`](ron#speed) | `ron` 0.12.3 | 2.76 | `parse` 3.49, `print` 2.03 | Reads and writes RON, the notation for Rust data, as a tree of named values |
| [`rope`](rope#speed) | `ropey` 1.6.1 | 1.18 | `edit` 1.31, `lines` 1.04 | A string suited to editing long documents |
| [`rtree`](rtree#speed) | `rstar` 0.14.0 | 1.35 | `bulk` 1.17, `insert` 2.33, `search` 1.35 | An R*-tree |
| [`salsa20`](salsa20#speed) | `crypto_secretbox` 0.1.1, `salsa20` 0.11.0 | 2.64 | `secretbox` 2.39, `stream` 2.88 | Salsa20, XSalsa20 and the secretbox of NaCl |
| [`scale`](scale#speed) | `parity-scale-codec` 3.8.0 | 1.55 | `read` 1.22, `write` 1.89 | The SCALE of Polkadot |
| [`seahash`](seahash#speed) | `seahash` 4.1.0 | 1.00 | `hash` 1.00 | A fast, non-cryptographic hash |
| [`security`](security#speed) | `unicode-security` 0.1.3 | 1.42 | `level` 1.34, `skeleton` 1.51 | Finds identifiers that cannot be told apart by eye (UTS #39) |
| [`segmentation`](segmentation#speed) | `unicode-segmentation` 1.14.0 | 1.71 | `sentences` 1.80, `words` 1.71, `words_ascii` 0.99 | Word and sentence boundaries |
| [`selectors`](selectors#speed) | `scraper` 0.27.0 | 0.98 | `select` 0.98 | Finds nodes in a tree with CSS selectors |
| [`shellexpand`](shellexpand#speed) | `shellexpand` 3.1.2 | 1.19 | `expand` 1.19 | Expands `~`, `$NAME` and `${NAME:-default}` |
| [`shlex`](shlex#speed) | `shlex` 1.3.0 | 2.18 | `join` 2.34, `split` 2.03 | Splits text into words by the rules of the shell, and quotes words |
| [`slug`](slug#speed) | `slug` 0.1.6 | 0.94 | `slugify` 0.94 | Makes a name for a URL out of a title |
| [`smallvec`](smallvec#speed) | `smallvec` 1.16.7 | 0.75 | `push` 0.61, `spill` 0.88 | An array that does not touch the heap while it is small (`SmallVec`), and an array with a fixed capacity (`ArrayVec`) |
| [`smawk`](smawk#speed) | `smawk` 0.3.3 | 0.98 | `online` 0.98 | Finds where the minimum of each column of a totally monotone matrix is, in linear time |
| [`sourcemap`](sourcemap#speed) | `sourcemap` 9.3.2 | 1.95 | `lookup` 1.51, `parse` 2.38 | Reads and writes source maps, the tables that lead from places in minified JavaScript or CSS to the original |
| [`spdx`](spdx#speed) | `spdx` 0.13.8 | 1.46 | `allows` 1.46 | Reads licence expressions and checks whether the licences you accept are enough |
| [`stats`](stats#speed) | `statrs` 0.19.1 | 1.24 | `gamma_p` 1.24, `normal_cdf` 1.44, `student_quantile` 1.20 | The density, cumulative probability, quantiles, mean and variance of 22 distributions (normal, gamma, beta, t, F, binomial, Poisson and others), and the gamma, beta and error functions with their inverses |
| [`stemmer`](stemmer#speed) | `rust-stemmers` 1.2.0 | 1.34 | `english` 1.34 | Strips the endings of words so that a search can group them (Snowball) |
| [`stringprep`](stringprep#speed) | `stringprep` 0.1.5 | 1.06 | `saslprep` 1.06 | Normalizes names and passwords for authentication and XMPP |
| [`strsim`](strsim#speed) | `strsim` 0.11.1 | 1.98 | `damerau` 1.98, `jaro_winkler` 2.05, `levenshtein` 1.73 | How similar two strings are |
| [`structured_fields`](structured_fields#speed) | `sfv` 0.17.0 | 1.57 | `dictionary` 1.57 | The syntax that newer HTTP headers share (RFC 9651) |
| [`terminfo`](terminfo#speed) | `terminfo` 0.9.0 | 2.62 | `expand` 2.63, `parse` 2.61 | Reads the table of what a terminal can do (compiled terminfo), and fills in the control strings for moving the cursor, setting colours and so on |
| [`textwrap`](textwrap#speed) | `textwrap` 0.16.4 | 1.62 | `first_fit` 1.53, `optimal_fit` 1.70 | Wraps paragraphs |
| [`tiff`](tiff#speed) | `tiff` 0.11.3 | 1.39 | `read` 1.39 | Reads TIFF and BigTIFF images |
| [`tinytemplate`](tinytemplate#speed) | `tinytemplate` 1.2.1 | 1.16 | `render` 1.16 | Small templates with only branches and loops |
| [`tree`](tree#speed) | `termtree` 1.0.0 | 1.73 | `show` 1.73 | Trees drawn with box characters |
| [`truncate`](truncate#speed) | `unicode-truncate` 2.0.1 | 1.07 | `end` 1.07 | Cuts and pads text by display width |
| [`ttf`](ttf#speed) | `ttf-parser` 0.25.1 | 1.00 | `outline` 1.00 | Reads the metrics, names, character map and glyph outlines of TrueType and OpenType fonts |
| [`twofish`](twofish#speed) | `twofish` 0.8.0 | 65.39 | `cbc` 65.39 | Twofish |
| [`ucd`](ucd#speed) | `unicode-ident` 1.0.27, `unicode-script` 0.5.9 | 2.30 | `identifiers` 0.64, `script` 3.97 | General category, script, and whether a character can be part of an identifier |
| [`ulid`](ulid#speed) | `ulid` 3.0.0 | 1.18 | `format` 1.29, `parse` 1.08 | 128-bit identifiers that sort by time |
| [`unescaper`](unescaper#speed) | `unescaper` 0.2.0 | 6.36 | `unescape` 6.36 | Turns `\n`, `\x41`, `\u{1f600}`, `\101` and the like back into the characters they stand for |
| [`union_find`](union_find#speed) | `ena` 0.14.4 | 1.09 | `union` 1.09 | A disjoint-set structure with a value for each set |
| [`unit_prefix`](unit_prefix#speed) | `unit-prefix` 0.5.2 | 1.03 | `decimal` 1.03 | Prefixes such as `k` and `Mi` |
| [`version`](version#speed) | `version-compare` 0.2.2 | 4.04 | `compare` 4.04 | Compares version numbers that have no fixed form |
| [`wildmatch`](wildmatch#speed) | `wildmatch` 2.7.0 | 1.13 | `matches` 1.13 | Matching with only `*` and `?` |
| [`winnow`](winnow#speed) | `winnow` 1.0.5 | 0.93 | `sum` 0.93 | Parsers for a syntax, built by combining small ones |
| [`y4m`](y4m#speed) | `y4m` 0.8.0 | 1.33 | `copy` 1.33 | Uncompressed video (YUV4MPEG2) |
| [`z85`](z85#speed) | `z85` 3.0.7 | 1.16 | `decode` 1.35, `encode` 0.97 | The Base85 of ZeroMQ |
| [`zerotrie`](zerotrie#speed) | `zerotrie` 0.2.5 | 1.67 | `build` 2.23, `get` 1.10 | A map from texts to numbers in a few bytes, read in place |
| [`zopfli`](zopfli#speed) | `zopfli` 0.8.4 | 1.01 | `deflate` 1.01 | Takes its time to make Deflate, zlib or gzip data as small as it can |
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
