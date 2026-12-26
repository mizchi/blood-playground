# louds

Maps and sets of texts, or of any other runs of labels, that can be searched from the front: every key that starts with a text, every key that a text starts with, or letter by letter while someone types. Built once, then only read. The shape of a trie takes two bits for each node, and what makes it quick to search about as much again.

A port of the Rust crates [`trie-rs`](https://crates.io/crates/trie-rs) 0.4.2 and [`louds-rs`](https://crates.io/crates/louds-rs) 0.7.0. Written for [Blood](https://blood-lang.org/) 0.0.23.

```sh
blood pkg add github:mizchi/blood_libs@louds-v0.1.0 --path pkgs/louds
```

```blood
let t = louds.Trie.map([("app", 1u64), ("apple", 2), ("application", 4), ("better", 3)])
assert t.get_view("apple") is .Some(2) && !t.contains("appl")
[std.text.from_utf8_lossy(item.0) for item in t.items("appl")] // => ["apple", "application"]
let found: Vec<str> = []
t.for_each_prefix("applications") { len, value => found.push("$len letters: $value") }
found // => ["3 letters: 1", "11 letters: 4"]
```

| Call | What it finds |
| --- | --- |
| `get_view(key)`, `contains(key)` | The value of a key |
| `items(start)`, `for_each(start)` | All keys that start with this, in order |
| `count(start)` | How many there are, without visiting them |
| `for_each_prefix(text)` | All keys that this starts with, from the shortest |
| `is_prefix(start)` | Whether a longer key starts with this |
| `completed(start)` | How far all keys that start with this go on alike |

Values can be changed with `edit`. The keys stay as they are.

If all you need is the value of a key, or the keys at the start of a text, [`double_array`](../double_array) is several times faster.

## Labels of any type

A key is a run of labels. For texts these are the bytes. With a `Builder` they can be anything with an order:

```blood
let b: louds.Builder<str, u32> = louds.Builder.new()
b.push(["new", "york"], 1)
b.push(["new", "york", "city"], 2)
b.push(["los", "angeles"], 3)
let t = b.build()
assert t.get_view(["new", "york"]) is .Some(1)
t.count(["new"]) // => 2
```

The keys can come in any order. If one comes twice, the last value counts.

## Letter by letter

A place in the trie is the number of a node, and the root is 0. It is all there is to keep between two key strokes.

```blood
let t = louds.Trie.set(["ab", "sushi", "sushiya", "sushidane"])
let s = t.child(0, 's') ?? 0
assert !t.is_end(s) && !t.tree().is_leaf(s)
// On to where a key ends or the way divides.
let next = t.next_stop(s)
std.text.from_utf8_lossy(t.key(next)) // => "sushi"
let (at, taken) = t.walk(next, "yes")
assert taken == 1 && t.child(at, 'e') is .None
```

## Trees

`Tree` is the shape by itself. It numbers the nodes level by level, so what belongs to them can stay in plain lists.

```blood
// The root has two children, and the first of these has three.
let t = louds.Tree.from_counts([2, 3, 0, 0, 0, 0])?
[x for x in t.children(1)] // => [3, 4, 5]
assert t.parent(4) is .Some(1) && t.depth(4) == 2
t.to_text() // => "10_110_1110_0_0_0_0"
```

<!-- speed -->
## Speed

How fast the port is when the crate is 1: above 1 it is faster, below 1 slower. Both got the same input and gave the same output. [How it was measured](../../bench/CRATES.md).

| | What is measured | Crate | Speed |
| --- | --- | --- | ---: |
| `build` | Build a trie of 4,000 paths | `trie-rs` 0.4.2 | 3.78 |
| `children` | Visit the children of 20,000 nodes | `louds-rs` 0.7.0 | 36.62 |
| `get` | Look up 4,000 paths | `trie-rs` 0.4.2 | 33.59 |
| `parents` | Go up to the root from 2,000 nodes of 20,000 | `louds-rs` 0.7.0 | 21.01 |
| `parse` | Read the shape of a tree of 20,000 nodes | `louds-rs` 0.7.0 | 4.80 |
| `prefixes` | Find the words at every place of 10 kB of text | `trie-rs` 0.4.2 | 34.59 |
| `starts` | Find the paths that start with each of 43 words, 4,000 in all | `trie-rs` 0.4.2 | 63.61 |
| `type` | Type 500 paths, and ask after each letter what it is | `trie-rs` 0.4.2 | 48.90 |
<!-- /speed -->

## Differences from the crates

| Here | In the crates |
| --- | --- |
| `Trie<L, V>`, `Trie<L, ()>` | `map::Trie`, `Trie` |
| `for_each`, `items` | `predictive_search`, `postfix_search`, `iter` |
| `for_each_prefix` | `common_prefix_search` |
| `completed` | `longest_prefix` |
| `child`, `walk`, `find`, `next_stop`, `is_end`, `value`, `key` | `IncSearch` |
| `Tree` | `Louds` |

- To find a place among the bits, the crate does a binary search over all of them, and it makes a list of the children at every step. The port looks at the 64 bits after the nearest place it has noted down. To visit keys in order it needs even less, because the nodes of one level follow each other.
- Nodes are counted from 0. `LoudsNodeNum(1)` of the crate is node 0.
- `Tree` works with the numbers of nodes only. `place` and `node_at` turn them into places among the bits, `LoudsIndex` in the crate, and back.
- An empty key can be stored. In 0.4.2 it panics.
- Bits that do not describe a tree fail with `NotATree`. In 0.7.0 they panic.
- `count` is new.
- A tree or trie can have two thousand million nodes. There is no format for storing one: [`fst`](../fst), [`zerotrie`](../zerotrie) and [`double_array`](../double_array) can be kept as bytes.

## Licence

MIT. The copyright notices of the originals are in [LICENSE](LICENSE).
