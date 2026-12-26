//! bench/indexes.blood と対になる。一度作って何度も引く、辞書や圧縮した並び。作ったバイト列そのものと、引いた答えを比べる。
use crate::*;
use daachorse::{CharwiseDoubleArrayAhoCorasickBuilder, DoubleArrayAhoCorasick, DoubleArrayAhoCorasickBuilder, MatchKind};
use louds_rs::{Louds, LoudsNodeNum};
use std::collections::BTreeMap;

/// 0 で区切ったキーの並び。文字の種類が少ないと、前の部分がよく重なる。`n` が奇数なら大文字も混ぜる。
fn keyed(dice: &mut Dice, k: usize) -> Input {
    let letters = [2, 3, 26, 26, 255][dice.below(5)];
    let n = dice.next() >> 40;
    let b = (0..dice.below(6 * k + 4)).map(|_| match dice.below(5) {
        0 => 0,
        r => (if letters > 26 { 1 } else if r == 1 && n % 2 == 1 { b'A' } else { b'a' }) + dice.below(letters) as u8,
    }).collect();
    Input { b, n, ..Input::default() }
}
/// 同じキーを除き、桁のばらばらな数を付ける。
fn entries(i: &Input) -> BTreeMap<Vec<u8>, usize> {
    let mut all = BTreeMap::new();
    for (key, k) in i.b.split(|&b| b == 0).zip(1u64..) { all.entry(key.to_vec()).or_insert((k.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> (k * 7 % 64)) as usize); }
    all
}
/// それぞれのキーと、少しだけ違うキー。
fn asked(all: &BTreeMap<Vec<u8>, usize>) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for key in all.keys() {
        out.push(key.clone());
        out.push([key, &b"b"[..]].concat());
        if let Some((last, front)) = key.split_last() {
            out.push(front.to_vec());
            out.push([front, &[last ^ 32]].concat());
        }
    }
    out
}
/// 落ちたら None。
fn quiet<T>(work: impl FnOnce() -> T) -> Option<T> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| ()));
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).ok();
    std::panic::set_hook(hook);
    out
}
fn maybe(o: &mut Out, x: Option<u64>) { match x { Some(x) => o.num(x), None => o.text("-") } }
fn failed(o: &mut Out, e: impl std::fmt::Debug) {
    let name = format!("{e:?}");
    o.text(match name.as_str() { "NonAsciiError" => "NotAscii", "CapacityExceeded" => "TooLarge", "CouldNotSolvePerfectHash" => "NoPerfectHash", x => x })
}

fn pack<P: bitpacking::BitPacker>(p: P, xs: &[u32], o: &mut Out) {
    let xs: Vec<u32> = xs.iter().copied().cycle().take(P::BLOCK_LEN).collect();
    let (mut b, mut back) = (vec![0; 4 * P::BLOCK_LEN], vec![0; P::BLOCK_LEN]);
    let mut shown = |b: &[u8], back: &[u32]| { o.bytes(b); o.nums(back.iter().map(|&x| x.into())) };
    for more in [0, 3] {
        let bits = (p.num_bits(&xs) + more).min(32);
        let n = p.compress(&xs, &mut b, bits);
        p.decompress(&b[..n], &mut back, bits);
        shown(&b[..n], &back);
    }
    let mut sorted = xs.clone();
    sorted.sort_unstable();
    for before in [0, sorted[0]] {
        let bits = p.num_bits_sorted(before, &sorted);
        let n = p.compress_sorted(before, &sorted, &mut b, bits);
        p.decompress_sorted(before, &b[..n], &mut back, bits);
        shown(&b[..n], &back);
    }
    let mut sum = xs[0] >> 4;
    let rising: Vec<u32> = xs.iter().map(|x| { sum += (x >> 9) + 1; sum }).collect();
    for before in [None, Some(xs[0] >> 4)] {
        let bits = p.num_bits_strictly_sorted(before, &rising);
        let n = p.compress_strictly_sorted(before, &rising, &mut b, bits);
        p.decompress_strictly_sorted(before, &b[..n], &mut back, bits);
        shown(&b[..n], &back);
    }
}

