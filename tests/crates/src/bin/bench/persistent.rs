//! bench/persistent.blood と対になる。前の版を残したまま変えていく入れ物。
//! 移植では、1 つの入れ物が全部の版を持つ。imbl では、版ごとに別の値になる。
use crate::*;
use imbl::ordmap::DiffItem;
use imbl::{HashMap, HashSet, OrdMap, OrdSet, Vector};

/// 0 から 3 は変える場所、4 から先は加える数。
fn steps(dice: &mut Dice, k: usize) -> Input {
    let count = dice.below(k / 2 + 2);
    Input::nums((0..count).map(|_| dice.next() >> 8).collect()).n(1 + dice.below(1200) as u64)
}
struct Step { op: u64, many: u64, at: u64, x: u64 }
fn step(i: &Input, x: u64) -> Step { Step { op: x & 255, many: (x >> 8 & 0xffff) % i.n, at: x >> 24 & 0xffff, x: x >> 40 } }

/// 地図の手順。キーの種類が少ないと、版どうしがよく重なる。
fn key_steps(dice: &mut Dice, k: usize) -> Input {
    let count = dice.below(k / 2 + 2);
    let wide = [30, 300, 3000][dice.below(3)];
    Input::nums((0..count).map(|_| dice.next() >> 8).collect()).n(1 + dice.below(wide) as u64)
}
/// その手順で触るキーを、`many` 個。
fn keys(i: &Input, s: &Step) -> impl Iterator<Item = u64> { let (n, at, x, turn) = (i.n, s.at, s.x, s.op % 3); (0..s.many % 100).map(move |k| (at + if turn == 0 { k } else { k * k * 31 + x * k }) % n) }

fn listed(n: u64) -> Vector<u64> { (0..n).collect() }

