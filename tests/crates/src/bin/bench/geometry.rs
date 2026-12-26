//! bench/geometry.blood と対になる。
use crate::*;
use spade::handles::{FixedDirectedEdgeHandle, FixedVertexHandle};
use spade::{AngleLimit, ConstrainedDelaunayTriangulation, DelaunayTriangulation, FloatTriangulation, Intersection, LineIntersectionIterator, Point2, PositionInTriangulation, RefinementParameters, Triangulation};

type Kept = ConstrainedDelaunayTriangulation<Point2<f64>>;

/// 1 つの数から作る点。重なる点、一直線に並ぶ点、同じ円に乗る点が多く出る。
fn point(n: u64, x: u64) -> Point2<f64> {
    let (a, b) = ((x & 0xffff) as f64, (x >> 16 & 0xffff) as f64);
    match n % 8 {
        0 => Point2::new(a % 6.0, b % 6.0),
        1 => Point2::new((a % 40.0) * 0.1, (b % 40.0) * 0.1),
        2 => Point2::new(a + b / 65536.0, b - a / 65536.0),
        3 => Point2::new(a % 30.0, if b < 60000.0 { 0.0 } else { b % 3.0 }),
        4 => Point2::new(a % 25.0, (a % 25.0) * 2.0 + if b < 63000.0 { 0.0 } else { 1.0 }),
        5 => { let t = (a % 48.0) * 0.1308996938995747; Point2::new((t.floor() * 7.0) % 5.0 - 2.0, b % 20.0) }
        6 => Point2::new(1e-3 * (a % 300.0), 1e3 * (b % 300.0)),
        // 丸めのぶんだけ直線から外れた点。
        _ => { let t = (a * 65536.0 + b) / 4294967296.0; Point2::new(0.3 + t, 0.1 + t * 0.37) }
    }
}
fn points(i: &Input) -> Vec<Point2<f64>> { i.xs.iter().map(|&x| point(i.n, x)).collect() }

fn place(o: &mut Out, p: PositionInTriangulation) {
    let (k, at) = match p {
        PositionInTriangulation::OnVertex(v) => (0, v.index()),
        PositionInTriangulation::OnEdge(e) => (1, e.index()),
        PositionInTriangulation::OnFace(f) => (2, f.index()),
        PositionInTriangulation::OutsideOfConvexHull(e) => (3, e.index()),
        PositionInTriangulation::NoTriangulation => (4, 0),
    };
    o.nums([k, at as u64]);
}
fn whole(o: &mut Out, t: &Kept) {
    o.nums([t.num_vertices(), t.num_undirected_edges(), t.num_all_faces(), t.num_constraints()].map(|n| n as u64));
    for v in t.vertices() { o.float(v.position().x); o.float(v.position().y); o.num(v.out_edge().map_or(9999, |e| e.fix().index() as u64)) }
    for e in t.directed_edges() {
        o.nums([e.next().fix().index(), e.prev().fix().index(), e.face().fix().index(), e.from().fix().index(), e.is_constraint_edge() as usize].map(|n| n as u64));
    }
    for f in t.inner_faces() { o.num(f.adjacent_edge().fix().index() as u64) }
}
fn edges(o: &mut Out, all: Vec<FixedDirectedEdgeHandle>) { o.nums(all.into_iter().map(|e| e.index() as u64)); o.text("/") }

fn steps(dice: &mut Dice, k: usize) -> Input { Input { xs: (0..1 + dice.below(k + 1)).map(|_| dice.next()).collect(), n: dice.next() >> 8, ..Input::default() } }