/// 256 個ずつの区画に分けた、昇順の文書番号。
fn blocks() -> Vec<u64> {
    let mut dice = Dice::new(40);
    let mut last = 0;
    (0..40 * 256).map(|k| { last += 1 + dice.below(4 << (k / 256 % 12)) as u64; last }).collect()
}
fn searched() -> Input {
    let words = prose(100_000);
    let mut some: Vec<String> = words.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).filter(|w| w.len() > 2).collect();
    some.sort(); some.dedup();
    let mut ss: Vec<String> = some.iter().step_by((some.len() / 250).max(1)).cloned().collect();
    ss.extend((0..500 - ss.len().min(500)).map(|k| format!("{}{}", some[k * 7 % some.len()], some[k * 13 % some.len()])));
    Input { ss, s: words, ..Input::texts(vec![]) }
}
fn searched_ja() -> Input {
    let kana: Vec<char> = "あいうえおかきくけこさしすせそたちつてとなにぬねのはひふへほまみむめもやゆよらりるれろわをん東京都大学日本語文章検索辞書単語".chars().collect();
    let mut x = 88172645463325252u64;
    let mut word = |n: u64| -> String { (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; kana[(x % (kana.len() * kana.len()) as u64) as usize / kana.len() * (x >> 40) as usize % kana.len()] }).collect() };
    let ss: Vec<String> = (0..500).map(|k| word(2 + k % 4)).collect();
    let mut s = String::new();
    let mut k = 0;
    while s.len() < 100_000 { k += 1; s += &if k % 3 == 0 { ss[k * 31 % 500].clone() } else { word(5) } }
    Input { ss, s, ..Input::texts(vec![]) }
}
fn sorted(mut ss: Vec<String>) -> Vec<String> { ss.sort_unstable(); ss }
fn cut(i: &Input) -> Vec<Vec<u32>> { i.xs.chunks(256).map(|xs| xs.iter().map(|&x| x as u32).collect()).collect() }
/// 語をつないだ、互いに異なる 5,000 個の名前。
fn paths() -> Vec<String> {
    let mut dice = Dice::new(41);
    let mut all: Vec<String> = (0..6000).map(|_| (0..2 + dice.below(3)).map(|_| dice.pick(WORDS)).collect::<Vec<_>>().join("/")).collect();
    all.sort_unstable();
    all.dedup();
    (0..all.len()).for_each(|k| all.swap(k, dice.below(k + 1)));
    all.truncate(4000);
    all
}
fn trie(ss: &[String]) -> zerotrie::ZeroTriePerfectHash<Vec<u8>> {
    let all: BTreeMap<&[u8], usize> = ss.iter().zip(0..).map(|(s, k)| (s.as_bytes(), k)).collect();
    (&all).try_into().unwrap()
}

/// 木の、番号の順に並べた子の数。1 つのノードの子は `most` 個まで。
fn tree(dice: &mut Dice, n: usize, most: usize) -> Vec<u64> {
    let mut known = 1;
    (0..n).map(|k| {
        let many = dice.below(most + 1).max((k + 1 == known) as usize).min(n - known);
        known += many;
        many as u64
    }).collect()
}
/// `10` のあとに、ノードごとに、子の数だけの 1 と、0 を並べたもの。
fn shape(counts: &[u64]) -> String { counts.iter().fold("10".to_string(), |s, &n| s + "_" + &"1".repeat(n as usize) + "0") }
fn big_tree() -> Input { Input::text(shape(&tree(&mut Dice::new(44), 20_000, 4))) }
fn louds_trie(ss: &[String]) -> trie_rs::map::Trie<u8, u64> { ss.iter().zip(0..).collect() }

/// 行ごとに分けた文章。
fn lines(len: usize) -> Input { Input::texts(prose(len).lines().map(String::from).collect()) }
fn joined(ss: &[String]) -> (Vec<u8>, Vec<i32>) {
    let mut at = vec![0];
    at.extend(ss.iter().scan(0, |sum, s| { *sum += s.len() as i32; Some(*sum) }));
    (ss.concat().into_bytes(), at)
}
fn fsst_pack(p: &(Vec<u8>, Vec<i32>)) -> (Vec<u8>, Vec<u8>, Vec<i32>) {
    let mut table = vec![0; fsst::fsst::FSST_SYMBOL_TABLE_SIZE];
    let (data, at) = fsst::fsst::compress_into(&mut table, &p.0, &p.1).unwrap();
    (table, data, at)
}
/// よく出る語とでたらめなバイトを混ぜた、32 KB をまたぐ大きさの文字列の並び。
fn many_texts(dice: &mut Dice, k: usize) -> Input {
    let letters = [1, 2, 4, 26, 256][dice.below(5)];
    let low = if letters < 200 { dice.below(256 - letters) } else { 0 };
    let word = |dice: &mut Dice, most: usize| -> Vec<u8> { (0..1 + dice.below(most)).map(|_| (low + dice.below(letters)) as u8).collect() };
    let many = [3, 40, 1000][dice.below(3)];
    let words: Vec<Vec<u8>> = (0..1 + dice.below(many)).map(|_| { let most = 1 + dice.below(12); word(dice, most) }).collect();
    let (size, long, odd) = (if dice.below(8) == 0 { dice.below(32_768) } else { 32_768 + dice.below(200 * k + 1) }, [2, 9, 40, 400, 60_000][dice.below(5)], dice.below(30));
    let (mut b, mut xs) = (vec![], vec![0]);
    while b.len() < size {
        let end = b.len() + dice.below(long);
        while b.len() < end { if dice.below(100) < odd { b.push((dice.next() >> 40) as u8) } else { b.extend(&words[dice.below(words.len())]) } }
        if dice.below(4) != 0 { b.truncate(end) }
        xs.push(b.len() as u64);
        while dice.below(9) == 0 { xs.push(b.len() as u64) }
    }
    Input { b, xs, n: dice.next() >> 20, ..Input::default() }
}

