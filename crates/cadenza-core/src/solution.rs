//! Solutions and projects, read only through the `dotnet` CLI (`dotnet sln list`,
//! `dotnet msbuild -getItem/-getProperty`): no hand parsing of .sln, .slnx or project files.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::io::{ProcessRunner, ProcessSpec};
use crate::services::SolutionService;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub name: String,
    pub path: PathBuf,
    /// One entry, or several for a multi-targeting project (`net8.0`, `net10.0`).
    pub target_frameworks: Vec<String>,
    /// The project's `LangVersion`, only if it sets one.
    pub lang_version: Option<String>,
    /// Absolute paths of source and other project files (sorted).
    pub files: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Solution {
    pub path: PathBuf,
    pub projects: Vec<Project>,
    /// Projects that could not be read; the rest still load. (project path, dotnet's message)
    pub failed: Vec<(PathBuf, String)>,
}

#[derive(Debug)]
pub enum SolutionError {
    /// `dotnet` is not installed or not on PATH.
    DotnetMissing,
    /// `dotnet` ran and said no (message is dotnet's own, trimmed).
    Dotnet(String),
    Io(io::Error),
}

/// Solution reading through the `dotnet` CLI.
pub struct Dotnet<R: ProcessRunner> {
    runner: R,
}

impl<R: ProcessRunner> Dotnet<R> {
    pub fn new(runner: R) -> Self {
        Self { runner }
    }

    fn dotnet(&self, args: &[&str], cwd: &Path) -> Result<String, SolutionError> {
        let spec = ProcessSpec {
            program: "dotnet".into(),
            args: args.iter().map(|a| a.to_string()).collect(),
            cwd: Some(cwd.to_path_buf()),
            // Never start a first-run banner, telemetry prompt or interactive step.
            env: vec![
                ("DOTNET_NOLOGO".into(), "1".into()),
                ("DOTNET_CLI_TELEMETRY_OPTOUT".into(), "1".into()),
            ],
            timeout: Some(Duration::from_secs(120)),
        };
        match self.runner.run(&spec) {
            Ok(o) if o.status == Some(0) => Ok(o.stdout),
            Ok(o) => Err(SolutionError::Dotnet(first_lines(&format!(
                "{}{}",
                o.stdout, o.stderr
            )))),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Err(SolutionError::DotnetMissing),
            Err(e) => Err(SolutionError::Io(e)),
        }
    }
}

impl<R: ProcessRunner> Dotnet<R> {
    /// The SDK `dotnet` would use here (`dotnet --version`).
    pub fn sdk_version(&self) -> Result<String, SolutionError> {
        Ok(self
            .dotnet(&["--version"], Path::new("."))?
            .trim()
            .to_string())
    }
}

impl Project {
    /// "C# 14" for a C# file: the project's own `LangVersion`, else the default for its newest
    /// target framework. None for other files, or a framework newer than this table knows.
    pub fn csharp_label(&self, file: &Path) -> Option<String> {
        if file.extension()? != "cs" {
            return None;
        }
        if let Some(v) = &self.lang_version
            && v != "default"
        {
            // The SDK itself sets LangVersion (e.g. "14.0"); show it without a trailing ".0".
            return Some(format!("C# {}", v.strip_suffix(".0").unwrap_or(v)));
        }
        let newest = self
            .target_frameworks
            .iter()
            .filter_map(|t| default_csharp(t))
            .max()?;
        Some(format!(
            "C# {}{}",
            newest / 10,
            if newest % 10 == 0 {
                String::new()
            } else {
                format!(".{}", newest % 10)
            }
        ))
    }
}

/// Default C# version times ten (so 7.3 is 73), from Microsoft's documented defaults.
fn default_csharp(tfm: &str) -> Option<u32> {
    let tfm = tfm.split('-').next()?; // drop "-windows" and similar
    if let Some(v) = tfm.strip_prefix("netcoreapp") {
        return Some(if v.starts_with('3') { 80 } else { 73 });
    }
    if let Some(v) = tfm.strip_prefix("netstandard") {
        return Some(if v == "2.1" { 80 } else { 73 });
    }
    let v = tfm.strip_prefix("net")?;
    if !v.contains('.') {
        return Some(73); // .NET Framework: net48, net472, ...
    }
    match v.split('.').next()?.parse::<u32>().ok()? {
        m @ 5..=10 => Some((m + 4) * 10),
        _ => None,
    }
}