fn exact(o: &mut Out, x: f64) { if x.is_nan() { o.text("nan") } else { o.float(x + 0.0) } }
/// どの頂点から始まるかは探し方で変わるので、番号の小さい頂点から並べる。
fn shares(o: &mut Out, all: &[(FixedVertexHandle, f64)]) {
    let first = (0..all.len()).min_by_key(|&k| all[k].0.index()).unwrap_or(0);
    for k in 0..all.len() {
        let (v, w) = all[(first + k) % all.len()];
        o.num(v.index() as u64);
        if w.is_nan() { o.text("nan") } else { o.near(w + 1.0) }
    }
}
fn sorted(o: &mut Out, all: impl Iterator<Item = usize>) {
    let mut all: Vec<u64> = all.map(|x| x as u64).collect();
    all.sort();
    o.nums(all);
    o.text("/");
}
/// 数から作る組。半分は近くの番号どうしにする。
fn links(i: &Input) -> Vec<[usize; 2]> {
    let n = i.xs.len();
    i.xs.iter().filter(|&&x| x >> 40 & 3 == 0).map(|&x| { let a = (x >> 32) as usize % n; [a, if x >> 42 & 1 == 0 { (a + (x >> 43 & 3) as usize) % n } else { (x >> 48) as usize % n }] }).collect()
}

