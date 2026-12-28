//! `package`: a reproducible release tarball.
//!
//! The tarball has the tracked files of designs/, docs/ and the tool (the Rust sources, the nix
//! flake, the top-level documents), a `VERSION`, a `SOURCE_COMMIT` and a generated `MANIFEST.toml`
//! that lists every variant, so that a consumer needs no tool. Entries are sorted, owner and group
//! are 0, the time is the commit time, and gzip has no name and no time.

use crate::design::{self, Loaded};
use crate::schema::{Pass, Variant};
use flate2::{Compression, GzBuilder};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What goes into the package, as git pathspecs (tracked files only).
const CONTENTS: [&str; 11] = [
    "designs",
    "docs",
    "LICENSE",
    "README.md",
    "AGENTS.md",
    "CLAUDE.md",
    "Cargo.toml",
    "Cargo.lock",
    "flake.nix",
    "flake.lock",
    "rtl-bench",
];

fn numeric_identifier(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) && (s.len() == 1 || !s.starts_with('0'))
}

pub fn valid_version(v: &str) -> bool {
    let (core, prerelease) = v
        .split_once('-')
        .map_or((v, None), |(core, suffix)| (core, Some(suffix)));
    let mut parts = core.split('.');
    if !(0..3).all(|_| parts.next().is_some_and(numeric_identifier)) || parts.next().is_some() {
        return false;
    }

    // A SemVer prerelease has dot-separated identifiers. A purely numeric
    // identifier cannot have leading zeroes.
    prerelease.is_none_or(|suffix| {
        suffix.split('.').all(|part| {
            !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                && (!part.bytes().all(|b| b.is_ascii_digit()) || numeric_identifier(part))
        })
    })
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(out.stdout)
}

/// An entry of the archive: the path inside the package, the bytes, and whether it is executable.
pub struct Entry {
    pub path: String,
    pub data: Vec<u8>,
    pub executable: bool,
}