fn first_lines(s: &str) -> String {
    s.lines()
        .filter(|l| !l.trim().is_empty())
        .take(4)
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Deserialize)]
struct Eval {
    #[serde(rename = "Properties")]
    properties: Props,
    #[serde(rename = "Items", default)]
    items: Items,
}
#[derive(Deserialize)]
struct Props {
    #[serde(rename = "TargetFramework", default)]
    target_framework: String,
    #[serde(rename = "TargetFrameworks", default)]
    target_frameworks: String,
    #[serde(rename = "LangVersion", default)]
    lang_version: String,
}
#[derive(Deserialize, Default)]
struct Items {
    #[serde(flatten)]
    by_kind: std::collections::HashMap<String, Vec<Item>>,
}
#[derive(Deserialize)]
struct Item {
    #[serde(rename = "FullPath")]
    full_path: String,
}

fn parse_project(path: &Path, json: &str) -> Result<Project, SolutionError> {
    // Anything printed before the JSON (a banner, a warning) is skipped.
    let json = json.find('{').map_or(json, |i| &json[i..]);
    let eval: Eval = serde_json::from_str(json)
        .map_err(|e| SolutionError::Dotnet(format!("unreadable msbuild output: {e}")))?;
    let list = if eval.properties.target_frameworks.is_empty() {
        &eval.properties.target_framework
    } else {
        &eval.properties.target_frameworks
    };
    let files: BTreeSet<PathBuf> = eval
        .items
        .by_kind
        .values()
        .flatten()
        .map(|i| PathBuf::from(&i.full_path))
        .collect();
    Ok(Project {
        name: path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path: path.to_path_buf(),
        target_frameworks: list
            .split(';')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect(),
        lang_version: Some(eval.properties.lang_version).filter(|v| !v.is_empty()),
        files: files.into_iter().collect(),
    })
}