/// crate が panic する入力を避ける。2.15.1 の add_constraint_and_split と refine は、丸めで線がずれると panic することがある。run の中の assert も同じように使える。
fn safe(dice: &mut Dice, k: usize, run: fn(&Input, &mut Out)) -> Input {
    loop {
        let i = steps(dice, k);
        if survives(run, &i) { return i }
    }
}
fn shapes(i: &Input, o: &mut Out) {
    let t: DelaunayTriangulation<Point2<f64>> = points(i).into_iter().fold(DelaunayTriangulation::new(), |mut t, p| { t.insert(p).unwrap(); t });
    for &x in i.xs.iter().take(60) {
        let (p, q) = (point(i.n, x >> 13), point(i.n, x >> 29));
        let radius = [0.0, 1.0, 2.0, 0.3, (p.x - q.x).abs(), 1e5][(x >> 7) as usize % 6];
        // crate は、縁に乗った頂点から出る辺を、丸めで外すことがある。
        let within = |v: Point2<f64>| p.distance_2(v) <= radius * radius;
        let mut edges: Vec<usize> = t.get_edges_in_circle(p, radius * radius).map(|e| e.fix().index()).collect();
        found(!edges.is_empty() || t.undirected_edges().all(|e| e.distance_2(p) > radius * radius));
        edges.extend(t.undirected_edges().filter(|e| e.positions().into_iter().any(within)).map(|e| e.fix().index()));
        edges.sort();
        edges.dedup();
        sorted(o, edges.into_iter());
        sorted(o, t.get_vertices_in_circle(p, radius * radius).map(|v| v.fix().index()));
        let (low, high) = if x & 7 == 0 { (p, p) } else { (Point2::new(p.x.min(q.x), p.y.min(q.y)), Point2::new(p.x.max(q.x), p.y.max(q.y))) };
        let corners = [low, Point2::new(low.x, high.y), high, Point2::new(high.x, low.y)];
        let touch = |e: [Point2<f64>; 2]| (0..4).any(|k| cross(corners[k], corners[(k + 1) % 4], e));
        found(t.get_edges_in_rectangle(low, high).next().is_some() || !t.undirected_edges().any(|e| touch(e.positions())));
        // 点だけの長方形では、延長線上にあるだけの辺も返す。
        found(low != high || t.get_edges_in_rectangle(low, high).all(|e| touch(e.positions())));
        sorted(o, t.get_edges_in_rectangle(low, high).map(|e| e.fix().index()));
        sorted(o, t.get_vertices_in_rectangle(low, high).map(|v| v.fix().index()));
    }
}
/// 中心が凸包の外にあると、2.15.1 は触れている辺を見つけられないことがある。その入力は使わない。
fn found(ok: bool) { assert!(ok) }
/// 線分 a b と c d が触れるかどうか。
fn cross(a: Point2<f64>, b: Point2<f64>, [c, d]: [Point2<f64>; 2]) -> bool {
    let side = |a, b, c| robust::orient2d(at(a), at(b), at(c));
    let apart = |x: f64, y: f64| x > 0.0 && y > 0.0 || x < 0.0 && y < 0.0;
    let beside = |a: f64, b: f64, c: f64, d: f64| a.max(b) < c.min(d) || c.max(d) < a.min(b);
    !(apart(side(a, b, c), side(a, b, d)) || apart(side(c, d, a), side(c, d, b)) || beside(a.x, b.x, c.x, d.x) || beside(a.y, b.y, c.y, d.y))
}
fn refined(i: &Input, o: &mut Out) {
    let mut t = Kept::new();
    for p in points(i) { t.insert(p).unwrap(); }
    for [a, b] in links(i) {
        let of = |k: usize| FixedVertexHandle::from_index(k % t.num_vertices());
        let (a, b) = (of(a), of(b));
        if a != b { t.try_add_constraint(a, b); }
    }
    let mut p = RefinementParameters::new().with_max_additional_vertices((i.n >> 8) as usize % 300).exclude_outer_faces(i.n >> 20 & 1 == 1);
    if i.n >> 21 & 1 == 1 { p = p.keep_constraint_edges() }
    if i.n >> 22 & 1 == 1 { p = p.with_angle_limit(AngleLimit::from_deg((i.n >> 24 & 31) as f64)) }
    if i.n >> 32 & 3 == 1 { p = p.with_max_allowed_area((i.n >> 34 & 15) as f64 * 0.25) }
    if i.n >> 38 & 3 == 1 { p = p.with_min_required_area((i.n >> 40 & 15) as f64 * 0.05) }
    let r = t.refine(p);
    whole(o, &t);
    o.num(r.refinement_complete as u64);
    sorted(o, r.excluded_faces.iter().map(|f| f.index()));
    sound(&t);
}
/// 2.15.1 は、丸めた頂点が細い三角形からはみ出しても足し、裏返った三角形や、円の条件に合わない辺を残すことがある。その先は比べられない。
fn sound(t: &Kept) {
    for f in t.inner_faces() { let [a, b, c] = f.positions(); assert!(robust::orient2d(at(a), at(b), at(c)) > 0.0) }
    for e in t.undirected_edges().map(|e| e.as_directed()) {
        let (Some(f), Some(v)) = (e.face().as_inner(), e.rev().opposite_vertex()) else { continue };
        let [a, b, c] = f.positions();
        assert!(e.is_constraint_edge() || robust::incircle(at(a), at(b), at(c), at(v.position())) <= 0.0)
    }
}
fn at(p: Point2<f64>) -> robust::Coord<f64> { robust::Coord { x: p.x, y: p.y } }
fn steps_of(i: &Input, o: &mut Out) {
    let mut t = Kept::new();
    let handle = |t: &Kept, x: u64| FixedVertexHandle::from_index((x % t.num_vertices() as u64) as usize);
    for (k, &x) in i.xs.iter().enumerate() {
        let (p, op) = (point(i.n, x >> 8), x & 63);
        if t.num_vertices() == 0 || op < 30 {
            let hint = FixedVertexHandle::from_index((x >> 40) as usize % (t.num_vertices() + 1));
            o.num(t.insert_with_hint(p, hint).unwrap().index() as u64);
            continue;
        }
        let (a, b) = (handle(&t, x >> 8), handle(&t, x >> 24));
        let q = point(i.n, x >> 28);
        match op {
            30..=36 => { let p = t.remove(a); o.float(p.x); o.float(p.y) }
            37..=44 => { o.num(t.can_add_constraint(a, b) as u64); edges(o, t.try_add_constraint(a, b)) }
            // 2 本の線が丸めで平行に見えると、2.15.1 は交わる場所を無限の先とし、いつも辺の始まりへ寄り道する。
            45..=47 => edges(o, t.add_constraint_and_split(a, b, |p| { assert!(p.x.abs() <= 1e60 && p.y.abs() <= 1e60); p })),
            48..=50 => if t.num_undirected_edges() > 0 {
                let e = t.fixed_directed_edges().nth((x >> 8) as usize % t.num_directed_edges()).unwrap();
                o.num(t.remove_constraint_edge(e.as_undirected()) as u64)
            },
            // 2.15.1 は、一直線に並ぶ頂点の延長へ線を引くと止まらないことがある。
            51..=55 if t.all_vertices_on_line() && t.num_undirected_edges() > 0 && t.directed_edges().next().unwrap().side_query(q).is_on_line() => o.text("line"),
            51..=55 if p == q => o.text("same"),
            51..=55 => for (k, m) in LineIntersectionIterator::new(&t, p, q).enumerate() {
                if k > 200 { o.text("long"); break }
                o.nums(match m {
                    Intersection::EdgeIntersection(e) => [0, e.fix().index() as u64],
                    Intersection::VertexIntersection(v) => [1, v.fix().index() as u64],
                    // 線の両端が 1 本の辺の内側にあると、2.15.1 は逆向きの辺を返すことがある。
                    Intersection::EdgeOverlap(e) => {
                        let [a, b] = e.positions();
                        let ahead = (b.x - a.x) * (q.x - p.x) + (b.y - a.y) * (q.y - p.y) >= 0.0;
                        [2, if ahead { e } else { e.rev() }.fix().index() as u64]
                    }
                })
            },
            _ => { place(o, t.locate_with_hint(p, a)); place(o, t.locate_with_hint(Point2::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0), b)) }
        }
        if k % 8 == 0 { whole(o, &t) }
        sound(&t);
    }
    whole(o, &t);
}

