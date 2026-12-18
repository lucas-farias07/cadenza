//! The explorer tree (solution > project > folders > files) as plain data, with expand state.
//! Views draw `rows()`; nothing here knows about the UI.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use crate::solution::Solution;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Solution,
    Project,
    /// A project that could not be read; `Row::error` says why.
    BrokenProject,
    Folder,
    File,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub depth: usize,
    pub kind: Kind,
    pub name: String,
    /// The file to open for `File`; the folder or project path otherwise.
    pub path: PathBuf,
    pub expanded: bool,
    pub error: Option<String>,
}

struct Node {
    kind: Kind,
    name: String,
    path: PathBuf,
    error: Option<String>,
    children: Vec<Node>,
}

pub struct Explorer {
    root: Node,
    /// Collapsed state is the default below the solution; this holds what the user opened.
    expanded: HashSet<PathBuf>,
}

impl Explorer {
    pub fn new(solution: &Solution) -> Self {
        let mut children = Vec::new();
        for p in &solution.projects {
            let dir = p.path.parent().unwrap_or(Path::new(""));
            let mut node = Node {
                kind: Kind::Project,
                name: p.name.clone(),
                path: p.path.clone(),
                error: None,
                children: Vec::new(),
            };
            // A file outside the project folder (a linked file) sits directly under the project.
            let mut files: Vec<(&Path, &PathBuf)> = p
                .files
                .iter()
                .map(|f| {
                    let rel = f
                        .strip_prefix(dir)
                        .ok()
                        .or_else(|| f.file_name().map(Path::new))
                        .unwrap_or(f);
                    (rel, f)
                })
                .collect();
            // Sorted, so a folder's files are adjacent and `insert` only looks at the last child.
            files.sort();
            for (rel, f) in files {
                insert(&mut node, dir, rel, f);
            }
            sort(&mut node);
            children.push(node);
        }
        for (path, msg) in &solution.failed {
            children.push(Node {
                kind: Kind::BrokenProject,
                name: path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default(),
                path: path.clone(),
                error: Some(msg.clone()),
                children: Vec::new(),
            });
        }
        let name = solution
            .path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let root = Node {
            kind: Kind::Solution,
            name,
            path: solution.path.clone(),
            error: None,
            children,
        };
        Self {
            expanded: HashSet::from([root.path.clone()]),
            root,
        }
    }

    pub fn toggle(&mut self, path: &Path) {
        if !self.expanded.remove(path) {
            self.expanded.insert(path.to_path_buf());
        }
    }

    /// The visible rows, top to bottom.
    pub fn rows(&self) -> Vec<Row> {
        let mut out = Vec::new();
        self.walk(&self.root, 0, &mut out);
        out
    }

    fn walk(&self, n: &Node, depth: usize, out: &mut Vec<Row>) {
        let expanded = self.expanded.contains(&n.path);
        out.push(Row {
            depth,
            kind: n.kind,
            name: n.name.clone(),
            path: n.path.clone(),
            expanded,
            error: n.error.clone(),
        });
        if expanded {
            for c in &n.children {
                self.walk(c, depth + 1, out);
            }
        }
    }
}

fn insert(parent: &mut Node, dir: &Path, rel: &Path, full: &Path) {
    let mut comps = rel.components();
    let Some(first) = comps.next() else { return };
    let rest = comps.as_path();
    let name = first.as_os_str().to_string_lossy().into_owned();
    if rest.as_os_str().is_empty() {
        parent.children.push(Node {
            kind: Kind::File,
            name,
            path: full.to_path_buf(),
            error: None,
            children: Vec::new(),
        });
        return;
    }
    let folder_path = dir.join(&name);
    let at = match parent
        .children
        .last()
        .is_some_and(|c| c.kind == Kind::Folder && c.path == folder_path)
    {
        true => parent.children.len() - 1,
        false => {
            parent.children.push(Node {
                kind: Kind::Folder,
                name,
                path: folder_path.clone(),
                error: None,
                children: Vec::new(),
            });
            parent.children.len() - 1
        }
    };
    insert(&mut parent.children[at], &folder_path, rest, full);
}