/// The tar.gz bytes of the entries below `prefix/`, sorted by path.
pub fn archive(prefix: &str, mut entries: Vec<Entry>, mtime: u64) -> Result<Vec<u8>, String> {
    entries.sort_by(|a, b| a.path.as_bytes().cmp(b.path.as_bytes()));
    let mut tar = tar::Builder::new(Vec::new());
    for e in &entries {
        let mut h = tar::Header::new_gnu();
        h.set_size(e.data.len() as u64);
        h.set_mode(if e.executable { 0o755 } else { 0o644 });
        h.set_uid(0);
        h.set_gid(0);
        h.set_mtime(mtime);
        h.set_entry_type(tar::EntryType::Regular);
        tar.append_data(&mut h, format!("{prefix}/{}", e.path), e.data.as_slice())
            .map_err(|err| format!("{}: {err}", e.path))?;
    }
    let tar_bytes = tar.into_inner().map_err(|e| e.to_string())?;
    let mut gz = GzBuilder::new()
        .mtime(0)
        .write(Vec::new(), Compression::best());
    std::io::Write::write_all(&mut gz, &tar_bytes).map_err(|e| e.to_string())?;
    gz.finish().map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct Manifest {
    version: String,
    source_commit: String,
    variant: Vec<VariantEntry>,
}

#[derive(Serialize)]
struct VariantEntry {
    id: String,
    design: String,
    name: String,
    variant: String,
    description: String,
    licence: String,
    upstream: String,
    upstream_commit: String,
    top: String,
    language: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    vhdl_library: Option<String>,
    synthesis_files: String,
    include_dirs: Vec<String>,
    defines: BTreeMap<String, String>,
    parameters: BTreeMap<String, String>,
    single_unit: bool,
    slang_flags: Vec<String>,
    frontend_flags: Vec<String>,
    macros: Vec<MacroEntry>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    kits: Vec<KitEntry>,
    clocks: Vec<ClockEntry>,
    resets: Vec<String>,
    constraints: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tcl_variables: Vec<TclEntry>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    constraint_defects: Vec<DefectEntry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sim: Option<SimEntry>,
    workloads: Vec<WorkloadEntry>,
}

/// The synthesis view of one open PDK: files of `synthesis_files` read in place of the upstream ones.
#[derive(Serialize)]
struct KitEntry {
    kit: String,
    cells_file: String,
    replace: Vec<KitReplaceEntry>,
}

#[derive(Serialize)]
struct KitReplaceEntry {
    file: String,
    with: String,
    cells: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    replaces_macros: Vec<String>,
}

#[derive(Serialize)]
struct MacroEntry {
    module: String,
    model: String,
}

#[derive(Serialize)]
struct TclEntry {
    name: String,
    /// Absent: the value is a name of the target library, which the consumer supplies.
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    source: String,
}

#[derive(Serialize)]
struct DefectEntry {
    file: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<u32>,
    reason: String,
}

#[derive(Serialize)]
struct ClockEntry {
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    port: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pin: Option<String>,
    /// Technology to period in picoseconds, as in design.toml; empty when none is published.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    period_ps: BTreeMap<String, f64>,
    /// The published frequencies; the sources are in design.toml.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    reference: Vec<ReferenceEntry>,
}

#[derive(Serialize)]
struct ReferenceEntry {
    frequency_mhz: f64,
    process: String,
}

#[derive(Serialize)]
struct SimEntry {
    simulator: String,
    top: String,
    files: String,
    standalone: bool,
    include_dirs: Vec<String>,
    args: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cocotb_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cocotb_module: Option<String>,
}

#[derive(Serialize)]
struct WorkloadEntry {
    id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    image: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tests: Vec<String>,
    pass: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_cycles: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout_s: Option<u64>,
}

fn pass_text(p: &Pass) -> String {
    match p {
        Pass::ExitCode { value } => format!("exit_code {value}"),
        Pass::Stdout { contains, .. } => format!("stdout contains {contains:?}"),
        Pass::Uart { contains } => format!("uart contains {contains:?}"),
        Pass::Signature { reference } => format!("signature {reference}"),
        Pass::Cocotb { cases } => format!("cocotb {cases} cases pass"),
    }
}

fn variant_entry(l: &Loaded, v: &Variant) -> VariantEntry {
    let id = &l.file.design.id;
    let p = |rel: &String| format!("designs/{id}/{}", rel.trim_start_matches("./"));
    VariantEntry {
        id: format!("{id}.{}", v.id),
        design: id.clone(),
        name: l.file.design.name.clone(),
        variant: v.id.clone(),
        description: v.description.clone(),
        licence: l.file.source.licence.clone(),
        upstream: l.file.source.repository.clone(),
        upstream_commit: l.file.source.commit.clone(),
        top: v.synth.top.clone(),
        language: v.synth.language.as_str().into(),
        vhdl_library: v.synth.vhdl_library.clone(),
        synthesis_files: p(&v.synth.files),
        include_dirs: v.synth.include_dirs.iter().map(p).collect(),
        defines: v.synth.defines.clone(),
        parameters: v.synth.parameters.clone(),
        single_unit: v.synth.single_unit,
        slang_flags: v.synth.slang_flags.clone(),
        frontend_flags: v.synth.frontend_flags.clone(),
        macros: v
            .synth
            .macros
            .iter()
            .map(|m| MacroEntry {
                module: m.module.clone(),
                model: p(&m.model),
            })
            .collect(),
        kits: v
            .synth
            .kit
            .iter()
            .map(|k| KitEntry {
                kit: k.name.clone(),
                cells_file: p(&k.cells_file),
                replace: k
                    .replace
                    .iter()
                    .map(|r| KitReplaceEntry {
                        file: p(&r.file),
                        with: p(&r.with),
                        cells: r.cells.clone(),
                        replaces_macros: r.replaces_macros.clone(),
                    })
                    .collect(),
            })
            .collect(),
        clocks: v
            .clock
            .iter()
            .map(|c| ClockEntry {
                name: c.name.clone(),
                port: c.port.clone(),
                pin: c.pin.clone(),
                period_ps: c.period_ps.clone(),
                reference: c
                    .reference
                    .iter()
                    .map(|r| ReferenceEntry {
                        frequency_mhz: r.frequency_mhz,
                        process: r.process.clone(),
                    })
                    .collect(),
            })
            .collect(),
        resets: v.constraints.resets.clone(),
        constraints: v.constraints.sdc.iter().map(p).collect(),
        tcl_variables: v
            .constraints
            .tcl
            .iter()
            .map(|t| TclEntry {
                name: t.name.clone(),
                value: t.value.clone(),
                source: t.source.clone(),
            })
            .collect(),
        constraint_defects: v
            .constraints
            .defect
            .iter()
            .map(|d| DefectEntry {
                file: p(&d.file),
                line: d.line,
                reason: d.reason.clone(),
            })
            .collect(),
        sim: v.sim.as_ref().map(|s| SimEntry {
            simulator: s.simulator.clone(),
            top: s.top.clone(),
            files: p(&s.files),
            standalone: s.standalone,
            include_dirs: s.include_dirs.iter().map(p).collect(),
            args: s.args.clone(),
            cocotb_dir: s.cocotb.as_ref().map(|c| p(&c.dir)),
            cocotb_module: s.cocotb.as_ref().map(|c| c.module.clone()),
        }),
        workloads: v
            .sim
            .iter()
            .flat_map(|s| s.workload.iter())
            .map(|w| WorkloadEntry {
                id: w.id.clone(),
                image: w.image.as_ref().map(p),
                tests: w.tests.clone(),
                pass: pass_text(&w.pass),
                max_cycles: w.max_cycles,
                timeout_s: w.timeout_s,
            })
            .collect(),
    }
}

/// MANIFEST.toml: every variant of every design, in the order of the directories.
pub fn manifest(designs: &[Loaded], version: &str, commit: &str) -> Result<String, String> {
    let m = Manifest {
        version: version.to_string(),
        source_commit: commit.to_string(),
        variant: designs
            .iter()
            .flat_map(|l| l.file.variant.iter().map(move |v| variant_entry(l, v)))
            .collect(),
    };
    let body = toml::to_string(&m).map_err(|e| format!("MANIFEST.toml: {e}"))?;
    Ok(format!(
        "# Generated by `rtl-bench package`; paths are relative to the package root.\n{body}"
    ))
}

/// Build `rtl-bench-v<version>.tar.gz` in `out`. The git tree must be clean.
pub fn build(root: &Path, version: &str, out: &Path) -> Result<PathBuf, String> {
    if !valid_version(version) {
        return Err(format!(
            "`{version}` is not a version of the form x.y.z or x.y.z-<prerelease>"
        ));
    }
    let dirty = git(root, &["status", "--porcelain"])?;
    if !dirty.is_empty() {
        return Err(format!(
            "the git tree is not clean, commit or stash first:\n{}",
            String::from_utf8_lossy(&dirty).trim_end()
        ));
    }
    let commit = String::from_utf8_lossy(&git(root, &["rev-parse", "HEAD"])?)
        .trim()
        .to_string();
    let mtime: u64 = String::from_utf8_lossy(&git(root, &["log", "-1", "--format=%ct"])?)
        .trim()
        .parse()
        .map_err(|e| format!("commit time: {e}"))?;
    let mut ls = vec!["ls-files", "-z", "--"];
    ls.extend(CONTENTS);
    let listing = git(root, &ls)?;
    let mut entries = Vec::new();
    for rel in listing.split(|b| *b == 0).filter(|s| !s.is_empty()) {
        let rel = String::from_utf8(rel.to_vec()).map_err(|_| "a path is not UTF-8".to_string())?;
        let full = root.join(&rel);
        let meta = fs::metadata(&full).map_err(|e| format!("{rel}: {e}"))?;
        #[cfg(unix)]
        let executable = std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 != 0;
        #[cfg(not(unix))]
        let executable = false;
        entries.push(Entry {
            data: fs::read(&full).map_err(|e| format!("{rel}: {e}"))?,
            path: rel,
            executable,
        });
    }
    let (designs, errors) = design::load_all(root);
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    entries.push(Entry {
        path: "VERSION".into(),
        data: format!("{version}\n").into_bytes(),
        executable: false,
    });
    entries.push(Entry {
        path: "SOURCE_COMMIT".into(),
        data: format!("{commit}\n").into_bytes(),
        executable: false,
    });
    entries.push(Entry {
        path: "MANIFEST.toml".into(),
        data: manifest(&designs, version, &commit)?.into_bytes(),
        executable: false,
    });
    let prefix = format!("rtl-bench-v{version}");
    let bytes = archive(&prefix, entries, mtime)?;
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let path = out.join(format!("{prefix}.tar.gz"));
    fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    const NO_SIM: &str = r#"
[design]
category = "core"
id = "demo"
name = "Demo"
description = "d"
[source]
repository = "https://example.org/d"
commit = "0123456789abcdef0123456789abcdef01234567"
mode = "vendored"
licence = "MIT"
licence_files = ["src/LICENSE"]
[[variant]]
id = "one"
description = "d"
[variant.synth]
top = "top"
language = "sv-2017"
files = "v/synth.f"
[[variant.clock]]
name = "clk"
period_ps = { asap7 = 1500.5 }
source = "s"
[[variant.clock.reference]]
frequency_mhz = 920
process = "28 nm"
source = "s"
[variant.constraints]
"#;

    use super::*;
    use std::io::Read;

    fn entries() -> Vec<Entry> {
        vec![
            Entry {
                path: "b/two.txt".into(),
                data: b"2".to_vec(),
                executable: false,
            },
            Entry {
                path: "a.txt".into(),
                data: b"1".to_vec(),
                executable: false,
            },
            Entry {
                path: "bin/run".into(),
                data: b"#!/bin/sh".to_vec(),
                executable: true,
            },
        ]
    }

    fn list(bytes: &[u8]) -> Vec<(String, u32, u64, u64, u64)> {
        let gz = flate2::read::GzDecoder::new(bytes);
        let mut ar = tar::Archive::new(gz);
        ar.entries()
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                let h = e.header();
                (
                    e.path().unwrap().to_string_lossy().into_owned(),
                    h.mode().unwrap(),
                    h.mtime().unwrap(),
                    h.uid().unwrap(),
                    h.gid().unwrap(),
                )
            })
            .collect()
    }

    #[test]
    fn versions_allow_an_optional_semver_prerelease() {
        for ok in [
            "0.1.0",
            "1.20.3",
            "0.2.0-rc1",
            "1.0.0-rc.1",
            "1.0.0-0",
            "1.0.0-01a",
        ] {
            assert!(valid_version(ok), "{ok}");
        }
        for bad in [
            "",
            "1.0",
            "1.0.0.0",
            "v1.0.0",
            "1.a.0",
            "01.0.0",
            "1..0",
            "1.0.0-",
            "1.0.0-.rc",
            "1.0.0-rc.",
            "1.0.0-rc..1",
            "1.0.0-rc.01",
            "1.0.0-rc_1",
            "1.0.0-rc/1",
            "1.0.0-rc 1",
            "1.0.0-β",
            "1.0.0-rc+build",
        ] {
            assert!(!valid_version(bad), "{bad}");
        }
    }

    #[test]
    fn archive_is_sorted_with_fixed_owner_and_time() {
        let bytes = archive("p", entries(), 1_700_000_000).unwrap();
        let l = list(&bytes);
        let paths: Vec<&str> = l.iter().map(|e| e.0.as_str()).collect();
        assert_eq!(paths, ["p/a.txt", "p/b/two.txt", "p/bin/run"]);
        assert_eq!(l[0], ("p/a.txt".into(), 0o644, 1_700_000_000, 0, 0));
        assert_eq!(l[2].1, 0o755);
        // gzip header: no name, no time
        assert_eq!(&bytes[..4], &[0x1f, 0x8b, 8, 0], "magic, deflate, no flags");
        assert_eq!(&bytes[4..8], &[0, 0, 0, 0], "no mtime");
    }

    #[test]
    fn archive_does_not_depend_on_the_order_of_the_input() {
        let mut rev = entries();
        rev.reverse();
        assert_eq!(
            archive("p", entries(), 5).unwrap(),
            archive("p", rev, 5).unwrap()
        );
    }

    #[test]
    fn long_paths_survive() {
        let long = format!("{}/file.txt", "d".repeat(150));
        let bytes = archive(
            "p",
            vec![Entry {
                path: long.clone(),
                data: b"x".to_vec(),
                executable: false,
            }],
            0,
        )
        .unwrap();
        let gz = flate2::read::GzDecoder::new(&bytes[..]);
        let mut ar = tar::Archive::new(gz);
        let mut e = ar.entries().unwrap().next().unwrap().unwrap();
        assert_eq!(e.path().unwrap().to_string_lossy(), format!("p/{long}"));
        let mut s = String::new();
        e.read_to_string(&mut s).unwrap();
        assert_eq!(s, "x");
    }

    fn git_repo() -> tempfile::TempDir {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        let run = |args: &[&str]| {
            let st = Command::new("git")
                .arg("-C")
                .arg(root)
                .args(args)
                .output()
                .unwrap();
            assert!(
                st.status.success(),
                "{args:?}: {}",
                String::from_utf8_lossy(&st.stderr)
            );
        };
        run(&["init", "-q"]);
        run(&["config", "user.email", "t@example.org"]);
        run(&["config", "user.name", "t"]);
        fs::create_dir_all(root.join("designs/demo")).unwrap();
        fs::write(root.join("LICENSE"), "licence").unwrap();
        fs::write(root.join("README.md"), "readme").unwrap();
        fs::write(root.join("designs/demo/design.toml"), DEMO).unwrap();
        fs::write(root.join("build.log"), "untracked").ok();
        run(&["add", "LICENSE", "README.md", "designs"]);
        run(&["commit", "-q", "-m", "x"]);
        fs::remove_file(root.join("build.log")).unwrap();
        t
    }

    const DEMO: &str = r#"
