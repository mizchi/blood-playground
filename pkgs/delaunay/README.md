# delaunay

Joins points in the plane into triangles, and keeps the triangles right while points come and go. It is a Delaunay triangulation: no point lies inside the circle through the corners of a triangle, so the triangles are as little pointed as they can be. That makes it a good base for finding the nearest point, for reading heights between measured points, for meshes and for Voronoi diagrams.

A port of the Rust crate [`spade`](https://crates.io/crates/spade) 2.15.1. Written for [Blood](https://blood-lang.org/) 0.0.23.

```sh
blood pkg add github:mizchi/blood_libs@delaunay-v0.1.2 --path pkgs/delaunay
```

```blood
let t = delaunay.Triangulation.bulk([[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 3.0]])?
let v = t.insert([1.0, 2.0])?
assert v == 4 && t.triangle_count() == 4
t.nearest([3.5, 3.0]) // => .Some(2)
t.around(4).len() // => 4
t.remove(4)
assert t.triangles().len() == 2
```

Vertices, edges and triangles are numbers. A vertex gets the next number when it is inserted. When one is removed, the last one takes its number, so data that belongs to the vertices can lie in a `Vec` of your own that you change with `swap_remove`. A point that is there already is not added again.

An edge has two directions: `e` and `e ^ 1` are the same edge seen from both ends. `from`, `to`, `next`, `prev`, `face`, `ccw` and `cw` lead from one to the next. Triangles are numbered from 1; face 0 is all that lies outside.

| Call | What it does |
| --- | --- |
| `Triangulation.bulk(points)` | Joins many points at once |
| `insert(p)`, `remove(v)` | Adds and removes one |
| `locate(p)` | The vertex, edge or triangle that a point lies on, or the side of the hull outside of which it lies |
| `nearest(p)`, `vertex_at(p)` | The nearest vertex, and the one at this very place |
| `triangles()`, `corners(f)`, `sides(f)`, `around(v)`, `hull()` | What is joined to what |
| `vertices_in_circle`, `vertices_in_box`, `edges_in_circle`, `edges_in_box` | What lies in an area |
| `along(from, to)` | All edges and vertices that a line meets, in order |
| `cell(v)`, `border(e)`, `circle(f)` | The Voronoi diagram |

A search walks from one vertex to the next. It starts at the last vertex that was added, or where you say: `t.locate(p, .Some(v))`. If your points come in no order, use `Triangulation.new(true)` or `bulk(points, true)`: then coarser copies of the points are kept, and a search starts near its end.

## Edges that must stay

A road or a coastline has to appear among the edges, whether or not it suits the triangles. `keep` adds such an edge. No later insertion breaks it up, but a vertex that lies on it splits it into two that are both kept.

```blood
let t = delaunay.Triangulation.new()
t.keep_path([[0.0, 0.0], [9.0, 0.0], [9.0, 5.0], [0.0, 5.0]], true)?
let (a, b) = (t.insert([2.0, 1.0])?, t.insert([7.0, 4.0])?)
assert t.keep(a, b).len() == 1 && t.kept_count() == 5
// This one would cross it. `keep_split` adds a vertex where they cross.
assert t.keep(1, 3).is_empty()
t.keep_split(1, 3).len() // => 2
```

`constrained(points, edges)` builds all of it at once and tells which edges it had to leave out.

## Meshes

`refine` adds vertices until the triangles have no small angles, or no large area: a mesh for a simulation.

```blood
let t = delaunay.Triangulation.new()
t.keep_path([[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]], true)?
t.keep_path([[4.0, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0]], true)?
let r = t.refine(.{ ratio: delaunay.Refinement.ratio_of(30.0), most_area: 2.0, skip_outside: true })
// The triangles in the hole are listed, so that they can be left out.
assert r.complete && r.outside.len() < t.triangle_count()
```

## Values between the points

With one value for every vertex, a `Sampler` reads values in between. `linear` takes the flat triangle. `natural` looks at how much of the Voronoi cells of its neighbours a new point would take, and has no visible edges. `smooth` has no peaks at the vertices either.

```blood
let t = delaunay.Triangulation.bulk([[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0], [1.0, 0.8]])?
let heights = [1.0f64, 2.0, 4.0, 3.0, 5.0]
let s = delaunay.Sampler.new()
let slopes = t.slopes(heights)
let p = [1.2f64, 1.1]
assert s.linear(t, heights, p) is .Some(z) && z > 4.0 && z < 5.0
assert s.natural(t, heights, p).is_some() && s.smooth(t, heights, slopes, p).is_some()
assert s.linear(t, heights, [9.0, 9.0]) is .None
```

<!-- speed -->
## Speed

How fast the port is when the crate is 1: above 1 it is faster, below 1 slower. Both got the same input and gave the same output. [How it was measured](../../bench/CRATES.md).

| | What is measured | Crate | Speed |
| --- | --- | --- | ---: |
| `bulk` | Triangulate 10,000 points at once | `spade` 2.15.1 | 0.92 |
| `grid` | Triangulate a grid of 70 × 70 points at once | `spade` 2.15.1 | 1.93 |
| `insert` | Insert 5,000 points one by one | `spade` 2.15.1 | 1.12 |
| `insert_layers` | The same, with coarser copies that speed up the search | `spade` 2.15.1 | 1.10 |
| `keep` | Add 200 edges that must stay to 5,000 points | `spade` 2.15.1 | 1.35 |
| `lines` | Everything that 100 lines meet among 5,000 points | `spade` 2.15.1 | 1.26 |
| `locate` | Find 2,000 points among 5,000 | `spade` 2.15.1 | 1.11 |
| `locate_layers` | The same, with coarser copies | `spade` 2.15.1 | 1.17 |
| `natural` | Natural neighbour interpolation at 2,000 points among 5,000 | `spade` 2.15.1 | 1.16 |
| `range` | The points in 500 circles, 25 of 5,000 in each | `spade` 2.15.1 | 1.12 |
| `refine` | A mesh of about 3,000 triangles in a ring of 200 corners, no angle below 30° | `spade` 2.15.1 | 1.69 |
| `remove` | Remove 1,000 of 5,000 points | `spade` 2.15.1 | 1.31 |
<!-- /speed -->

## Differences from the crate

| Here | In the crate |
| --- | --- |
| `Triangulation` | `DelaunayTriangulation`, `ConstrainedDelaunayTriangulation` |
| `Triangulation.bulk`, `constrained` | `bulk_load_stable`, `try_bulk_load_cdt` |
| `Triangulation.new(true)` | `HierarchyHintGenerator` |
| `keep`, `keep_split`, `can_keep`, `release` | `try_add_constraint`, `add_constraint_and_split`, `can_add_constraint`, `remove_constraint_edge` |
| `along` | `LineIntersectionIterator` |
| `Sampler` | `natural_neighbor()`, `barycentric()` |
| `refine(Refinement)` | `refine(RefinementParameters)` |

- Vertices, edges and triangles get the same numbers as in the crate, so the answers of the two can be compared one by one. The exceptions are the cases below in which rounding leads the crate astray.
- Coordinates are `f64`. The crate also takes `f32`.
- Vertices are only places. Data for vertices, edges and triangles is yours to keep.
- A search does not change where the next one starts, so several threads can read one triangulation.
- `along` returns nothing for a line that ends in line with the vertices when all of these are on one line. The crate does not come to an end there if the line starts beside them.
- `along` always gives an edge in the direction of the line. The crate can give it the other way round when both ends of the line lie inside the edge.
- When rounding moves the vertex that `keep_split` adds across another kept edge, that edge is split too. The crate panics.
- When the rounded place at which an edge is split turns a triangle over, `keep_split` goes on only if the rest of the line turns it back, and uses the nearest vertex otherwise. `refine` leaves the edge whole. The crate goes on in any case, and can panic later.
- When rounding makes the new line and a kept edge look parallel, `keep_split` uses the vertex nearest to the start of the line. The crate always turns to the start of the kept edge.
- With kept edges and points nearly on one line, the search for a place can go round in circles. It then looks at every triangle. The crate panics.
- A circle or box whose middle lies outside the hull finds the edges it touches there. The crate misses some. A box that is only a point touches the edges it lies on. In the crate also those it is in line with.
- An edge with an end in the circle always counts for `edges_in_circle`. In the crate it can be missing when the end is right on the border.

As in the crate, a line of `keep_split` bends to the nearest vertex when the rounded crossing lies outside the two triangles beside the edge.

As in the crate, the middle of a sloping edge is rounded, so the hull can be dented in the last digit after `refine` and `keep_split`. That does no harm unless all points lie on one line but for rounding: adding more points after `refine` can then make thin triangles overlap.

## Licence

MIT. The copyright notice of the original is in [LICENSE](LICENSE).