macro_rules! fuse {
    ($name:ident, $kind:ty) => {
        fn $name(i: &Input, o: &mut Out) {
            use xorf::{DmaSerializable, Filter};
            let f = match <$kind>::try_from(&i.xs) { Ok(f) => f, Err(_) => return o.text("NotBuilt") };
            let mut head = [0; <$kind>::DESCRIPTOR_LEN];
            f.dma_copy_descriptor_to(&mut head);
            o.bytes(&head);
            o.bytes(f.dma_fingerprints());
            for x in &i.xs { o.num(f.contains(x).into()); o.num(f.contains(&(x + 1)).into()) }
        }
    };
}
fuse!(fuse8, xorf::BinaryFuse8);
fuse!(fuse16, xorf::BinaryFuse16);
fuse!(fuse32, xorf::BinaryFuse32);

pub fn all() -> Vec<Bench> {
    vec![
        bench("aho_corasick.build", "daachorse", "Build a finder for 4,000 paths", Input::texts(paths()), |i, t, out| {
            out.bytes(&t.time(i, |i| DoubleArrayAhoCorasick::<u32>::new(&i.ss).unwrap()).serialize())
        }),
        bench("aho_corasick.find", "daachorse", "Find 500 words in 100 KB of English", searched(), |i, t, out| {
            let f = DoubleArrayAhoCorasick::<u32>::new(&i.ss).unwrap();
            out.num(t.time(&(f, i), |(f, i)| f.find_overlapping_iter(&i.s).fold(0, |sum, m| mix(sum, (m.end() * 8) as u64 ^ m.value() as u64))))
        }),
        bench("aho_corasick.rare", "daachorse", "Find 20 rare words in 100 KB of English", Input { ss: (0..20).map(|k| format!("zq{k}x{}", k * 7)).collect(), ..searched() }, |i, t, out| {
            let f = DoubleArrayAhoCorasickBuilder::new().match_kind(MatchKind::LeftmostLongest).build::<_, _, u32>(&i.ss).unwrap();
            out.num(t.time(&(f, i), |(f, i)| f.leftmost_find_iter(&i.s).fold(0, |sum, m| mix(sum, (m.end() * 8) as u64 ^ m.value() as u64))))
        }),
        bench("aho_corasick.chars", "daachorse", "Find 500 words in 100 KB of Japanese", searched_ja(), |i, t, out| {
            let f = CharwiseDoubleArrayAhoCorasickBuilder::new().match_kind(MatchKind::LeftmostLongest).build::<_, _, u32>(&i.ss).unwrap();
            out.num(t.time(&(f, i), |(f, i)| f.leftmost_find_iter(&i.s).fold(0, |sum, m| mix(sum, (m.end() * 8) as u64 ^ m.value() as u64))))
        }),
        bench("fsst.compress", "fsst", "Compress 4,000 paths, 74 KB in all", Input::texts(paths()), |i, t, out| {
            let (table, data, at) = t.time(&joined(&i.ss), fsst_pack);
            out.bytes(&table); out.bytes(&data); out.nums(at.iter().map(|&x| x as u64))
        }),
        bench("fsst.compress_text", "fsst", "Compress 1 MB of English, line by line", lines(1_000_000), |i, t, out| {
            let (table, data, at) = t.time(&joined(&i.ss), fsst_pack);
            out.bytes(&table); out.bytes(&data); out.nums(at.iter().map(|&x| x as u64))
        }),
        bench("fsst.decompress", "fsst", "Decompress 1 MB of English", lines(1_000_000), |i, t, out| {
            let (data, at) = t.time(&fsst_pack(&joined(&i.ss)), |(table, data, at)| fsst::fsst::FsstDecompressor::try_new(table).unwrap().decompress_into(data, at).unwrap());
            out.bytes(&data); out.nums(at.iter().map(|&x| x as u64))
        }),
        bench("fsst.get", "fsst", "Read 4,000 compressed paths one by one, in any order", Input { xs: numbers(4000, 4000), ..Input::texts(paths()) }, |i, t, out| {
            let (table, data, at) = fsst_pack(&joined(&i.ss));
            let held = (fsst::fsst::FsstDecompressor::try_new(&table).unwrap(), data, at, i.xs.clone());
            out.num(t.time(&held, |(d, data, at, asked)| asked.iter().fold(0, |sum, &k| {
                let (from, to) = (at[k as usize], at[k as usize + 1]);
                let (one, _) = d.decompress_into(&data[from as usize..to as usize], &[0, to - from]).unwrap();
                mix(mix(sum, one.len() as u64), one[one.len() / 2].into())
            })))
        }),
        bench("fst.build", "fst", "Build a map of 4,000 paths", Input::texts(sorted(paths())), |i, t, out| {
            out.bytes(t.time(i, |i| fst::Map::from_iter(i.ss.iter().zip(0..)).unwrap()).as_fst().as_bytes())
        }),
        bench("fst.get", "fst", "Look up 4,000 paths", Input::texts(paths()), |i, t, out| {
            let map = fst::Map::from_iter(sorted(i.ss.clone()).iter().zip(0..)).unwrap();
            out.num(t.time(&(map, i), |(map, i)| i.ss.iter().map(|s| map.get(s).unwrap_or(7)).fold(0, mix)))
        }),
        bench("fst.stream", "fst", "Go through a map of 4,000 paths", Input::texts(sorted(paths())), |i, t, out| {
            use fst::Streamer;
            let map = fst::Map::from_iter(i.ss.iter().zip(0..)).unwrap();
            out.num(t.time(&map, |map| {
                let (mut s, mut sum) = (map.stream(), 0);
                while let Some((key, value)) = s.next() { sum = mix(sum, value ^ (key.len() as u64) << 32) }
                sum
            }))
        }),
        bench("fst.fuzzy", "fst", "Find 5 words within 2 changes among 4,000 paths", Input::texts(sorted(paths())), |i, t, out| {
            use fst::{IntoStreamer, Streamer};
            let map = fst::Map::from_iter(i.ss.iter().zip(0..)).unwrap();
            let words: Vec<_> = i.ss.iter().step_by(i.ss.len() / 5).map(|s| fst::automaton::Levenshtein::new(s, 2).unwrap()).collect();
            out.num(t.time(&(map, words), |(map, words)| {
                let mut sum = 0;
                for word in words {
                    let mut s = map.search(word).into_stream();
                    while let Some((key, value)) = s.next() { sum = mix(sum, value ^ (key.len() as u64) << 32) }
                }
                sum
            }))
        }),
        bench("fst.union", "fst", "Merge three maps of 2,000 paths", Input::texts(sorted(paths())), |i, t, out| {
            use fst::Streamer;
            let maps: Vec<_> = (0..3).map(|k| fst::Map::from_iter(i.ss.iter().zip(0..).filter(|(_, n)| (n + k) % 4 < 2)).unwrap()).collect();
            out.num(t.time(&maps, |maps| {
                let mut op = maps[0].op();
                for m in &maps[1..] { op = op.add(m) }
                let (mut s, mut sum) = (op.union(), 0);
                while let Some((key, hits)) = s.next() { sum = mix(sum, (key.len() * 8 + hits.len()) as u64) }
                sum
            }))
        }),
        bench("zerotrie.build", "zerotrie", "Build a trie of 4,000 paths", Input::texts(paths()), |i, t, out| {
            let trie = t.time(i, |i| trie(&i.ss));
            out.bytes(trie.as_bytes())
        }),
        bench("zerotrie.get", "zerotrie", "Look up 4,000 paths", Input::texts(paths()), |i, t, out| {
            let trie = trie(&i.ss);
            out.num(t.time(&(trie, i), |(trie, i)| i.ss.iter().map(|s| trie.get(s).map_or(7, |x| x as u64)).fold(0, mix)))
        }),
        bench("double_array.build", "yada", "Build a double array of 4,000 paths", Input::texts(paths()), |i, t, out| {
            let all: Vec<(&[u8], u32)> = i.ss.iter().zip(0..).map(|(s, k)| (s.as_bytes(), k)).collect();
            out.bytes(&t.time(&all, |all| {
                let mut all = all.clone();
                all.sort_unstable();
                yada::builder::DoubleArrayBuilder::build(&all).unwrap()
            }))
        }),
        bench("double_array.get", "yada", "Look up 4,000 paths", Input::texts(paths()), |i, t, out| {
            let mut all: Vec<(&[u8], u32)> = i.ss.iter().zip(0..).map(|(s, k)| (s.as_bytes(), k)).collect();
            all.sort_unstable();
            let d = yada::DoubleArray::new(yada::builder::DoubleArrayBuilder::build(&all).unwrap()).unwrap();
            out.num(t.time(&(d, i), |(d, i)| i.ss.iter().map(|s| d.exact_match_search(s).map_or(7, u64::from)).fold(0, mix)))
        }),
        bench("double_array.prefixes", "yada", "Find the words at every place of 10 kB of text", Input { s: prose(10000), ..Input::texts(WORDS.iter().map(|s| s.to_string()).collect()) }, |i, t, out| {
            let mut all: Vec<(&str, u32)> = i.ss.iter().map(String::as_str).zip(0..).collect();
            all.sort_unstable();
            let d = yada::DoubleArray::new(yada::builder::DoubleArrayBuilder::build(&all).unwrap()).unwrap();
            out.num(t.time(&(d, i), |(d, i)| {
                let b = i.s.as_bytes();
                (0..b.len()).flat_map(|k| d.common_prefix_search(&b[k..]).map(|(x, n)| u64::from(x) << 8 | n as u64).collect::<Vec<_>>()).fold(0, mix)
            }))
        }),
        bench("louds.parse", "louds-rs", "Read the shape of a tree of 20,000 nodes", big_tree(), |i, t, out| {
            out.num(t.time(i, |i| Louds::from(i.s.as_str())).node_num_to_index(LoudsNodeNum(20_000)).0)
        }),
        bench("louds.children", "louds-rs", "Visit the children of 20,000 nodes", big_tree(), |i, t, out| {
            out.num(t.time(&Louds::from(i.s.as_str()), |l| (1..=20_000).fold(0, |s, k| l.parent_to_children_nodes(LoudsNodeNum(k)).fold(s, |s, c| mix(s, c.0 - 1)))))
        }),
        bench("louds.parents", "louds-rs", "Go up to the root from 2,000 nodes of 20,000", Input { xs: numbers(2000, 20_000), ..big_tree() }, |i, t, out| {
            out.num(t.time(&(Louds::from(i.s.as_str()), i), |(l, i)| i.xs.iter().fold(0, |s, x| l.child_to_ancestors(LoudsNodeNum(x + 1)).fold(s, |s, a| mix(s, a.0 - 1)))))
        }),
        bench("louds.build", "trie-rs", "Build a trie of 4,000 paths", Input::texts(paths()), |i, t, out| {
            t.time(i, |i| louds_trie(&i.ss)).iter::<Vec<u8>, _>().for_each(|(k, x)| { out.bytes(&k); out.num(*x) })
        }),
        bench("louds.get", "trie-rs", "Look up 4,000 paths", Input::texts(paths()), |i, t, out| {
            out.num(t.time(&(louds_trie(&i.ss), i), |(t, i)| i.ss.iter().fold(0, |sum, s| mix(sum, *t.exact_match(s).unwrap_or(&7)))))
        }),
        bench("louds.prefixes", "trie-rs", "Find the words at every place of 10 kB of text", Input { s: prose(10000), ..Input::texts(WORDS.iter().map(|s| s.to_string()).collect()) }, |i, t, out| {
            out.num(t.time(&(louds_trie(&i.ss), i), |(t, i)| {
                let b = i.s.as_bytes();
                (0..b.len()).fold(0, |sum, k| t.common_prefix_search::<Vec<u8>, _>(&b[k..]).fold(sum, |sum, (key, x)| mix(sum, x << 8 | key.len() as u64)))
            }))
        }),
        bench("louds.starts", "trie-rs", "Find the paths that start with each of 43 words, 4,000 in all", Input { s: WORDS.join("/ ") + "/", ..Input::texts(paths()) }, |i, t, out| {
            let starts: Vec<&str> = i.s.split(' ').collect();
            out.num(t.time(&(louds_trie(&i.ss), starts), |(t, starts)| starts.iter().fold(0, |sum, w| t.predictive_search::<Vec<u8>, _>(w).fold(sum, |sum, (key, x)| mix(sum, x << 8 | key.len() as u64)))))
        }),
        bench("louds.type", "trie-rs", "Type 500 paths, and ask after each letter what it is", Input::texts(paths()), |i, t, out| {
            out.num(t.time(&(louds_trie(&i.ss), i), |(t, i)| i.ss[..500].iter().fold(0, |sum, s| {
                let mut at = t.inc_search();
                s.bytes().fold(sum, |sum, b| { let answer = at.query(&b).unwrap(); mix(sum, 2 * answer.is_prefix() as u64 + answer.is_match() as u64) })
            })))
        }),
        bench("fuse_filter.build", "xorf", "Build a filter of 50,000 numbers", Input::nums(numbers(60000, 1 << 32)).distinct(50000), |i, t, out| {
            use xorf::DmaSerializable;
            out.bytes(t.time(i, |i| xorf::BinaryFuse8::try_from(&i.xs).unwrap()).dma_fingerprints())
        }),
        bench("fuse_filter.contains", "xorf", "Ask for 50,000 numbers", Input::nums(numbers(60000, 1 << 32)).distinct(50000), |i, t, out| {
            use xorf::Filter;
            let f = xorf::BinaryFuse8::try_from(&i.xs).unwrap();
            out.num(t.time(&(f, i), |(f, i)| i.xs.iter().filter(|&x| f.contains(&(x ^ 1))).count() as u64))
        }),
        bench("bit_packing.pack", "bitpacking", "Pack 10,240 numbers in rising order", Input::nums(blocks()), |i, t, out| {
            use bitpacking::BitPacker;
            out.bytes(&t.time(&cut(i), |all| {
                let (p, mut out, mut last) = (bitpacking::BitPacker8x::new(), Vec::new(), None);
                for xs in all {
                    let bits = p.num_bits_strictly_sorted(last, xs);
                    let at = out.len();
                    out.resize(at + 32 * bits as usize, 0);
                    p.compress_strictly_sorted(last, xs, &mut out[at..], bits);
                    last = xs.last().copied();
                }
                out
            }))
        }),
        bench("bit_packing.unpack", "bitpacking", "Unpack 10,240 numbers in rising order", Input::nums(blocks()), |i, t, out| {
            use bitpacking::BitPacker;
            let (p, mut packed, mut last) = (bitpacking::BitPacker8x::new(), Vec::new(), None);
            for xs in cut(i) {
                let bits = p.num_bits_strictly_sorted(last, &xs);
                let mut b = vec![0; 32 * bits as usize];
                p.compress_strictly_sorted(last, &xs, &mut b, bits);
                packed.push((last, bits, b));
                last = xs.last().copied();
            }
            out.num(t.time(&packed, |packed| {
                let mut xs = [0u32; 256];
                packed.iter().map(|(last, bits, b)| {
                    p.decompress_strictly_sorted(*last, b, &mut xs, *bits);
                    u64::from(xs[100] ^ xs[255])
                }).fold(0, mix)
            }))
        }),
    ]
}