pub fn checks() -> Vec<Check> {
    vec![
        check("delaunay.check", |dice, k| safe(dice, k, steps_of), steps_of),
        check("delaunay.bulk_check", steps, |i, o| {
            let mut left = vec![];
            // crate は辺を安定でない並べ替えにかけるので、並びが決まる 20 本までにする。
            let edges = if i.n >> 8 & 1 == 0 { vec![] } else { links(i).into_iter().take(20).collect() };
            let t = Kept::try_bulk_load_cdt(points(i), edges, |[a, b]| left.push([a, b])).unwrap();
            whole(o, &t);
            // 点が 1 つなら、crate は辺をただ捨てる。
            if t.num_vertices() == 1 { left.clear() }
            sorted(o, left.into_iter().map(|[a, b]| a * 10000 + b));
        }),
        check("delaunay.shape_check", |dice, k| safe(dice, k, shapes), shapes),
        check("delaunay.sample_check", steps, |i, o| {
            let t: DelaunayTriangulation<Point2<f64>> = points(i).into_iter().fold(DelaunayTriangulation::new(), |mut t, p| { t.insert(p).unwrap(); t });
            let (natural, linear) = (t.natural_neighbor(), t.barycentric());
            let height = |v: usize| (v * 7919 % 101) as f64;
            let slopes: Vec<[f64; 2]> = t.vertices().map(|v| natural.estimate_gradient(v, |v| height(v.index()))).collect();
            for s in &slopes { exact(o, s[0]); exact(o, s[1]) }
            if t.num_vertices() < 2 { return }
            let mut some = vec![];
            for &x in i.xs.iter().take(60) {
                let (p, q) = (point(i.n, x >> 13), point(i.n, x >> 29));
                for p in [p, Point2::new((p.x + q.x) / 2.0, (p.y + q.y) / 2.0), Point2::new(p.x * 0.75 + q.x * 0.25, p.y * 0.75 + q.y * 0.25)] {
                    linear.get_weights(p, &mut some);
                    shares(o, &some);
                    natural.get_weights(p, &mut some);
                    shares(o, &some);
                    o.near(linear.interpolate(|v| height(v.index()), p).unwrap_or(-1.0) + 100.0);
                    o.near(natural.interpolate(|v| height(v.index()), p).unwrap_or(-1.0) + 100.0);
                    let s = natural.interpolate_gradient(|v| height(v.index()), |v| slopes[v.index()], 1.0, p).unwrap_or(-1.0);
                    if s.is_nan() { o.text("nan") } else { o.near(s + 100.0) }
                }
            }
        }),
        check("delaunay.refine_check", |dice, k| safe(dice, k / 6, refined), refined),
    ]
}