/// Folders first, then files, each alphabetical (case-insensitive).
fn sort(n: &mut Node) {
    let mut by_name: BTreeMap<(bool, String, String), Node> = BTreeMap::new();
    for mut c in std::mem::take(&mut n.children) {
        sort(&mut c);
        by_name.insert(
            (
                c.kind != Kind::Folder,
                c.name.to_lowercase(),
                // Two linked files can share a name: the path keeps both.
                format!("{}\0{}", c.name, c.path.display()),
            ),
            c,
        );
    }
    n.children = by_name.into_values().collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::Project;

    fn solution() -> Solution {
        let f = |s: &str| PathBuf::from(format!("/r/Api/{s}"));
        Solution {
            path: "/r/Shop.slnx".into(),
            projects: vec![Project {
                name: "Api".into(),
                path: "/r/Api/Api.csproj".into(),
                target_frameworks: vec!["net10.0".into()],
                lang_version: None,
                files: vec![
                    f("Program.cs"),
                    f("Services/Order.cs"),
                    f("Services/Deep/X.cs"),
                ],
            }],
            failed: vec![("/r/Bad/Bad.csproj".into(), "NETSDK1045".into())],
        }
    }

    fn names(e: &Explorer) -> Vec<(usize, String)> {
        e.rows().into_iter().map(|r| (r.depth, r.name)).collect()
    }

    #[test]
    fn explorer_starts_with_solution_open_and_projects_collapsed() {
        let e = Explorer::new(&solution());
        assert_eq!(
            names(&e),
            [
                (0, "Shop.slnx".into()),
                (1, "Api".into()),
                (1, "Bad".into())
            ]
        );
        assert_eq!(e.rows()[2].kind, Kind::BrokenProject);
        assert_eq!(e.rows()[2].error.as_deref(), Some("NETSDK1045"));
    }

    #[test]
    fn explorer_expands_folders_first_then_files() {
        let mut e = Explorer::new(&solution());
        e.toggle(Path::new("/r/Api/Api.csproj"));
        e.toggle(Path::new("/r/Api/Services"));
        assert_eq!(
            names(&e),
            [
                (0, "Shop.slnx".into()),
                (1, "Api".into()),
                (2, "Services".into()),
                (3, "Deep".into()),
                (3, "Order.cs".into()),
                (2, "Program.cs".into()),
                (1, "Bad".into()),
            ]
        );
        e.toggle(Path::new("/r/Api/Services"));
        assert_eq!(e.rows().len(), 5);
    }

    #[test]
    fn explorer_keeps_names_that_differ_only_by_case_and_linked_files() {
        let mut sol = solution();
        sol.projects[0].files = vec![
            "/r/Api/A.cs".into(),
            "/r/Api/a.cs".into(),
            "/elsewhere/Linked.cs".into(),
        ];
        let mut e = Explorer::new(&sol);
        e.toggle(Path::new("/r/Api/Api.csproj"));
        let n: Vec<_> = names(&e).into_iter().map(|(_, n)| n).collect();
        assert_eq!(n, ["Shop.slnx", "Api", "A.cs", "a.cs", "Linked.cs", "Bad"]);
    }

    #[test]
    fn explorer_keeps_two_linked_files_with_the_same_name() {
        let mut sol = solution();
        sol.projects[0].files = vec!["/x/Same.cs".into(), "/y/Same.cs".into()];
        let mut e = Explorer::new(&sol);
        e.toggle(Path::new("/r/Api/Api.csproj"));
        let n: Vec<_> = names(&e).into_iter().map(|(_, n)| n).collect();
        assert_eq!(n, ["Shop.slnx", "Api", "Same.cs", "Same.cs", "Bad"]);
    }
}
