# persistent

Lists, maps and sets that keep their old versions, and share with them every part that has not changed.

A port of the Rust crate [`imbl`](https://crates.io/crates/imbl) 7.1.0. Written for [Blood](https://blood-lang.org/) 0.0.23.

```sh
blood pkg add github:mizchi/blood_libs@persistent-v0.1.0 --path pkgs/persistent
```

```blood
let doc: persistent.List<str> = persistent.List.from_vec(["a", "b", "c"])
let before = doc.save()
doc.insert(1, "new")
doc.set(0, "A")
assert doc.to_vec() == ["A", "new", "b", "c"]
assert doc.at(before)?.to_vec() == ["a", "b", "c"]
doc.restore(before)?
doc.len() // => 3
```

`save` takes the same short time however long the list is, and a change afterwards copies only the few nodes on the way to it. This suits undo, snapshots, and comparing two states.

| Type | What it is | Crate |
| --- | --- | --- |
| `List<T>` | A list that is quick to change, cut and join anywhere | `Vector` |
| `SortedMap<K, V>`, `SortedSet<T>` | In the order of the keys. Needs `Ord` | `OrdMap`, `OrdSet` |
| `HashMap<K, V>`, `HashSet<T>` | Found by hash, in no order of their own. Needs `Eq` and `Hash` | `HashMap`, `HashSet` |

```blood
let stock: persistent.SortedMap<str, u64> = persistent.SortedMap.from_vec([("apple", 3), ("pear", 5), ("plum", 2)])
let monday = stock.save()
let _ = stock.insert("fig", 7)
let _ = stock.remove("pear")
let _ = stock.edit("plum") { mut n => n += 1 }
let friday = stock.save()
let log: Vec<str> = []
stock.diff(monday, friday) { change => match change {
    .Added(k, n) => log.push("+$k $n")
    .Removed(k, _) => log.push("-$k")
    .Changed(k, old, new) => log.push("$k $old>$new")
} }?
log // => ["+fig 7", "-pear", "plum 2>3"]
```

## Versions

| Call | What it does |
| --- | --- |
| `save()` | Keeps the contents as they are now, and returns a `Version` |
| `at(version)` | Lends that version for reading: `get_view`, `for_each`, `to_vec`, `==` and so on |
| `restore(version)` | Makes the contents what they were then. The version stays |
| `forget(version)` | Gives back what only that version used. Until then it stays in memory |

A version belongs to the container that made it. After `forget`, `at` and `restore` fail with `NotFound`.

What takes a second container in the crate takes a version here: `append`, `union`, `intersection`, `difference`, `symmetric_difference`, `union_with` and `diff`. And what gives a second one, as `split_off` and `take_out`, returns a version.

<!-- speed -->
## Speed

How fast the port is when the crate is 1: above 1 it is faster, below 1 slower. Both got the same input and gave the same output. [How it was measured](../../bench/CRATES.md).

| | What is measured | Crate | Speed |
| --- | --- | --- | ---: |
| `hash_get` | Look up 10,000 keys in a hash map of 10,000 | `imbl` 7.1.0 | 1.77 |
| `hash_insert` | Put 10,000 keys into a hash map | `imbl` 7.1.0 | 1.03 |
| `hash_remove` | Take 10,000 keys out of a hash map | `imbl` 7.1.0 | 1.08 |
| `hash_union` | Put two hash maps of 10,000 together | `imbl` 7.1.0 | 1.13 |
| `hash_versions` | Change a hash map of 10,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 2.23 |
| `hash_walk` | Visit 10,000 keys of a hash map | `imbl` 7.1.0 | 4.01 |
| `hash_words` | Count 20,000 words in a hash map | `imbl` 7.1.0 | 2.16 |
| `list_edit` | Put 1,000 numbers into a list of 20,000 and take 1,000 out | `imbl` 7.1.0 | 113.03 |
| `list_get` | Read 10,000 places in a list of 100,000 | `imbl` 7.1.0 | 1.20 |
| `list_join` | Cut a list of 20,000 in two and join it the other way round, 200 times | `imbl` 7.1.0 | 15.51 |
| `list_push` | Add 20,000 numbers to a list, and take them out in front | `imbl` 7.1.0 | 2.16 |
| `list_versions` | Change a list of 20,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 5.35 |
| `sorted_diff` | Find 20 changes between two versions of a sorted map of 10,000 | `imbl` 7.1.0 | 0.72 |
| `sorted_get` | Look up 10,000 keys in a sorted map of 10,000 | `imbl` 7.1.0 | 0.83 |
| `sorted_insert` | Put 10,000 keys into a sorted map | `imbl` 7.1.0 | 0.94 |
| `sorted_remove` | Take 10,000 keys out of a sorted map | `imbl` 7.1.0 | 0.93 |
| `sorted_union` | Put two sorted maps of 10,000 together | `imbl` 7.1.0 | 1.85 |
| `sorted_versions` | Change a sorted map of 10,000 in 1,000 places, and keep every version | `imbl` 7.1.0 | 1.22 |
| `sorted_walk` | Visit 10,000 keys in order | `imbl` 7.1.0 | 1.52 |
<!-- /speed -->

`list_edit` is so far apart because the crate cuts and joins the list for every insertion in the middle.

## Differences from the crate

- One container holds all of its versions. In the crate each version is a value of its own, which `clone` makes and which counts its nodes with atomic counters. So two containers can't share nodes here, and a version can't go to another thread by itself.
- `difference` keeps the keys that the other one lacks. That is `relative_complement` in the crate, where `difference` is a deprecated name for `symmetric_difference`.
- `split_off(key)` puts the key itself into the second part. The crate's `split` drops it.
- `HashMap` hashes with the `Hash` of the key and a fixed mixing step, not with a random seed. Someone who picks the keys can make many of them collide, which makes it slow. For such input, use `SortedMap`.
- `HashMap` goes through its keys in another order than the crate. `HashMap.diff` is new.
- `List.retain` is right on every list. In 7.1.0, `Vector::retain` looks at the wrong elements if some were added with `push_front`, so the comparison with the crate does without it.
- `Focus`, `FocusMut`, `leaves`, the parallel iterators and the bridges to other crates are left out.

## Licence

MPL-2.0. The copyright notice of the original is in [LICENSE](LICENSE).