fn spots(i: &Input) -> Vec<Point2<f64>> { i.fs.chunks(2).map(|p| Point2::new(p[0], p[1])).collect() }
/// 0 から 1000 までの正方形の中の点。
fn scattered(count: usize) -> Vec<f64> {
    let mut dice = Dice::new(41);
    (0..2 * count).map(|_| dice.unit() * 1000.0).collect()
}
/// 計測の外で、点の並びを整数で添える。
fn with_queries(fs: Vec<f64>, count: usize) -> Input {
    let mut dice = Dice::new(43);
    Input { fs, xs: (0..2 * count).map(|_| dice.below(1_000_000) as u64).collect(), ..Input::default() }
}
fn ends(count: usize) -> Input {
    let mut i = with_queries(scattered(5000), count);
    i.xs.iter_mut().for_each(|x| *x %= 5000);
    i
}
fn queries(i: &Input) -> Vec<Point2<f64>> { i.xs.chunks(2).map(|p| Point2::new(p[0] as f64 / 1000.0, p[1] as f64 / 1000.0)).collect() }
/// ぎざぎざの輪。
fn ring(count: usize) -> Vec<f64> {
    let mut dice = Dice::new(47);
    (0..count).flat_map(|k| {
        let (turn, far) = (std::f64::consts::TAU * k as f64 / count as f64, 120.0 + 60.0 * dice.unit());
        [turn.cos() * far, turn.sin() * far]
    }).collect()
}
type Plain = DelaunayTriangulation<Point2<f64>>;
type Layered = DelaunayTriangulation<Point2<f64>, (), (), (), spade::HierarchyHintGenerator<f64>>;
fn inserted<T: Triangulation<Vertex = Point2<f64>>>(points: &[Point2<f64>]) -> T {
    let mut t = T::new();
    for &p in points { t.insert(p).unwrap(); }
    t
}
fn mixed(sum: u64, x: usize) -> u64 { (sum ^ x as u64).wrapping_mul(0x100000001b3) }
fn shape_of<T: Triangulation<Vertex = Point2<f64>>>(t: &T) -> u64 {
    t.inner_faces().flat_map(|f| f.vertices()).fold(0, |sum, v| mixed(sum, v.fix().index()))
}
fn located<T: Triangulation<Vertex = Point2<f64>>>(p: &(T, Vec<Point2<f64>>)) -> u64 {
    p.1.iter().fold(0, |sum, &at| mixed(sum, match p.0.locate(at) { PositionInTriangulation::OnFace(f) => f.index(), _ => 0 }))
}