impl<R: ProcessRunner> SolutionService for Dotnet<R> {
    fn load(&self, solution: &Path) -> Result<Solution, SolutionError> {
        let dir = match solution.parent() {
            Some(d) if !d.as_os_str().is_empty() => d,
            _ => Path::new("."),
        };
        if !solution.is_file() {
            return Err(SolutionError::Io(io::Error::new(
                io::ErrorKind::NotFound,
                format!("{} does not exist", solution.display()),
            )));
        }
        let file = solution.to_string_lossy();
        // Output: two header lines, then one project path per line, relative to the solution.
        let listed = self.dotnet(&["sln", &file, "list"], dir)?;
        let mut projects = Vec::new();
        let mut failed = Vec::new();
        for rel in listed
            .lines()
            .skip(2)
            .map(str::trim)
            .filter(|l| !l.is_empty())
        {
            let path = dir.join(rel);
            let result = self
                .dotnet(
                    &[
                        "msbuild",
                        &path.to_string_lossy(),
                        "-getProperty:TargetFramework,TargetFrameworks,LangVersion",
                        "-getItem:Compile,None,Content,EmbeddedResource",
                    ],
                    dir,
                )
                .and_then(|json| parse_project(&path, &json));
            match result {
                Ok(p) => projects.push(p),
                Err(SolutionError::Dotnet(msg)) => failed.push((path, msg)),
                Err(e) => return Err(e),
            }
        }
        Ok(Solution {
            path: solution.to_path_buf(),
            projects,
            failed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::ProcessOutput;
    use crate::sys::StdProcess;

    type Reply = Box<dyn Fn(&ProcessSpec) -> io::Result<ProcessOutput>>;
    struct Fake(Reply);
    impl ProcessRunner for Fake {
        fn run(&self, s: &ProcessSpec) -> io::Result<ProcessOutput> {
            (self.0)(s)
        }
    }
    fn out(status: i32, stdout: &str, stderr: &str) -> io::Result<ProcessOutput> {
        Ok(ProcessOutput {
            status: Some(status),
            stdout: stdout.into(),
            stderr: stderr.into(),
        })
    }

    fn fixtures() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
    }

    fn check_fixture(name: &str) {
        if Dotnet::new(StdProcess).sdk_version().is_err() {
            eprintln!("skipped: no dotnet SDK on PATH");
            return;
        }
        let s = Dotnet::new(StdProcess)
            .load(&fixtures().join(name))
            .unwrap();
        assert!(s.failed.is_empty(), "{:?}", s.failed);
        let names: Vec<_> = s.projects.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Shop.Api", "Shop.Tests"]);
        assert_eq!(s.projects[0].target_frameworks, ["net10.0"]);
        assert_eq!(s.projects[1].target_frameworks, ["net8.0", "net10.0"]);
        let api: Vec<_> = s.projects[0]
            .files
            .iter()
            .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(api, ["Program.cs", "OrderService.cs", "appsettings.json"]);
    }

    // These two need a real `dotnet` SDK (the Nix shell has one).
    #[test]
    fn solution_fixtures_sln() {
        check_fixture("Shop.sln");
    }
    #[test]
    fn solution_fixtures_slnx() {
        check_fixture("Shop.slnx");
    }

    #[test]
    fn solution_csharp_label_from_framework_or_langversion() {
        let p = |tfms: &[&str], lv: Option<&str>| Project {
            name: "P".into(),
            path: "/p.csproj".into(),
            target_frameworks: tfms.iter().map(|s| s.to_string()).collect(),
            lang_version: lv.map(String::from),
            files: vec![],
        };
        let cs = Path::new("/a.cs");
        assert_eq!(
            p(&["net10.0"], None).csharp_label(cs).as_deref(),
            Some("C# 14")
        );
        assert_eq!(
            p(&["net8.0", "net9.0-windows"], None)
                .csharp_label(cs)
                .as_deref(),
            Some("C# 13")
        );
        assert_eq!(
            p(&["netstandard2.0"], None).csharp_label(cs).as_deref(),
            Some("C# 7.3")
        );
        assert_eq!(
            p(&["net10.0"], Some("12")).csharp_label(cs).as_deref(),
            Some("C# 12")
        );
        assert_eq!(p(&["net99.0"], None).csharp_label(cs), None);
        assert_eq!(p(&["net10.0"], None).csharp_label(Path::new("/a.fs")), None);
    }

    #[test]
    fn solution_dotnet_missing_is_named() {
        let d = Dotnet::new(Fake(Box::new(|_| Err(io::ErrorKind::NotFound.into()))));
        assert!(matches!(
            d.load(&fixtures().join("Shop.slnx")),
            Err(SolutionError::DotnetMissing)
        ));
    }

    #[test]
    fn solution_missing_file_is_not_reported_as_missing_sdk() {
        let d = Dotnet::new(Fake(Box::new(|_| out(0, "", ""))));
        assert!(matches!(
            d.load(Path::new("/x/a.sln")),
            Err(SolutionError::Io(_))
        ));
    }

    #[test]
    fn solution_one_bad_project_does_not_hide_the_others() {
        let d = Dotnet::new(Fake(Box::new(|s| {
            if s.args[0] == "sln" {
                out(0, "Project(s)\n----------\nA/A.csproj\nB/B.csproj\n", "")
            } else if s.args[1].ends_with("A.csproj") {
                out(
                    1,
                    "",
                    "error NETSDK1045: The current .NET SDK does not support targeting .NET 99",
                )
            } else {
                out(
                    0,
                    r#"{"Properties":{"TargetFramework":"net10.0","TargetFrameworks":""},"Items":{}}"#,
                    "",
                )
            }
        })));
        let s = d.load(&fixtures().join("Shop.slnx")).unwrap();
        assert_eq!(s.projects.len(), 1);
        assert_eq!(s.failed.len(), 1);
        assert!(s.failed[0].1.contains("NETSDK1045"));
    }
}