[design]
category = "core"
id = "demo"
name = "Demo"
description = "d"

[source]
repository = "https://example.org/demo"
commit = "0123456789abcdef0123456789abcdef01234567"
mode = "reference"
licence = "MIT"

[[variant]]
id = "one"
description = "d"

[variant.synth]
top = "top"
language = "sv-2017"
files = "v/synth.f"

[[variant.clock]]
name = "clk"
port = "clk"

[variant.constraints]
sdc = ["constraints/demo.sdc"]

[variant.sim]
simulator = "verilator"
top = "tb"
files = "v/sim.f"
dut = "tb.dut"

[[variant.sim.workload]]
id = "w"
image = "sim/w.bin"
pass = { kind = "exit_code", value = 0 }
max_cycles = 100
"#;

    #[test]
    fn two_builds_are_identical_and_the_manifest_lists_the_variant() {
        let t = git_repo();
        let out = tempfile::tempdir().unwrap();
        let a = fs::read(build(t.path(), "1.2.3", &out.path().join("a")).unwrap()).unwrap();
        let b = fs::read(build(t.path(), "1.2.3", &out.path().join("b")).unwrap()).unwrap();
        assert_eq!(a, b);
        let gz = flate2::read::GzDecoder::new(&a[..]);
        let mut ar = tar::Archive::new(gz);
        let mut manifest = String::new();
        let mut names = Vec::new();
        for e in ar.entries().unwrap() {
            let mut e = e.unwrap();
            let n = e.path().unwrap().to_string_lossy().into_owned();
            if n.ends_with("MANIFEST.toml") {
                e.read_to_string(&mut manifest).unwrap();
            }
            names.push(n);
        }
        assert_eq!(
            names,
            [
                "rtl-bench-v1.2.3/LICENSE",
                "rtl-bench-v1.2.3/MANIFEST.toml",
                "rtl-bench-v1.2.3/README.md",
                "rtl-bench-v1.2.3/SOURCE_COMMIT",
                "rtl-bench-v1.2.3/VERSION",
                "rtl-bench-v1.2.3/designs/demo/design.toml",
            ]
        );
        assert!(manifest.contains("id = \"demo.one\""), "{manifest}");
        assert!(
            manifest.contains("synthesis_files = \"designs/demo/v/synth.f\""),
            "{manifest}"
        );
        assert!(
            manifest.contains("constraints = [\"designs/demo/constraints/demo.sdc\"]"),
            "{manifest}"
        );
        assert!(
            manifest.contains("image = \"designs/demo/sim/w.bin\""),
            "{manifest}"
        );
        assert!(manifest.contains("licence = \"MIT\""), "{manifest}");
        for key in [
            "single_unit = false",
            "slang_flags = []",
            "frontend_flags = []",
        ] {
            assert!(manifest.contains(key), "{key} missing: {manifest}");
        }
    }

    #[test]
    fn a_variant_without_a_simulation_view_has_no_sim_table() {
        let designs = [Loaded {
            dir: PathBuf::from("designs/demo"),
            label: "designs/demo/design.toml".into(),
            file: toml::from_str(NO_SIM).unwrap(),
        }];
        let manifest = manifest(&designs, "1.2.3", "c0ffee").unwrap();
        assert!(manifest.contains("id = \"demo.one\""), "{manifest}");
        assert!(!manifest.contains("sim"), "{manifest}");
        assert!(!manifest.contains("[[variant.workloads]]"), "{manifest}");
        assert!(manifest.contains("name = \"clk\""), "{manifest}");
        assert!(!manifest.contains("port"), "{manifest}");
        assert!(manifest.contains("period_ps"), "{manifest}");
        let m: toml::Value = toml::from_str(&manifest).unwrap();
        let r = &m["variant"][0]["clocks"][0]["reference"][0];
        assert_eq!(r["frequency_mhz"].as_float(), Some(920.0), "{manifest}");
        assert_eq!(r["process"].as_str(), Some("28 nm"));
        assert!(manifest.contains("asap7 = 1500.5"), "{manifest}");
        assert!(!manifest.contains("tcl_variables"), "{manifest}");
        assert!(!manifest.contains("constraint_defects"), "{manifest}");
    }

    #[test]
    fn tcl_variables_and_defects_are_in_the_manifest() {
        let text = format!(
            "{NO_SIM}sdc = [\"c/a.sdc\"]\n\
             [[variant.constraints.tcl]]\nname = \"IS_CDC_RUN\"\nvalue = \"0\"\nsource = \"a.sdc:3\"\n\
             [[variant.constraints.tcl]]\nname = \"CELL\"\nsource = \"a.sdc:9\"\n\
             [[variant.constraints.defect]]\nfile = \"c/a.sdc\"\nline = 7\nreason = \"no such command\"\n"
        );
        let designs = [Loaded {
            dir: PathBuf::from("designs/demo"),
            label: "designs/demo/design.toml".into(),
            file: toml::from_str(&text).unwrap(),
        }];
        let m: toml::Value =
            toml::from_str(&manifest(&designs, "1.2.3", "c0ffee").unwrap()).unwrap();
        let v = &m["variant"][0];
        let tcl = v["tcl_variables"].as_array().unwrap();
        assert_eq!(tcl[0]["name"].as_str(), Some("IS_CDC_RUN"));
        assert_eq!(tcl[0]["value"].as_str(), Some("0"));
        assert_eq!(tcl[1]["name"].as_str(), Some("CELL"));
        assert!(tcl[1].get("value").is_none());
        let d = &v["constraint_defects"][0];
        assert_eq!(d["file"].as_str(), Some("designs/demo/c/a.sdc"));
        assert_eq!(d["line"].as_integer(), Some(7));
        assert_eq!(d["reason"].as_str(), Some("no such command"));
    }

    #[test]
    fn prerelease_version_survives_packaging() {
        let repo = git_repo();
        let out = tempfile::tempdir().unwrap();
        let path = build(repo.path(), "0.2.0-rc1", out.path()).unwrap();
        assert_eq!(path, out.path().join("rtl-bench-v0.2.0-rc1.tar.gz"));

        let gz = flate2::read::GzDecoder::new(fs::File::open(path).unwrap());
        let mut ar = tar::Archive::new(gz);
        let mut files = BTreeMap::new();
        for entry in ar.entries().unwrap() {
            let mut entry = entry.unwrap();
            let path = entry.path().unwrap().into_owned();
            let rel = path.strip_prefix("rtl-bench-v0.2.0-rc1").unwrap();
            if matches!(rel.to_str(), Some("VERSION" | "MANIFEST.toml")) {
                let mut contents = String::new();
                entry.read_to_string(&mut contents).unwrap();
                files.insert(rel.to_owned(), contents);
            }
        }
        assert_eq!(files[Path::new("VERSION")], "0.2.0-rc1\n");
        let manifest: toml::Value = toml::from_str(&files[Path::new("MANIFEST.toml")]).unwrap();
        assert_eq!(manifest["version"].as_str(), Some("0.2.0-rc1"));
    }

    #[test]
    fn a_dirty_tree_is_refused() {
        let t = git_repo();
        fs::write(t.path().join("README.md"), "changed").unwrap();
        let err = build(t.path(), "1.2.3", &t.path().join("out")).unwrap_err();
        assert!(
            err.contains("not clean") && err.contains("README.md"),
            "{err}"
        );
        // an untracked file counts too
        let t = git_repo();
        fs::write(t.path().join("new.txt"), "x").unwrap();
        assert!(build(t.path(), "1.2.3", &t.path().join("out"))
            .unwrap_err()
            .contains("not clean"));
    }

    #[test]
    fn a_bad_version_is_refused() {
        let t = git_repo();
        let err = build(t.path(), "1.2", &t.path().join("out")).unwrap_err();
        assert!(err.contains("x.y.z"), "{err}");
    }
}
