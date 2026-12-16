use std::collections::{HashMap, HashSet};
pub const SAMPLE: &str = include_str!("../examples/studio.lock");
pub struct Graph {
    pub names: Vec<String>,
    pub deps: Vec<Vec<usize>>,
    pub users: Vec<Vec<usize>>,
    pub unresolved: usize,
    pub duplicates: usize,
}
impl Graph {
    pub fn parse(s: &str) -> Result<Self, String> {
        let t = s.parse::<toml::Table>().map_err(|e| e.to_string())?;
        let entries = t
            .get("package")
            .and_then(|v| v.as_array())
            .ok_or("Expected [[package]] in Cargo.lock")?;
        if entries.is_empty() {
            return Err("Empty package list".into());
        }
        let mut names = vec![];
        let mut index: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, v) in entries.iter().enumerate() {
            let get = |k: &str| v.get(k).and_then(|x| x.as_str());
            let name = get("name").ok_or("Missing package name")?;
            let label = format!("{} {}", name, get("version").ok_or("Missing version")?);
            index.entry(name.into()).or_default().push(i);
            index.entry(label.clone()).or_default().push(i);
            if let Some(src) = get("source") {
                index.entry(format!("{label} ({src})")).or_default().push(i);
            }
            names.push(label);
        }
        let duplicates = index
            .iter()
            .filter(|(k, v)| !k.contains(' ') && v.len() > 1)
            .count();
        let mut deps = vec![vec![]; names.len()];
        let mut users = deps.clone();
        let mut unresolved = 0;
        for (i, v) in entries.iter().enumerate() {
            if let Some(list) = v.get("dependencies") {
                for d in list.as_array().ok_or("Invalid dependency list")? {
                    let key = d.as_str().ok_or("Invalid dependency reference")?;
                    if let Some([j]) = index.get(key).map(Vec::as_slice) {
                        deps[i].push(*j);
                        users[*j].push(i)
                    } else {
                        unresolved += 1
                    }
                }
            }
        }
        Ok(Self {
            names,
            deps,
            users,
            unresolved,
            duplicates,
        })
    }
    pub fn closure(&self, i: usize) -> usize {
        let mut seen = HashSet::new();
        let mut stack = vec![i];
        while let Some(n) = stack.pop() {
            if seen.insert(n) {
                stack.extend(&self.deps[n])
            }
        }
        seen.len() - 1
    }
    pub fn root(&self) -> usize {
        (0..self.names.len())
            .filter(|i| self.users[*i].is_empty())
            .max_by_key(|i| self.deps[*i].len())
            .unwrap_or(0)
    }
    pub fn dot(&self) -> String {
        let mut out = String::from("digraph dependencies {\n  rankdir=LR;\n");
        for (i, n) in self.names.iter().enumerate() {
            out += &format!("  n{i} [label={:?}];\n", n);
            for j in &self.deps[i] {
                out += &format!("  n{i} -> n{j};\n")
            }
        }
        out + "}\n"
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graph() {
        let g = Graph::parse(SAMPLE).unwrap();
        assert_eq!(g.closure(g.root()), 11);
        assert_eq!(g.users[9].len(), 5);
        assert!(g.dot().contains("n0 -> n1"))
    }
    #[test]
    fn ambiguous() {
        let g = Graph::parse(&format!("{SAMPLE}\n[[package]]\nname='math'\nversion='2'")).unwrap();
        assert_eq!(g.unresolved, 5);
        assert_eq!(g.duplicates, 1)
    }
    #[test]
    fn invalid() {
        assert!(Graph::parse("bad").is_err())
    }
    #[test]
    fn real() {
        let g = Graph::parse(include_str!("../Cargo.lock")).unwrap();
        assert_eq!(g.unresolved, 0);
        assert!(g.names.len() > 100)
    }
}
impl Graph {
    pub fn path(&self, start: usize, end: usize) -> Option<Vec<usize>> {
        let mut parent = vec![None; self.names.len()];
        let mut q = std::collections::VecDeque::from([start]);
        parent[start] = Some(start);
        while let Some(i) = q.pop_front() {
            if i == end {
                let mut path = vec![end];
                let mut n = end;
                while n != start {
                    n = parent[n]?;
                    path.push(n)
                }
                path.reverse();
                return Some(path);
            }
            for &j in &self.deps[i] {
                if parent[j].is_none() {
                    parent[j] = Some(i);
                    q.push_back(j)
                }
            }
        }
        None
    }
}
#[test]
fn shortest_path() {
    let g = Graph::parse(SAMPLE).unwrap();
    assert_eq!(g.path(0, 9), Some(vec![0, 9]));
    assert_eq!(g.path(9, 0), None);
}
pub mod compare;