pub fn all() -> Vec<Bench> {
    vec![
        bench("persistent.list_push", "imbl", "Add 20,000 numbers to a list, and take them out in front", Input::default(), |_, t, out| {
            out.num(t.time(&(), |()| {
                let mut l = Vector::new();
                for k in 0..20_000u64 { l.push_back(k) }
                let mut sum = 0;
                while let Some(x) = l.pop_front() { sum = mix(sum, x) }
                sum
            }))
        }),
        bench("persistent.list_get", "imbl", "Read 10,000 places in a list of 100,000", Input::nums(numbers(10_000, 100_000)), |i, t, out| {
            out.num(t.time(&(listed(100_000), i.xs.clone()), |(l, xs)| xs.iter().fold(0, |sum, &x| mix(sum, l[x as usize]))))
        }),
        bench("persistent.list_edit", "imbl", "Put 1,000 numbers into a list of 20,000 and take 1,000 out", Input::nums(numbers(2000, 20_000)), |i, t, out| {
            let l = t.time(&(listed(20_000), &i.xs), |(l, xs)| {
                let mut l = l.clone();
                for pair in xs.chunks(2) { l.insert(pair[0] as usize, pair[1]); l.remove(pair[1] as usize); }
                l
            });
            out.nums(l)
        }),
        bench("persistent.list_versions", "imbl", "Change a list of 20,000 in 1,000 places, and keep every version", Input::nums(numbers(1000, 20_000)), |i, t, out| {
            let all = t.time(&(listed(20_000), &i.xs), |(l, xs)| {
                let mut l = l.clone();
                let mut all = Vec::with_capacity(xs.len());
                for &x in *xs { all.push(l.clone()); l.set(x as usize, x + 1); }
                all.push(l);
                all
            });
            for (l, x) in all.iter().zip(&i.xs) { out.num(l[*x as usize]) }
            out.nums(all[1000].iter().copied())
        }),
        bench("persistent.list_join", "imbl", "Cut a list of 20,000 in two and join it the other way round, 200 times", Input::nums(numbers(200, 20_000)), |i, t, out| {
            let l = t.time(&(listed(20_000), &i.xs), |(l, xs)| {
                let mut l = l.clone();
                for &x in *xs { let mut r = l.split_off(x as usize); r.append(l); l = r }
                l
            });
            out.nums(l)
        }),
        bench("persistent.sorted_insert", "imbl", "Put 10,000 keys into a sorted map", Input::nums(numbers(10_000, 1 << 40)), |i, t, out| {
            pairs(&t.time(&i.xs, |xs| { let mut m = OrdMap::new(); for &x in xs { m.insert(x, x + 1); } m }), out)
        }),
        bench("persistent.sorted_get", "imbl", "Look up 10,000 keys in a sorted map of 10,000", Input::nums(numbers(10_000, 1 << 40)), |i, t, out| {
            let m: OrdMap<u64, u64> = i.xs.iter().map(|&x| (x, x + 1)).collect();
            out.num(t.time(&(m, &i.xs), |(m, xs)| xs.iter().fold(0, |sum, x| mix(sum, m.get(&(x ^ (x & 1))).copied().unwrap_or(7)))))
        }),
        bench("persistent.sorted_remove", "imbl", "Take 10,000 keys out of a sorted map", Input::nums(numbers(10_000, 1 << 40)), |i, t, out| {
            let m: OrdMap<u64, u64> = i.xs.iter().map(|&x| (x, x + 1)).collect();
            out.num(t.time(&(m, &i.xs), |(m, xs)| { let mut m = m.clone(); xs.iter().fold(0, |sum, x| mix(sum, m.remove(x).unwrap_or(7))) }))
        }),
        bench("persistent.sorted_walk", "imbl", "Visit 10,000 keys in order", Input::nums(numbers(10_000, 1 << 40)), |i, t, out| {
            let m: OrdMap<u64, u64> = i.xs.iter().map(|&x| (x, x + 1)).collect();
            out.num(t.time(&m, |m| m.iter().fold(0, |sum, (k, v)| mix(sum, k ^ v))))
        }),
        bench("persistent.sorted_versions", "imbl", "Change a sorted map of 10,000 in 1,000 places, and keep every version", Input::nums(numbers(11_000, 1 << 40)), |i, t, out| {
            let m: OrdMap<u64, u64> = i.xs[1000..].iter().map(|&x| (x, x + 1)).collect();
            let all = t.time(&(m, &i.xs[..1000]), |(m, xs)| {
                let mut m = m.clone();
                let mut all = Vec::with_capacity(xs.len());
                for &x in *xs { all.push(m.clone()); m.insert(x, 1); }
                all.push(m);
                all
            });
            for (m, x) in all.iter().zip(&i.xs[..1000]) { out.num(m.len() as u64); out.num(m.contains_key(x).into()) }
            pairs(&all[1000], out)
        }),
        bench("persistent.sorted_union", "imbl", "Put two sorted maps of 10,000 together", Input::nums(numbers(20_000, 1 << 40)), |i, t, out| {
            let [a, b] = [0, 10_000].map(|at| i.xs[at..at + 10_000].iter().map(|&x| (x, at as u64)).collect::<OrdMap<u64, u64>>());
            pairs(&t.time(&(a, b), |(a, b)| a.clone().union(b.clone())), out)
        }),
        bench("persistent.sorted_diff", "imbl", "Find 20 changes between two versions of a sorted map of 10,000", Input::nums(numbers(10_020, 1 << 40)), |i, t, out| {
            let a: OrdMap<u64, u64> = i.xs[20..].iter().map(|&x| (x, x + 1)).collect();
            let mut b = a.clone();
            for (&x, k) in i.xs.iter().zip(0..20) { if k % 2 == 0 { b.insert(x, 1); } else { b.remove(&i.xs[k * 400]); } }
            out.num(t.time(&(a, b), |(a, b)| a.diff(b).fold(0, |sum, change| mix(sum, match change { DiffItem::Add(k, _) => k << 1, DiffItem::Remove(k, _) => k << 1 | 1, DiffItem::Update { new, .. } => new.1 ^ 5 }))))
        }),
        bench("persistent.hash_insert", "imbl", "Put 10,000 keys into a hash map", Input::nums(numbers(10_000, 1 << 40)), |i, t, out| {
            loose(&t.time(&i.xs, |xs| { let mut m = HashMap::new(); for &x in xs { m.insert(x, x + 1); } m }), out)
        }),
        bench("persistent.hash_get", "imbl", "Look up 10,000 keys in a hash map of 10,000", Input::nums(numbers(10_000, 1 << 40)), |i, t, out| {
            let m: HashMap<u64, u64> = i.xs.iter().map(|&x| (x, x + 1)).collect();
            out.num(t.time(&(m, &i.xs), |(m, xs)| xs.iter().fold(0, |sum, x| mix(sum, m.get(&(x ^ (x & 1))).copied().unwrap_or(7)))))
        }),
        bench("persistent.hash_remove", "imbl", "Take 10,000 keys out of a hash map", Input::nums(numbers(10_000, 1 << 40)), |i, t, out| {
            let m: HashMap<u64, u64> = i.xs.iter().map(|&x| (x, x + 1)).collect();
            out.num(t.time(&(m, &i.xs), |(m, xs)| { let mut m = m.clone(); xs.iter().fold(0, |sum, x| mix(sum, m.remove(x).unwrap_or(7))) }))
        }),
        // 回る順は違うので、順によらない和を取る。
        bench("persistent.hash_walk", "imbl", "Visit 10,000 keys of a hash map", Input::nums(numbers(10_000, 1 << 40)), |i, t, out| {
            let m: HashMap<u64, u64> = i.xs.iter().map(|&x| (x, x + 1)).collect();
            out.num(t.time(&m, |m| m.iter().fold(0, |sum: u64, (k, v)| sum.wrapping_add(k ^ v))))
        }),
        bench("persistent.hash_versions", "imbl", "Change a hash map of 10,000 in 1,000 places, and keep every version", Input::nums(numbers(11_000, 1 << 40)), |i, t, out| {
            let m: HashMap<u64, u64> = i.xs[1000..].iter().map(|&x| (x, x + 1)).collect();
            let all = t.time(&(m, &i.xs[..1000]), |(m, xs)| {
                let mut m = m.clone();
                let mut all = Vec::with_capacity(xs.len());
                for &x in *xs { all.push(m.clone()); m.insert(x, 1); }
                all.push(m);
                all
            });
            for (m, x) in all.iter().zip(&i.xs[..1000]) { out.num(m.len() as u64); out.num(m.contains_key(x).into()) }
            loose(&all[1000], out)
        }),
        bench("persistent.hash_union", "imbl", "Put two hash maps of 10,000 together", Input::nums(numbers(20_000, 1 << 40)), |i, t, out| {
            let [a, b] = [0, 10_000].map(|at| i.xs[at..at + 10_000].iter().map(|&x| (x, at as u64)).collect::<HashMap<u64, u64>>());
            loose(&t.time(&(a, b), |(a, b)| a.clone().union(b.clone())), out)
        }),
        bench("persistent.hash_words", "imbl", "Count 20,000 words in a hash map", Input::nums(numbers(20_000, 3000)), |i, t, out| {
            let words: Vec<String> = i.xs.iter().map(|x| format!("word-{}", x * x)).collect();
            let m = t.time(&words, |words| {
                let mut m: HashMap<&str, u64> = HashMap::new();
                for w in words { *m.entry(w.as_str()).or_insert(0) += 1 }
                m
            });
            let mut all: Vec<_> = m.iter().collect();
            all.sort();
            for (k, v) in all { out.text(k); out.num(*v) }
        }),
    ]
}