pub fn all() -> Vec<Bench> {
    let grid = || (0..4900).flat_map(|k| [(k % 70) as f64, (k / 70) as f64]).collect();
    vec![
        bench("delaunay.bulk", "spade", "Triangulate 10,000 points at once", Input::floats(scattered(10_000)), |i, t, out| {
            out.num(shape_of(&t.time(&spots(i), |p| Kept::bulk_load_cdt(p.clone(), vec![]).unwrap())));
        }),
        bench("delaunay.grid", "spade", "Triangulate a grid of 70 × 70 points at once", Input::floats(grid()), |i, t, out| {
            out.num(shape_of(&t.time(&spots(i), |p| Kept::bulk_load_cdt(p.clone(), vec![]).unwrap())));
        }),
        bench("delaunay.insert", "spade", "Insert 5,000 points one by one", Input::floats(scattered(5000)), |i, t, out| {
            out.num(shape_of(&t.time(&spots(i), |p| inserted::<Plain>(p))));
        }),
        bench("delaunay.insert_layers", "spade", "The same, with coarser copies that speed up the search", Input::floats(scattered(5000)), |i, t, out| {
            out.num(shape_of(&t.time(&spots(i), |p| inserted::<Layered>(p))));
        }),
        bench("delaunay.remove", "spade", "Remove 1,000 of 5,000 points", Input::floats(scattered(5000)), |i, t, out| {
            out.num(shape_of(&t.time(&inserted::<Plain>(&spots(i)), |t| {
                let mut t = t.clone();
                for k in 0..1000 { t.remove(FixedVertexHandle::from_index(k * 7919 % t.num_vertices())); }
                t
            })));
        }),
        bench("delaunay.locate", "spade", "Find 2,000 points among 5,000", with_queries(scattered(5000), 2000), |i, t, out| {
            out.num(t.time(&(inserted::<Plain>(&spots(i)), queries(i)), located));
        }),
        bench("delaunay.locate_layers", "spade", "The same, with coarser copies", with_queries(scattered(5000), 2000), |i, t, out| {
            out.num(t.time(&(inserted::<Layered>(&spots(i)), queries(i)), located));
        }),
        bench("delaunay.keep", "spade", "Add 200 edges that must stay to 5,000 points", ends(200), |i, t, out| {
            out.num(shape_of(&t.time(&(inserted::<Kept>(&spots(i)), i.xs.clone()), |(t, xs)| {
                let mut t = t.clone();
                for p in xs.chunks(2) { t.try_add_constraint(FixedVertexHandle::from_index(p[0] as usize), FixedVertexHandle::from_index(p[1] as usize)); }
                t
            })));
        }),
        bench("delaunay.lines", "spade", "Everything that 100 lines meet among 5,000 points", with_queries(scattered(5000), 200), |i, t, out| {
            out.num(t.time(&(inserted::<Plain>(&spots(i)), queries(i)), |(t, at)| at.chunks(2).fold(0, |sum, p| {
                LineIntersectionIterator::new(t, p[0], p[1]).fold(sum, |sum, m| mixed(sum, match m {
                    Intersection::EdgeIntersection(e) | Intersection::EdgeOverlap(e) => e.fix().index(),
                    Intersection::VertexIntersection(v) => v.fix().index(),
                }))
            })));
        }),
        bench("delaunay.range", "spade", "The points in 500 circles, 25 of 5,000 in each", with_queries(scattered(5000), 500), |i, t, out| {
            out.num(t.time(&(inserted::<Plain>(&spots(i)), queries(i)), |(t, at)| {
                at.iter().flat_map(|&p| t.get_vertices_in_circle(p, 1600.0)).map(|v| (v.fix().index() * v.fix().index()) as u64).sum()
            }));
        }),
        bench("delaunay.natural", "spade", "Natural neighbour interpolation at 2,000 points among 5,000", with_queries(scattered(5000), 2000), |i, t, out| {
            out.float(t.time(&(inserted::<Plain>(&spots(i)), queries(i)), |(t, at)| {
                let natural = t.natural_neighbor();
                at.iter().map(|&p| natural.interpolate(|v| (v.fix().index() * 7919 % 101) as f64, p).unwrap_or(0.0)).fold(0.0, |a, b| a + b)
            }));
        }),
        bench("delaunay.refine", "spade", "A mesh of about 3,000 triangles in a ring of 200 corners, no angle below 30°", Input::floats(ring(200)), |i, t, out| {
            out.num(shape_of(&t.time(&spots(i), |p| {
                let mut t = Kept::new();
                t.add_constraint_edges(p.iter().copied(), true).unwrap();
                t.refine(RefinementParameters::new().with_angle_limit(AngleLimit::from_deg(30.0)).with_max_allowed_area(40.0).exclude_outer_faces(true).with_max_additional_vertices(100_000));
                t
            })));
        }),
    ]
}