pub fn checks() -> Vec<Check> {
    vec![
        check("aho_corasick.check", keyed, |i, o| {
            let words: Vec<(Vec<u8>, u32)> = i.b.split(|&b| b == 0).enumerate().filter(|(_, b)| i.n & 4 == 0 || b.len() > 1).map(|(k, b)| {
                // 短いものも混ぜて、重なりを増やす。
                (b[..if k % 3 == 0 && i.n & 4 == 0 { b.len().min(k % 7) } else { b.len() }].to_vec(), k as u32 * 3)
            }).collect();
            let texts: Vec<(String, u32)> = words.iter().map(|(w, x)| (String::from_utf8_lossy(w).into_owned(), *x)).collect();
            let mut bytes: Vec<u8> = i.b.iter().copied().filter(|&b| b != 0).collect();
            // 5.1.0 は、空の語があるとき、語の途中で文が終わると同じ場所を返し続ける。どの語にもない 0 で終わらせて避ける。
            let tail = if words.iter().any(|w| w.0.is_empty()) { &[0][..] } else { &[] };
            bytes.extend(tail);
            let raw = [&i.b, tail].concat();
            let hay = String::from_utf8_lossy(&bytes).into_owned();
            let kinds = [MatchKind::Standard, MatchKind::LeftmostLongest, MatchKind::LeftmostFirst];
            for kind in kinds {
                let f = DoubleArrayAhoCorasickBuilder::new().match_kind(kind).build_with_values(words.clone()).unwrap();
                let g = CharwiseDoubleArrayAhoCorasickBuilder::new().match_kind(kind).build_with_values(texts.clone()).unwrap();
                o.bytes(&f.serialize());
                o.bytes(&g.serialize());
                o.num(f.num_states() as u64);
                o.num(g.num_states() as u64);
                for (w, x) in f.iter() { o.bytes(&w); o.num(x as u64) }
                for (w, x) in g.iter() { o.text(&w); o.num(x as u64) }
                macro_rules! shown { ($it:expr) => { { for m in $it { o.num(m.start() as u64); o.num(m.end() as u64); o.num(m.value() as u64) } o.text("/"); } } }
                if kind == MatchKind::Standard {
                    shown!(f.find_iter(&hay)); shown!(f.find_overlapping_iter(&hay)); shown!(f.find_overlapping_no_suffix_iter(&hay));
                    shown!(g.find_iter(&hay)); shown!(g.find_overlapping_iter(&hay)); shown!(g.find_overlapping_no_suffix_iter(&hay));
                    shown!(f.find_overlapping_iter(&raw));
                } else {
                    shown!(f.leftmost_find_iter(&hay));
                    // 同じく空の語があるとき、文字の途中の場所を返すことがある。
                    if tail.is_empty() || hay.is_ascii() { shown!(g.leftmost_find_iter(&hay)) } else { o.text("/") }
                    shown!(f.leftmost_find_iter(&raw));
                }
            }
        }),
        check("fsst.check", many_texts, |i, o| {
            let at: Vec<i32> = i.xs.iter().map(|&x| x as i32).collect();
            let (table, data, at) = fsst_pack(&(i.b.clone(), at));
            o.bytes(&table); o.bytes(&data); o.nums(at.iter().map(|&x| x as u64));
            let (data, at) = fsst::fsst::FsstDecompressor::try_new(&table).unwrap().decompress_into(&data, &at).unwrap();
            o.bytes(&data); o.nums(at.iter().map(|&x| x as u64));
        }),
        // 表、圧縮したバイト列、位置のどれかを 1 か所変えて読む。
        check("fsst.broken", many_texts, |i, o| {
            let at: Vec<i32> = i.xs.iter().map(|&x| x as i32).collect();
            let (mut table, mut data, mut at) = fsst_pack(&(i.b.clone(), at));
            let (n, x) = (i.n as usize >> 12, i.n as u8);
            let count = table[0] as usize;
            match i.n >> 8 & 7 {
                0 => { let k = 8 + n % (9 * count).max(1); table[k] = x }
                1 => { let k = 8 + 8 * count + n % count.max(1); table[k] = x % 11 }
                2 => table[0] = x,
                3 | 4 if !data.is_empty() => { let k = n % data.len(); data[k] = 255 }
                5 if !data.is_empty() => { let k = n % data.len(); data.truncate(k); *at.last_mut().unwrap() = k as i32 }
                _ => { let k = n % at.len(); at[k] = at[k] / 256 * 256 + x as i32 }
            }
            match fsst::fsst::FsstDecompressor::try_new(&table).and_then(|d| d.decompress_into(&data, &at)) {
                Ok((data, at)) => { o.bytes(&data); o.nums(at.iter().map(|&x| x as u64)) }
                Err(_) => o.text("failed"),
            }
        }),
        check("fst.check", keyed, |i, o| {
            use fst::automaton::*;
            use fst::{IntoStreamer, Streamer};
            let all = entries(i);
            // 値は、キーと同じ順に増えるものと、そうでないもの。
            let rising = fst::Map::from_iter(all.keys().zip((0..).map(|k: u64| k * (i.n % 5 + 1)))).unwrap();
            let map = fst::Map::from_iter(all.iter().map(|(k, &x)| (k, x as u64 >> 8))).unwrap();
            let set = fst::Set::from_iter(all.keys().filter(|k| k.len() % 2 == 1)).unwrap();
            for t in [rising.as_fst(), map.as_fst(), set.as_fst()] { o.bytes(t.as_bytes()); o.num(t.len() as u64) }
            let asked = asked(&all);
            for key in &asked { maybe(o, map.get(key)); maybe(o, rising.get(key)); o.num(set.contains(key).into()) }
            for x in 0..all.len() as u64 { match rising.as_fst().get_key(x) { Some(key) => o.bytes(&key), None => o.text("-") } }
            macro_rules! shown { ($s:expr) => { { let mut s = $s.into_stream(); while let Some((key, x)) = s.next() { o.bytes(key); o.num(x) } o.text("/"); } } }
            for pair in asked.chunks(2).take(8) {
                let (a, b) = (&pair[0], &pair[pair.len() - 1]);
                shown!(map.range().ge(a).le(b));
                shown!(map.range().gt(a));
                shown!(map.range().lt(b));
                shown!(map.range().ge(b).lt(a));
            }
            let words: Vec<&str> = asked.iter().filter_map(|k| std::str::from_utf8(k).ok()).filter(|s| s.len() < 12).collect();
            for pair in words.chunks(7).take(6) {
                let (a, b) = (pair[0], pair[pair.len() - 1]);
                let half = &b[..(0..=b.len() / 2).rev().find(|&n| b.is_char_boundary(n)).unwrap()];
                shown!(map.search(Str::new(a)));
                shown!(map.search(Str::new(half).starts_with()));
                shown!(map.search(Subsequence::new(half)));
                shown!(map.search(Str::new(half).starts_with().complement().intersection(Subsequence::new(half))));
                shown!(map.search(Subsequence::new(a).complement().union(Str::new(a))).ge(a).lt(b));
                // 0.4.7 は、求める語に ASCII でない文字があると、先頭のバイトが同じ別の文字を持つキーを見落とす。
                if a.is_ascii() { shown!(map.search(Levenshtein::new(a, 1).unwrap())) }
                if half.is_ascii() { shown!(map.search(Levenshtein::new(half, 2).unwrap().union(Str::new(b)))) }
            }
            let maps = [&map, &rising, &fst::Map::new(set.into_fst().into_inner()).unwrap()];
            for n in 1..=3 {
                macro_rules! merged { ($op:ident) => { {
                    let mut s = maps[..n].iter().fold(fst::map::OpBuilder::new(), |op, m| op.add(*m)).$op();
                    while let Some((key, hits)) = s.next() {
                        o.bytes(key);
                        let mut hits = hits.to_vec();
                        hits.sort_unstable();
                        for h in hits { o.num(h.index as u64); o.num(h.value) }
                    }
                    o.text("/");
                } } }
                merged!(union); merged!(intersection); merged!(difference); merged!(symmetric_difference);
            }
            o.num(map.as_fst().is_disjoint(rising.as_fst().stream()).into());
            o.num(maps[2].as_fst().is_subset(map.as_fst().stream()).into());
        }),
        check("zerotrie.check", keyed, |i, o| {
            use zerotrie::*;
            let all = entries(i);
            let asked = asked(&all);
            macro_rules! one { ($kind:ident) => {
                match $kind::<Vec<u8>>::try_from(&all) {
                    Ok(t) => {
                        o.bytes(t.as_bytes());
                        for key in &asked { maybe(o, t.get(key).map(|x| x as u64)) }
                        Some(t)
                    }
                    Err(e) => { failed(o, e); None }
                }
            } }
            macro_rules! walked { ($kind:ident) => {
                if let Some(t) = one!($kind) {
                    for key in &asked {
                        let mut c = t.cursor();
                        for &b in key {
                            maybe(o, c.take_value().map(|x| x as u64));
                            c.step(b);
                            o.num(c.is_empty().into());
                        }
                    }
                    let mut c = t.cursor();
                    for k in 0..40u64 {
                        maybe(o, c.probe((i.n >> k % 5 * 3) as usize % 4).map(|p| u64::from(p.byte) << 8 | u64::from(p.total_siblings)));
                    }
                }
            } }
            walked!(ZeroTrieSimpleAscii);
            // 0.2.5 は、大文字と小文字だけが違うキーの並びによっては、MixedCase を返さずに落ちる。
            if quiet(|| ZeroAsciiIgnoreCaseTrie::<Vec<u8>>::try_from(&all).is_ok()).is_none() { o.text("MixedCase") } else { walked!(ZeroAsciiIgnoreCaseTrie) }
            if let Some(t) = one!(ZeroTriePerfectHash) { for (k, x) in t.iter() { o.bytes(&k); o.num(x as u64) } }
            one!(ZeroTrieExtendedCapacity);
        }),
        check("double_array.check", keyed, |i, o| {
            let mut all = entries(i);
            all.remove(&b""[..]);
            if all.is_empty() { return o.text("-") }
            let set: Vec<_> = all.iter().map(|(k, &x)| (k, x as u32 >> 1)).collect();
            let b = yada::builder::DoubleArrayBuilder::build(&set).unwrap();
            o.bytes(&b);
            let d = yada::DoubleArray::new(b).unwrap();
            for key in asked(&all).iter().filter(|k| !k.contains(&0)) {
                maybe(o, d.exact_match_search(key).map(u64::from));
                for (x, n) in d.common_prefix_search(key) { o.num(x.into()); o.num(n as u64) }
            }
        }),
        // 深さや答えの数だけ出力が増えるので、入力の大きさを抑える。
        check("louds.tree_check", |dice, k| {
            let k = k.min(60);
            let (n, most) = (1 + dice.below(8 * k + 2), [1, 2, 5, 8 * k + 1][dice.below(4)]);
            Input::nums(tree(dice, n, most)).n(dice.next() >> 20)
        }, |i, o| {
            let text = shape(&i.xs);
            let t = Louds::from(text.as_str());
            for k in 1..=i.xs.len() as u64 {
                let node = LoudsNodeNum(k);
                let place = t.node_num_to_index(node);
                o.num(place.0);
                o.num(t.index_to_node_num(place).0 - 1);
                if k > 1 { o.num(t.child_to_parent(place).0 - 1) }
                o.nums(t.child_to_ancestors(node).map(|a| a.0 - 1));
                o.nums(t.parent_to_children_nodes(node).map(|c| c.0 - 1));
                o.nums(t.parent_to_children(node).iter().map(|c| c.0));
                o.num(t.parent_to_children_indices(node).len() as u64);
            }
            // 1 文字だけ変えたものは、木であることも、ないこともある。
            let mut wrong = text.into_bytes();
            let at = i.n as usize % wrong.len();
            wrong[at] = b"01_"[i.n as usize / 1000 % 3];
            let wrong = String::from_utf8(wrong).unwrap();
            o.num(quiet(|| Louds::from(wrong.as_str())).is_some().into());
        }),
        check("louds.trie_check", |dice, k| keyed(dice, k.min(120)), |i, o| {
            let mut b = trie_rs::map::TrieBuilder::<u8, u64>::new();
            // 空のキーは、0.4.2 では入れられない。
            for (key, k) in i.b.split(|&b| b == 0).zip(1..).filter(|(key, _)| !key.is_empty()) { b.push(key, k) }
            let t = b.build();
            let mut all = entries(i);
            all.remove(&b""[..]);
            let mut asked = asked(&all);
            asked.push(vec![]);
            for key in &asked {
                maybe(o, t.exact_match(key).copied());
                o.num(t.is_prefix(key).into());
                let found: Vec<(Vec<u8>, &u64)> = t.predictive_search(key).collect();
                o.num(found.len() as u64);
                for (k, x) in found { o.bytes(&k); o.num(*x) }
                for (k, x) in t.postfix_search::<Vec<u8>, _>(key) { o.bytes(&k); o.num(*x) }
                for (k, x) in t.common_prefix_search::<Vec<u8>, _>(key) { o.num(k.len() as u64); o.num(*x) }
                match t.longest_prefix::<Vec<u8>, _>(key) { Some(k) => { o.bytes(&k); o.text("") } None => o.text("-") }
                let mut at = t.inc_search();
                let took = match at.query_until(key) { Ok(_) => key.len(), Err(n) => n };
                o.num(took as u64);
                let stopped = at.goto_longest_prefix().is_ok();
                o.bytes(&at.prefix::<Vec<u8>, _>());
                o.num(at.prefix_len() as u64);
                o.num(stopped.into());
                maybe(o, at.value().copied());
            }
        }),
        check("fuse_filter.check", |dice, k| {
            let below = [k + 2, 1 << 40][dice.below(2)];
            Input::nums((0..dice.below(8 * k + 2)).map(|_| dice.next() % below as u64).collect())
        }, |i, o| { fuse8(i, o); fuse16(i, o); fuse32(i, o) }),
        check("bit_packing.check", |dice, _| {
            let bits = dice.below(33);
            Input::nums((0..1 + dice.below(256)).map(|_| dice.next() >> 32 & (1 << bits) - 1).collect())
        }, |i, o| {
            use bitpacking::*;
            let xs: Vec<u32> = i.xs.iter().map(|&x| x as u32).collect();
            pack(BitPacker1x::new(), &xs, o);
            pack(BitPacker4x::new(), &xs, o);
            pack(BitPacker8x::new(), &xs, o);
        }),
    ]
}