fn pairs(m: &OrdMap<u64, u64>, out: &mut Out) { for (k, v) in m { out.num(*k); out.num(*v) } }
fn loose(m: &HashMap<u64, u64>, out: &mut Out) { let mut all: Vec<_> = m.iter().collect(); all.sort(); for (k, v) in all { out.num(*k); out.num(*v) } }

pub fn checks() -> Vec<Check> {
    vec![
        check("persistent.list_check", steps, |i, o| {
            let mut l: Vector<u64> = Vector::new();
            let mut kept: Vec<Vector<u64>> = Vec::new();
            for &x in &i.xs {
                let Step { op, many, at, x } = step(i, x);
                let n = l.len() as u64;
                match op % 24 {
                    0..=2 => (0..many).for_each(|k| l.push_back(x + k)),
                    3 => (0..many).for_each(|k| l.push_front(x + k)),
                    4 => (0..many).for_each(|_| maybe(o, l.pop_back())),
                    5 => (0..many).for_each(|_| maybe(o, l.pop_front())),
                    6 | 7 => (0..many / 8).for_each(|k| { let j = (at + k * k * 7) % (l.len() as u64 + 1); l.insert(j as usize, x + k) }),
                    8 | 9 => (0..many / 8).for_each(|k| if l.len() > 0 { let j = (at + k * k * 7) % l.len() as u64; o.num(l.remove(j as usize)) }),
                    10 => if n > 0 { o.num(l.set((at % n) as usize, x)); l.swap((x % n) as usize, (many % n) as usize) },
                    11 | 12 => kept.push(l.clone()),
                    13 => if kept.len() > 0 { l = kept[at as usize % kept.len()].clone() },
                    14 => if kept.len() > 0 { kept.swap_remove(at as usize % kept.len()); },
                    15 | 16 => { let r = l.split_off((at % (n + 1)) as usize); kept.push(r) }
                    17 | 18 => if kept.len() > 0 && n < 50_000 { l.append(kept[at as usize % kept.len()].clone()) },
                    19 => { let (a, b) = (at % (n + 1), x % (n + 1)); let cut = l.slice(a.min(b) as usize..a.max(b) as usize); kept.push(cut) }
                    20 => match many % 5 {
                        // 7.1.0 の retain は、先頭に足したことのある列で違う数を残す。
                        0 => l = l.into_iter().filter(|y| y % 3 != 1).collect(),
                        1 => l.sort(),
                        2 => l.sort_by(|a, b| b.cmp(a)),
                        3 => l.truncate((at % (n + 1)) as usize),
                        _ => l = l.skip((at % (n + 1)) as usize),
                    },
                    21 => { maybe(o, l.index_of(&(x + many)).map(|k| k as u64)); maybe(o, l.front().copied()); maybe(o, l.back().copied()) }
                    22 => { l.sort(); match l.binary_search(&x) { Ok(k) => o.num(l[k]), Err(k) => o.num(k as u64) } l.insert_ord(x) }
                    _ => for k in 0..many { maybe(o, l.get((at + k * 13) as usize).copied()) },
                }
                o.num(l.len() as u64)
            }
            for l in kept { o.nums(l); o.text("/") }
            o.nums(l)
        }),
        check("persistent.sorted_check", key_steps, |i, o| {
            let mut m: OrdMap<u64, u64> = OrdMap::new();
            let mut kept: Vec<OrdMap<u64, u64>> = Vec::new();
            let pair = |o: &mut Out, x: Option<(&u64, &u64)>| match x { Some((k, v)) => { o.num(*k); o.num(*v) } None => o.text("-") };
            for &x in &i.xs {
                let s = step(i, x);
                let (at, n) = (s.at as usize, m.len());
                let other = |kept: &Vec<OrdMap<u64, u64>>| if kept.is_empty() { None } else { Some(kept[at % kept.len()].clone()) };
                match s.op % 24 {
                    0..=4 => for k in keys(i, &s) { maybe(o, m.insert(k, s.x % 3)) },
                    5..=7 => for k in keys(i, &s) { maybe(o, m.remove(&k)) },
                    8 => for _ in 0..s.many % 60 { let (x, rest) = m.without_min(); m = rest; maybe(o, x) },
                    9 => for _ in 0..s.many % 60 { let (x, rest) = m.without_max(); m = rest; maybe(o, x) },
                    10 | 11 => kept.push(m.clone()),
                    12 => if let Some(b) = other(&kept) { m = b },
                    13 => if kept.len() > 0 { kept.swap_remove(at % kept.len()); },
                    // split は、境目のキーそのものを捨てる。
                    14 => { let k = s.at % i.n; let (l, found, r) = m.split_lookup(&k); maybe(o, found); m = l; kept.push(r) }
                    15 => if let Some(b) = other(&kept) { m = m.union(b) },
                    16 => if let Some(b) = other(&kept) { m = m.intersection(b) },
                    17 => if let Some(b) = other(&kept) { m = m.relative_complement(b) },
                    18 => if let Some(b) = other(&kept) { m = m.symmetric_difference(b) },
                    19 => if let Some(b) = other(&kept) { m = m.union_with(b, |a, b| a * 2 + b) },
                    20 => { let k = (s.x % (n as u64 + 1)) as usize; m = if s.at % 2 == 0 { m.take(k) } else { m.skip(k) } }
                    21 => if let Some(b) = other(&kept) {
                        for change in b.diff(&m) {
                            match change {
                                DiffItem::Add(k, v) => { o.text("+"); o.num(*k); o.num(*v) }
                                DiffItem::Remove(k, v) => { o.text("-"); o.num(*k); o.num(*v) }
                                DiffItem::Update { old, new } => { o.text("="); o.num(*new.0); o.num(*old.1); o.num(*new.1) }
                            }
                        }
                        o.num(m.is_submap(&b).into());
                        o.num((m == b).into())
                    },
                    22 => {
                        let (a, b) = (s.at % i.n, s.x % i.n);
                        let (a, b) = (a.min(b), a.max(b));
                        for (k, v) in m.range(a..b) { o.num(*k); o.num(*v) }
                        for (k, v) in m.range(..=a) { o.num(*k); o.num(*v) }
                        for (k, v) in m.range((std::ops::Bound::Excluded(b), std::ops::Bound::Unbounded)) { o.num(*k); o.num(*v) }
                    }
                    _ => {
                        for k in keys(i, &s) { maybe(o, m.get(&k).copied()); pair(o, m.get_prev(&k)); pair(o, m.get_next(&k)); if let Some(v) = m.get_mut(&k) { *v += 1 } }
                        pair(o, m.get_min().map(|x| (&x.0, &x.1)));
                        pair(o, m.get_max().map(|x| (&x.0, &x.1)))
                    }
                }
                o.num(m.len() as u64)
            }
            for m in kept { pairs(&m, o); o.text("/") }
            pairs(&m, o);
            let set: OrdSet<u64> = m.keys().copied().collect();
            o.nums(set.range(i.n / 2..).copied())
        }),
        check("persistent.hash_check", key_steps, |i, o| {
            let mut m: HashMap<u64, u64> = HashMap::new();
            let mut kept: Vec<HashMap<u64, u64>> = Vec::new();
            for &x in &i.xs {
                let s = step(i, x);
                let at = s.at as usize;
                let other = |kept: &Vec<HashMap<u64, u64>>| if kept.is_empty() { None } else { Some(kept[at % kept.len()].clone()) };
                match s.op % 24 {
                    0..=5 => for k in keys(i, &s) { maybe(o, m.insert(k, s.x % 3)) },
                    6..=8 => for k in keys(i, &s) { maybe(o, m.remove(&k)) },
                    9 | 10 => kept.push(m.clone()),
                    11 | 12 => if let Some(b) = other(&kept) { m = b },
                    13 => if kept.len() > 0 { kept.swap_remove(at % kept.len()); },
                    14 => m.retain(|k, v| (k + v) % 3 != s.x % 3),
                    15 => if let Some(b) = other(&kept) { m = m.union(b) },
                    16 => if let Some(b) = other(&kept) { m = m.intersection(b) },
                    17 => if let Some(b) = other(&kept) { m = m.relative_complement(b) },
                    18 => if let Some(b) = other(&kept) { m = m.symmetric_difference(b) },
                    19 => if let Some(b) = other(&kept) { m = m.union_with(b, |a, b| a * 2 + b) },
                    20 | 21 => if let Some(b) = other(&kept) { o.num(m.is_submap(&b).into()); o.num(b.is_submap(&m).into()); o.num((m == b).into()) },
                    _ => for k in keys(i, &s) { maybe(o, m.get(&k).copied()); if let Some(v) = m.get_mut(&k) { *v += 1 } },
                }
                o.num(m.len() as u64)
            }
            for m in kept { loose(&m, o); o.text("/") }
            loose(&m, o);
            let set: HashSet<u64> = m.keys().map(|k| k / 3).collect();
            o.num(set.len() as u64);
            o.nums(set.iter().copied().collect::<std::collections::BTreeSet<u64>>())
        }),
    ]
}

fn maybe(o: &mut Out, x: Option<u64>) { match x { Some(x) => o.num(x), None => o.text("-") } }
