use super::*;
fn ratio(x: usize, y: usize) -> f64 {
    x as f64 / y.max(1) as f64
}
pub const GROUPS: [&str; 3] = ["Topology", "Sharing", "Impact"];
pub type Dataset = Graph;
pub fn names(data: &Dataset) -> Vec<String> {
    data.names.clone()
}
fn metrics(data: &Dataset, i: usize) -> Vec<(&'static str, &'static str, f64)> {
    let n = data.names.len();
    let walk = |links: &[Vec<usize>]| {
        let mut dist = vec![usize::MAX; n];
        dist[i] = 0;
        let mut queue = std::collections::VecDeque::from([i]);
        while let Some(x) = queue.pop_front() {
            for &y in &links[x] {
                if dist[y] == usize::MAX {
                    dist[y] = dist[x] + 1;
                    queue.push_back(y)
                }
            }
        }
        dist
    };
    let down = walk(&data.deps);
    let up = walk(&data.users);
    let inside = |j: usize| down[j] != usize::MAX;
    let d: Vec<_> = (0..n).filter(|&j| j != i && inside(j)).collect();
    let u: Vec<_> = (0..n).filter(|&j| j != i && up[j] != usize::MAX).collect();
    let out = |j: usize| data.deps[j].len();
    let inc = |j: usize| data.users[j].len();
    let direct = &data.deps[i];
    let edges = d.iter().map(|&j| out(j)).sum::<usize>() + out(i);
    let mut layers = vec![0; n + 1];
    for &j in &d {
        layers[down[j]] += 1
    }
    let count = |v: &[usize], f: &dyn Fn(usize) -> bool| v.iter().filter(|&&j| f(j)).count();
    let external = |j: usize| data.users[j].iter().any(|&k| !inside(k));
    let mut component = std::collections::HashSet::from([i]);
    let mut stack = vec![i];
    while let Some(j) = stack.pop() {
        for &k in data.users[j].iter().chain(&data.deps[j]) {
            if component.insert(k) {
                stack.push(k)
            }
        }
    }
    let version = |j: usize| data.names[j].split_whitespace().next().unwrap_or("");
    let mut versions = std::collections::HashMap::new();
    for &j in d.iter().chain([&i]) {
        *versions.entry(version(j)).or_insert(0usize) += 1;
    }

    vec![
        (
            "Topology",
            "Indirect only",
            (count(&d, &|j| down[j] > 1)) as f64,
        ),
        (
            "Topology",
            "Deepest shortest path",
            (d.iter().map(|&j| down[j]).max().unwrap_or(0)) as f64,
        ),
        (
            "Topology",
            "Mean dependency hops",
            (ratio(d.iter().map(|&j| down[j]).sum(), d.len())),
        ),
        (
            "Topology",
            "Peak layer width",
            (*layers.iter().max().unwrap()) as f64,
        ),
        ("Topology", "Subgraph edges", (edges) as f64),
        (
            "Topology",
            "Extra edges beyond tree",
            (edges - d.len()) as f64,
        ),
        (
            "Topology",
            "Reachable leaves",
            (count(&d, &|j| out(j) == 0)) as f64,
        ),
        (
            "Topology",
            "Branching dependencies",
            (count(&d, &|j| out(j) > 1)) as f64,
        ),
        (
            "Topology",
            "Largest child fanout",
            (d.iter().map(|&j| out(j)).max().unwrap_or(0)) as f64,
        ),
        (
            "Topology",
            "Dependency coverage %",
            (100. * ratio(d.len(), n - 1)),
        ),
        (
            "Sharing",
            "Direct leaves",
            (count(direct, &|j| out(j) == 0)) as f64,
        ),
        (
            "Sharing",
            "Exclusive direct imports",
            (count(direct, &|j| inc(j) == 1)) as f64,
        ),
        (
            "Sharing",
            "Shared inside subtree",
            (count(&d, &|j| {
                data.users[j].iter().filter(|&&k| inside(k)).count() > 1
            })) as f64,
        ),
        (
            "Sharing",
            "Imported from outside",
            (count(&d, &external)) as f64,
        ),
        (
            "Sharing",
            "Outside import edges",
            (d.iter()
                .map(|&j| data.users[j].iter().filter(|&&k| !inside(k)).count())
                .sum::<usize>()) as f64,
        ),
        (
            "Sharing",
            "Private dependencies",
            (count(&d, &|j| !external(j))) as f64,
        ),
        (
            "Sharing",
            "Also imported transitively",
            (count(direct, &|j| {
                data.users[j].iter().any(|&k| inside(k) && k != i)
            })) as f64,
        ),
        ("Sharing", "Distinct crate names", (versions.len()) as f64),
        (
            "Sharing",
            "Extra version slots",
            (d.len() + 1 - versions.len()) as f64,
        ),
        (
            "Sharing",
            "Most versions per name",
            (*versions.values().max().unwrap()) as f64,
        ),
        (
            "Impact",
            "Indirect consumers only",
            (count(&u, &|j| up[j] > 1)) as f64,
        ),
        (
            "Impact",
            "Affected roots",
            (count(&u, &|j| inc(j) == 0)) as f64,
        ),
        (
            "Impact",
            "Farthest consumer hops",
            (u.iter().map(|&j| up[j]).max().unwrap_or(0)) as f64,
        ),
        (
            "Impact",
            "Consumer coverage %",
            (100. * ratio(u.len(), n - 1)),
        ),
        (
            "Impact",
            "Single-import consumers",
            (count(&data.users[i], &|j| out(j) == 1)) as f64,
        ),
        ("Impact", "Cycle peers", (count(&u, &inside)) as f64),
        (
            "Impact",
            "Self references",
            (count(direct, &|j| j == i)) as f64,
        ),
        ("Impact", "Weak component size", (component.len()) as f64),
        (
            "Impact",
            "Disconnected packages",
            (n - component.len()) as f64,
        ),
        (
            "Impact",
            "Sibling branches outside reach",
            (component
                .iter()
                .filter(|&&j| !inside(j) && up[j] == usize::MAX)
                .count()) as f64,
        ),
    ]
}
pub fn compare(data: &Dataset, left: usize, right: usize) -> Result<Vec<Row>, String> {
    let len = data.names.len();
    if left >= len || right >= len {
        return Err("Entry index out of bounds".into());
    }
    Ok(metrics(data, left)
        .into_iter()
        .zip(metrics(data, right))
        .map(|((group, title, a), (_, _, b))| Row { group, title, a, b })
        .collect())
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub group: &'static str,
    pub title: &'static str,
    pub a: f64,
    pub b: f64,
}
impl Row {
    pub fn delta(&self) -> f64 {
        self.b - self.a
    }
    pub fn relative(&self) -> f64 {
        self.delta() * 100. / self.a.abs()
    }
    pub fn valid(&self) -> bool {
        self.a.is_finite() && self.b.is_finite()
    }
}
pub fn display(x: f64) -> String {
    if !x.is_finite() {
        return "N/A".into();
    }
    if x == 0. {
        return "0".into();
    }
    if x.abs() < 0.0001 || x.abs() >= 1e8 {
        return format!("{x:.4e}");
    }
    format!("{x:.5}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}
#[derive(Default, Clone)]
pub struct View {
    pub left: usize,
    pub right: usize,
    pub query: String,
    pub omit: String,
    pub group: String,
    pub mode: usize,
    pub order: usize,
    pub threshold: f64,
    pub limit: usize,
    pub stars: Vec<String>,
    pub only: bool,
}
impl View {
    pub fn swap(&mut self) {
        std::mem::swap(&mut self.left, &mut self.right)
    }
    pub fn star(&mut self, title: &str) {
        if self.stars.iter().any(|s| s == title) {
            self.stars.retain(|s| s != title)
        } else {
            self.stars.push(title.into())
        }
    }
    pub fn reset(&mut self) {
        *self = Self {
            left: self.left,
            right: self.right,
            stars: std::mem::take(&mut self.stars),
            ..Default::default()
        }
    }
    pub fn select(&self, mut rows: Vec<Row>) -> Vec<Row> {
        let q = self.query.to_lowercase();
        let omit = self.omit.to_lowercase();
        rows.retain(|r| {
            let label = r.title.to_lowercase();
            (self.group.is_empty() || self.group == r.group)
                && q.split_whitespace().all(|s| label.contains(s))
                && !omit.split_whitespace().any(|s| label.contains(s))
                && (!self.only || self.stars.iter().any(|s| s == r.title))
                && (self.threshold <= 0.
                    || r.relative().abs() >= self.threshold && r.relative().is_finite())
                && match self.mode {
                    1 => r.valid() && r.delta() != 0.,
                    2 => r.valid() && r.delta() > 0.,
                    3 => r.valid() && r.delta() < 0.,
                    4 => !r.valid(),
                    _ => true,
                }
        });
        match self.order {
            1 => rows.sort_by_key(|r| r.title),
            2 => rows.sort_by(|a, b| {
                let magnitude = |r: &Row| {
                    if r.relative().is_finite() {
                        r.relative().abs()
                    } else {
                        -1.
                    }
                };
                magnitude(b).total_cmp(&magnitude(a))
            }),
            _ => (),
        }
        if self.limit > 0 {
            rows.truncate(self.limit)
        }
        rows
    }
}
pub fn report_rows(rows: &[Row], left: &str, right: &str, markdown: bool) -> String {
    let clean = |s: &str| {
        let flat = s.replace(['\r', '\n', '\t'], " ");
        if markdown {
            flat.replace('\\', "\\\\")
                .replace('|', "\\|")
                .replace('<', "&lt;")
        } else {
            let prefix = if flat.trim_start().starts_with(['=', '+', '-', '@']) {
                "'"
            } else {
                ""
            };
            format!("\"{prefix}{}\"", flat.replace('"', "\"\""))
        }
    };
    let a = clean(left);
    let b = clean(right);
    let mut out = if markdown {
        format!(
            "| Group | Metric | {a} | {b} | B - A | Change % |\n|---|---|---:|---:|---:|---:|\n"
        )
    } else {
        format!("Group,Metric,{a},{b},B - A,Change %\n")
    };
    for r in rows {
        let values = [
            clean(r.group),
            clean(r.title),
            display(r.a),
            display(r.b),
            display(r.delta()),
            display(r.relative()),
        ];
        if markdown {
            out.push_str(&format!("| {} |\n", values.join(" | ")))
        } else {
            out.push_str(&values.join(","));
            out.push('\n')
        }
    }
    out
}

pub fn from_file(
    input: &str,
    left: usize,
    right: usize,
    gate: Option<(usize, f64)>,
) -> Result<String, String> {
    let data = Graph::parse(input)?;
    let rows = compare(&data, left, right)?;
    if let Some((id, max)) = gate {
        let row = rows.get(id.wrapping_sub(1)).ok_or("Metric must be 1..30")?;
        if !row.b.is_finite() || !max.is_finite() || row.b > max {
            return Err(format!(
                "{} = {} exceeds ceiling or is undefined",
                row.title,
                display(row.b)
            ));
        }
    }
    let items = names(&data);
    Ok(report_rows(&rows, &items[left], &items[right], false))
}
pub fn cli() -> Result<bool, String> {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--compare")) {
        return Ok(false);
    }
    let usage = "--compare FILE A B [METRIC MAX] (1-based)";
    let file = args.next().ok_or(usage)?;
    let args: Vec<_> = args.map(|s| s.to_string_lossy().into_owned()).collect();
    let idx = |s: &str| {
        s.parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .ok_or(usage)
    };
    let gate = match args.len() {
        2 => None,
        4 => Some((
            args[2].parse().map_err(|_| usage)?,
            args[3].parse().map_err(|_| usage)?,
        )),
        _ => return Err(usage.into()),
    };
    let input = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    print!(
        "{}",
        from_file(&input, idx(&args[0])?, idx(&args[1])?, gate)?
    );
    Ok(true)
}
#[cfg(test)]
mod checks {
    use super::*;
    const INPUT: &str = r#"[[package]]
name="a"
version="1.0.0"
dependencies=["b","c","d"]
[[package]]
name="b"
version="1.0.0"
dependencies=["d","e"]
[[package]]
name="c"
version="1.0.0"
dependencies=["d"]
[[package]]
name="d"
version="1.0.0"
dependencies=[]
[[package]]
name="e"
version="1.0.0"
dependencies=["f"]
[[package]]
name="f"
version="1.0.0"
dependencies=[]
[[package]]
name="g"
version="1.0.0"
dependencies=["a","b"]
[[package]]
name="h"
version="1.0.0"
dependencies=["g"]
[[package]]
name="i"
version="1.0.0"
dependencies=[]"#;
    fn pick(v: &View) -> Vec<&'static str> {
        v.select(vec![
            Row {
                group: "A",
                title: "Wall Speed",
                a: 4.,
                b: 5.,
            },
            Row {
                group: "A",
                title: "Cost",
                a: 1.,
                b: 1.,
            },
            Row {
                group: "B",
                title: "Loss",
                a: 2.,
                b: 1.,
            },
            Row {
                group: "B",
                title: "Idle",
                a: f64::NAN,
                b: 1.,
            },
        ])
        .iter()
        .map(|r| r.title)
        .collect()
    }
    #[test]
    fn check_1_indirect_only() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[0].a;
        assert!((x - (2_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_2_deepest_shortest_path() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[1].a;
        assert!((x - (3_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_3_mean_dependency_hops() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[2].a;
        assert!((x - (1.6_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_4_peak_layer_width() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[3].a;
        assert!((x - (3_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_5_subgraph_edges() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[4].a;
        assert!((x - (7_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_6_extra_edges_beyond_tree() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[5].a;
        assert!((x - (2_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_7_reachable_leaves() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[6].a;
        assert!((x - (2_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_8_branching_dependencies() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[7].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_9_largest_child_fanout() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[8].a;
        assert!((x - (2_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_10_dependency_coverage() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[9].a;
        assert!((x - (62.5_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_11_direct_leaves() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[10].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_12_exclusive_direct_imports() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[11].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_13_shared_inside_subtree() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[12].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_14_imported_from_outside() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[13].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_15_outside_import_edges() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[14].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_16_private_dependencies() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[15].a;
        assert!((x - (4_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_17_also_imported_transitively() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[16].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_18_distinct_crate_names() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[17].a;
        assert!((x - (6_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_19_extra_version_slots() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[18].a;
        assert!((x - (0_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_20_most_versions_per_name() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[19].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_21_indirect_consumers_only() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[20].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_22_affected_roots() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[21].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_23_farthest_consumer_hops() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[22].a;
        assert!((x - (2_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_24_consumer_coverage() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[23].a;
        assert!((x - (25_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_25_single_import_consumers() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[24].a;
        assert!((x - (0_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_26_cycle_peers() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[25].a;
        assert!((x - (0_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_27_self_references() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[26].a;
        assert!((x - (0_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_28_weak_component_size() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[27].a;
        assert!((x - (8_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_29_disconnected_packages() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[28].a;
        assert!((x - (1_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_30_sibling_branches_outside_reach() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        let x = rows[29].a;
        assert!((x - (0_f64)).abs() < 0.000001, "{x}");
        Ok(())
    }
    #[test]
    fn check_31_compare_two_entries() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        assert_eq!(rows.len(), 30);
        assert_ne!(rows[0].a.to_bits(), rows[0].b.to_bits());
        Ok(())
    }
    #[test]
    fn check_32_swap_baseline_and_candidate() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.swap();
        assert_eq!((v.left, v.right), (1, 0));
        Ok(())
    }
    #[test]
    fn check_33_multi_word_search() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.query = "WALL speed".into();
        assert_eq!(pick(&v), ["Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_34_exclude_multiple_keywords() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.omit = "wall loss".into();
        assert_eq!(pick(&v), ["Cost", "Idle"]);
        Ok(())
    }
    #[test]
    fn check_35_category_isolation() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.group = "B".into();
        assert_eq!(pick(&v), ["Loss", "Idle"]);
        Ok(())
    }
    #[test]
    fn check_36_differences_only() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 1;
        assert_eq!(pick(&v), ["Wall Speed", "Loss"]);
        Ok(())
    }
    #[test]
    fn check_37_increase_detection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 2;
        assert_eq!(pick(&v), ["Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_38_decrease_detection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 3;
        assert_eq!(pick(&v), ["Loss"]);
        Ok(())
    }
    #[test]
    fn check_39_undefined_input_audit() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.mode = 4;
        assert_eq!(pick(&v), ["Idle"]);
        Ok(())
    }
    #[test]
    fn check_40_minimum_relative_change() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.threshold = 40.;
        assert_eq!(pick(&v), ["Loss"]);
        Ok(())
    }
    #[test]
    fn check_41_alphabetic_index() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.order = 1;
        assert_eq!(pick(&v), ["Cost", "Idle", "Loss", "Wall Speed"]);
        Ok(())
    }
    #[test]
    fn check_42_rank_by_absolute_relative_change() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.order = 2;
        assert_eq!(pick(&v)[0], "Loss");
        Ok(())
    }
    #[test]
    fn check_43_top_n_report() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.limit = 2;
        assert_eq!(pick(&v), ["Wall Speed", "Cost"]);
        Ok(())
    }
    #[test]
    fn check_44_metric_bookmarks() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Idle");
        assert_eq!(v.stars.len(), 1);
        v.star("Idle");
        assert!(v.stars.is_empty());
        Ok(())
    }
    #[test]
    fn check_45_focus_on_bookmarked_measures() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Cost");
        v.only = true;
        assert_eq!(pick(&v), ["Cost"]);
        Ok(())
    }
    #[test]
    fn check_46_reset_filters_preserving_selection() -> Result<(), String> {
        let mut v = View {
            right: 1,
            ..Default::default()
        };
        v.star("Cost");
        v.mode = 1;
        v.limit = 1;
        v.reset();
        assert_eq!((pick(&v).len(), v.right, v.stars.len()), (4, 1, 1));
        Ok(())
    }
    #[test]
    fn check_47_csv_report_with_escaped_names() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        assert!(report_rows(&rows, "=x", "a,b", false).contains("\"'=x\",\"a,b\""));
        Ok(())
    }
    #[test]
    fn check_48_markdown_comparison_table() -> Result<(), String> {
        let rows = compare(&Graph::parse(INPUT)?, 0, 1)?;

        assert!(report_rows(&rows, "a|b", "c", true).contains("a\\|b"));
        Ok(())
    }
    #[test]
    fn check_49_cli_file_comparison() -> Result<(), String> {
        assert_eq!(from_file(INPUT, 0, 1, None)?.lines().count(), 31);
        Ok(())
    }
    #[test]
    fn check_50_ci_absolute_ceiling_by_metric_number() -> Result<(), String> {
        assert!(from_file(INPUT, 0, 1, Some((1, -1.))).is_err());
        assert!(from_file(INPUT, 0, 1, Some((1, 1e9))).is_ok());
        Ok(())
    }
    #[test]
    fn invalid_selection() {
        assert!(compare(&Graph::parse(INPUT).unwrap(), usize::MAX, 0).is_err());
        assert!(from_file("", 0, 1, None).is_err());
    }
}
#[cfg(test)]
#[test]
fn boundary_case() {
    let data=Graph::parse("[[package]]\nname='a'\nversion='1'\ndependencies=['b']\n[[package]]\nname='b'\nversion='1'\ndependencies=['a']").unwrap();
    let rows = compare(&data, 0, 1).unwrap();
    assert_eq!(rows[25].a, 1.);
    assert_eq!(rows[27].b, 2.);
}
