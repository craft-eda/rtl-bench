//! The rules listed at the bottom of `docs/schema.md`.
//! Every error names the file and the key.

use crate::design::{read_list, Loaded};
use crate::schema::{Mode, Pass};
use regex::Regex;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path};

struct Errors<'a> {
    label: &'a str,
    list: Vec<String>,
}

impl Errors<'_> {
    fn add(&mut self, key: &str, msg: impl std::fmt::Display) {
        self.list.push(format!("{}: {key}: {msg}", self.label));
    }
}

/// The technologies that a period can name: open PDKs only. A frequency published for any other
/// process goes in a `reference` record of the clock.
pub const OPEN_PDKS: [&str; 5] = ["asap7", "sky130", "gf180mcu", "ihp-sg13g2", "freepdk45"];

pub fn check_design(l: &Loaded) -> Vec<String> {
    let mut e = Errors {
        label: &l.label,
        list: Vec::new(),
    };
    let f = &l.file;
    let dir = &l.dir;

    // identity
    let dir_name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
    if f.design.id != dir_name {
        e.add(
            "design.id",
            format!("`{}` is not the directory name `{dir_name}`", f.design.id),
        );
    }
    if !is_id(&f.design.id) {
        e.add(
            "design.id",
            "must be lower case letters, digits, `-` or `_`",
        );
    }

    // source
    check_source(
        &mut e,
        dir,
        "source",
        &f.source.commit,
        &f.source.repository,
    );
    let mut licence_files: Vec<(String, &str, &[String])> = vec![(
        "source".to_string(),
        &f.source.licence,
        &f.source.licence_files,
    )];
    for (i, d) in f.source.dependency.iter().enumerate() {
        let key = format!("source.dependency[{i}]");
        check_source(&mut e, dir, &key, &d.commit, &d.repository);
        licence_files.push((key, &d.licence, &d.licence_files));
    }
    let vendored = f.source.mode == Mode::Vendored;
    // The licence of the design covers everything that is vendored: the parts of each
    // dependency licence are parts of it, and the licence files of the dependencies count
    // as licence files of the design.
    let design_parts = licence_parts(&f.source.licence);
    for (i, d) in f.source.dependency.iter().enumerate() {
        for part in licence_parts(&d.licence) {
            if !design_parts.contains(&part) {
                e.add(
                    "source.licence",
                    format!(
                        "`{}` does not cover `{part}` of source.dependency[{i}] (`{}`)",
                        f.source.licence, d.licence
                    ),
                );
            }
        }
    }
    let all_files: Vec<&String> = licence_files
        .iter()
        .flat_map(|(_, _, fs)| fs.iter())
        .collect();
    for (n, (key, licence, files)) in licence_files.iter().enumerate() {
        let k = format!("{key}.licence_files");
        if vendored && files.is_empty() {
            e.add(&k, "a vendored design needs a licence file");
        }
        let mut texts = Vec::new();
        let own: Vec<&String> = if n == 0 {
            all_files.clone()
        } else {
            files.iter().collect()
        };
        for file in own {
            match read_text(dir, file) {
                Ok(text) => texts.push(text),
                Err(m) => {
                    if n != 0 || files.contains(file) {
                        e.add(&k, m)
                    }
                }
            }
        }
        if !files.is_empty() {
            if let Some(missing) = unstated(licence, &texts) {
                e.add(
                    &format!("{key}.licence"),
                    format!(
                        "`{missing}` of `{licence}` is not stated in the licence files {files:?}"
                    ),
                );
            }
        }
    }

    let src_files = list_files(&dir.join("src"));
    if f.source.mode == Mode::Reference && !src_files.is_empty() {
        e.add(
            "source.mode",
            format!(
                "a reference design has no files under src/ (found {})",
                src_files.len()
            ),
        );
    }

    if f.variant.is_empty() {
        e.add("variant", "a design needs at least one variant");
    }

    // everything that a view or a table names
    let mut listed: BTreeSet<String> = BTreeSet::new();
    for (_, _, files) in &licence_files {
        listed.extend(files.iter().map(|s| norm(s)));
    }
    let mut seen_variants = BTreeSet::new();
    for (vi, v) in f.variant.iter().enumerate() {
        let vk = format!("variant[{vi}]");
        if !seen_variants.insert(&v.id) {
            e.add(&format!("{vk}.id"), format!("`{}` is used twice", v.id));
        }
        if !is_id(&v.id) {
            e.add(
                &format!("{vk}.id"),
                "must be lower case letters, digits, `-` or `_`",
            );
        }

        // synthesis view
        let sk = format!("{vk}.synth");
        let synth = read_paths(&mut e, dir, &format!("{sk}.files"), &v.synth.files);
        listed.extend(synth.iter().map(|s| norm(s)));
        listed.insert(norm(&v.synth.files));
        for (i, d) in v.synth.include_dirs.iter().enumerate() {
            let k = format!("{sk}.include_dirs[{i}]");
            if !path_ok(&mut e, &k, d) {
                continue;
            }
            if !dir.join(d).is_dir() {
                e.add(&k, format!("`{d}` is not a directory"));
            } else {
                // the files directly in an include directory count as listed
                for p in &src_files {
                    if Path::new(p).parent() == Some(Path::new(&norm(d))) {
                        listed.insert(p.clone());
                    }
                }
            }
        }
        for (i, m) in v.synth.macros.iter().enumerate() {
            exists(
                &mut e,
                dir,
                &format!("{sk}.macros[{i}].model"),
                &m.model,
                &mut listed,
            );
        }

        // kit views: replacements of files of the synthesis list
        let mut kits_seen = BTreeSet::new();
        for (ki, k) in v.synth.kit.iter().enumerate() {
            let kk = format!("{sk}.kit[{ki}]");
            if !OPEN_PDKS.contains(&k.name.as_str()) {
                e.add(
                    &format!("{kk}.name"),
                    format!(
                        "`{}` is not an open PDK; the keys are {}",
                        k.name,
                        OPEN_PDKS.join(", ")
                    ),
                );
            }
            if !kits_seen.insert(&k.name) {
                e.add(&format!("{kk}.name"), format!("`{}` is used twice", k.name));
            }
            if k.replace.is_empty() {
                e.add(&format!("{kk}.replace"), "a kit replaces at least one file");
            }
            let mut files_seen = BTreeSet::new();
            let prefix = format!("kits/{}/", k.name);
            let declared = k
                .cells_file
                .as_ref()
                .and_then(|cf| kit_file(&mut e, dir, &format!("{kk}.cells_file"), cf, &prefix));
            let cells_file = k.cells_file.as_deref().unwrap_or("");
            if k.cells_file.is_none() && k.replace.iter().any(|r| !r.cells.is_empty()) {
                e.add(
                    &format!("{kk}.cells_file"),
                    "a kit with library cells needs a `cells_file` that declares them",
                );
            }
            for (ri, r) in k.replace.iter().enumerate() {
                let rk = format!("{kk}.replace[{ri}]");
                if !synth.iter().any(|f| norm(f) == norm(&r.file)) {
                    e.add(
                        &format!("{rk}.file"),
                        format!("`{}` is not in `{}`", r.file, v.synth.files),
                    );
                }
                if !files_seen.insert(norm(&r.file)) {
                    e.add(
                        &format!("{rk}.file"),
                        format!("`{}` is replaced twice", r.file),
                    );
                }
                let with_text = kit_file(&mut e, dir, &format!("{rk}.with"), &r.with, &prefix);
                if with_text.is_some() && synth.iter().any(|f| norm(f) == norm(&r.with)) {
                    e.add(
                        &format!("{rk}.with"),
                        format!("`{}` is in the synthesis list as well", r.with),
                    );
                }
                if let Some(text) = &declared {
                    for c in &r.cells {
                        if !declares_module(text, c) {
                            e.add(
                                &format!("{rk}.cells"),
                                format!("`{cells_file}` does not declare the cell `{c}`"),
                            );
                        }
                    }
                }
                if r.cells.is_empty() {
                    // no library cell: the file is a black box of the replaced module itself
                    let stem = Path::new(&r.file)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("");
                    if let Some(text) = &with_text {
                        if !declares_module(text, stem) {
                            e.add(
                                &format!("{rk}.cells"),
                                format!(
                                    "without `cells`, `{}` must declare the module `{stem}` itself",
                                    r.with
                                ),
                            );
                        }
                    }
                }
                if r.reason.trim().is_empty() {
                    e.add(&format!("{rk}.reason"), "every replacement needs a reason");
                }
            }
        }

        // clocks and constraints
        if v.clock.is_empty() {
            e.add(&format!("{vk}.clock"), "a variant needs at least one clock");
        }
        for (ci, c) in v.clock.iter().enumerate() {
            let ck = format!("{vk}.clock[{ci}]");
            if let Some(pin) = &c.pin {
                if c.port.is_none() {
                    e.add(
                        &format!("{ck}.pin"),
                        "a clock on a pin names its port as well",
                    );
                }
                if !pin.contains('/') || pin.starts_with('/') || pin.ends_with('/') {
                    e.add(&format!("{ck}.pin"), "must be `<instance>/<pin>`");
                }
            }
            if !c.period_ps.is_empty() && c.source.trim().is_empty() {
                e.add(&format!("{ck}.source"), "every clock period needs a source");
            }
            for (i, r) in c.reference.iter().enumerate() {
                let rk = format!("{ck}.reference[{i}]");
                if r.frequency_mhz.is_nan() || r.frequency_mhz <= 0.0 {
                    e.add(&format!("{rk}.frequency_mhz"), "must be above 0");
                }
                if r.process.trim().is_empty() {
                    e.add(
                        &format!("{rk}.process"),
                        "must name the process as the source does",
                    );
                }
                if r.source.trim().is_empty() {
                    e.add(&format!("{rk}.source"), "every frequency needs a source");
                }
            }
            for (tech, p) in &c.period_ps {
                if !OPEN_PDKS.contains(&tech.as_str()) {
                    e.add(
                        &format!("{ck}.period_ps.{tech}"),
                        format!(
                            "`{tech}` is not an open PDK; the keys are {}",
                            OPEN_PDKS.join(", ")
                        ),
                    );
                }
                if p.is_nan() || *p <= 0.0 {
                    e.add(
                        &format!("{ck}.period_ps.{tech}"),
                        "the period must be above 0",
                    );
                }
            }
        }
        let kk = format!("{vk}.constraints");
        for (name, x) in [
            ("input_delay_fraction", v.constraints.input_delay_fraction),
            ("output_delay_fraction", v.constraints.output_delay_fraction),
        ]
        .into_iter()
        .filter_map(|(n, x)| x.map(|x| (n, x)))
        {
            if !(0.0..=1.0).contains(&x) {
                e.add(
                    &format!("{kk}.{name}"),
                    format!("{x} is not between 0 and 1"),
                );
            }
        }
        let any_fraction = v.constraints.input_delay_fraction.is_some()
            || v.constraints.output_delay_fraction.is_some();
        if any_fraction && v.constraints.source.trim().is_empty() {
            e.add(
                &format!("{kk}.source"),
                "the I/O delay fractions need a source",
            );
        }
        for (i, p) in v.constraints.false_paths.iter().enumerate() {
            if p.from.is_none() && p.to.is_none() {
                e.add(&format!("{kk}.false_paths[{i}]"), "needs `from` or `to`");
            }
        }
        for (i, s) in v.constraints.sdc.iter().enumerate() {
            exists(&mut e, dir, &format!("{kk}.sdc[{i}]"), s, &mut listed);
        }
        check_sdc_records(&mut e, dir, &kk, &v.constraints);

        // simulation view
        let mk = format!("{vk}.sim");
        let Some(sim) = &v.sim else { continue };
        if sim.simulator != "verilator" && sim.simulator != "ghdl" {
            e.add(
                &format!("{mk}.simulator"),
                format!(
                    "`{}` is not supported, only `verilator` or `ghdl`",
                    sim.simulator
                ),
            );
        }
        if v.synth.language.is_vhdl() && sim.simulator == "verilator" {
            e.add(
                &format!("{mk}.simulator"),
                "a VHDL variant needs simulator = \"ghdl\"",
            );
        }
        if !v.synth.language.is_vhdl() && sim.simulator == "ghdl" {
            e.add(
                &format!("{mk}.simulator"),
                "simulator = \"ghdl\" needs a VHDL language",
            );
        }
        for (lib, list) in &sim.vhdl_libraries {
            let lib_files = read_paths(&mut e, dir, &format!("{mk}.vhdl_libraries.{lib}"), list);
            listed.extend(lib_files.iter().map(|s| norm(s)));
            listed.insert(norm(list));
        }
        let sim_list = read_paths(&mut e, dir, &format!("{mk}.files"), &sim.files);
        listed.extend(sim_list.iter().map(|s| norm(s)));
        listed.insert(norm(&sim.files));
        if sim.standalone && !sim.exclude.is_empty() {
            e.add(
                &format!("{mk}.exclude"),
                "a standalone simulation takes no synthesis files, so it excludes none",
            );
        }
        for (i, x) in sim.exclude.iter().enumerate() {
            if !synth.contains(x) {
                e.add(
                    &format!("{mk}.exclude[{i}]"),
                    format!("`{x}` is not a synthesis file"),
                );
            }
        }
        for (wi, w) in sim.workload.iter().enumerate() {
            if matches!(w.pass, Pass::Uart { .. }) && sim.uart_file.is_none() {
                e.add(
                    &format!("{mk}.workload[{wi}].pass"),
                    "a uart pass check needs sim.uart_file",
                );
            }
        }
        for (i, n) in sim.undefine.iter().enumerate() {
            if !v.synth.defines.contains_key(n) {
                e.add(
                    &format!("{mk}.undefine[{i}]"),
                    format!("`{n}` is not a define of the synthesis view"),
                );
            }
        }
        for (i, d) in sim.include_dirs.iter().enumerate() {
            let k = format!("{mk}.include_dirs[{i}]");
            if !path_ok(&mut e, &k, d) {
                continue;
            }
            if !dir.join(d).is_dir() {
                e.add(&k, format!("`{d}` is not a directory"));
            } else {
                for p in &src_files {
                    if Path::new(p).parent() == Some(Path::new(&norm(d))) {
                        listed.insert(p.clone());
                    }
                }
            }
        }
        for (i, s) in sim.support.iter().enumerate() {
            exists(&mut e, dir, &format!("{mk}.support[{i}]"), s, &mut listed);
        }
        for (i, p) in sim.path.iter().enumerate() {
            let k = format!("{mk}.path[{i}]");
            if path_ok(&mut e, &k, p) && !dir.join(p).is_dir() {
                e.add(&k, format!("`{p}` is not a directory"));
            }
        }
        for (name, p) in &sim.env_dirs {
            let k = format!("{mk}.env_dirs.{name}");
            if path_ok(&mut e, &k, p) && !dir.join(p).is_dir() {
                e.add(&k, format!("`{p}` is not a directory"));
            }
        }
        for (i, a) in sim.prepare.iter().flatten().enumerate() {
            if placeholders_left(a) {
                e.add(
                    &format!("{mk}.prepare[{i}]"),
                    "only {workload}, {image} and {dir} can be used",
                );
            }
        }
        for (i, a) in sim.args.iter().enumerate() {
            if placeholders_left(a) {
                e.add(
                    &format!("{mk}.args[{i}]"),
                    "only {workload}, {image} and {dir} can be used",
                );
            }
        }
        if let Some(p) = &sim.cycles_pattern {
            match Regex::new(p) {
                Ok(r) if r.captures_len() == 2 => {}
                Ok(_) => e.add(
                    &format!("{mk}.cycles_pattern"),
                    "needs exactly one capture group",
                ),
                Err(err) => e.add(
                    &format!("{mk}.cycles_pattern"),
                    format!("not a regular expression: {err}"),
                ),
            }
        }
        if let Some(c) = &sim.cocotb {
            let ck = format!("{mk}.cocotb");
            if path_ok(&mut e, &format!("{ck}.dir"), &c.dir) {
                if !dir.join(&c.dir).is_dir() {
                    e.add(
                        &format!("{ck}.dir"),
                        format!("`{}` is not a directory", c.dir),
                    );
                } else if !is_py_ident(&c.module) {
                    e.add(
                        &format!("{ck}.module"),
                        format!("`{}` is not a Python module name", c.module),
                    );
                } else {
                    exists(
                        &mut e,
                        dir,
                        &format!("{ck}.module"),
                        &format!("{}/{}.py", c.dir.trim_end_matches('/'), c.module),
                        &mut listed,
                    );
                }
            }
            if !valid_timescale(&c.timescale) {
                e.add(
                    &format!("{ck}.timescale"),
                    format!(
                        "`{}` is not of the form `1ns/1ps` (1, 10 or 100, a unit, `/`, the same for the precision)",
                        c.timescale
                    ),
                );
            }
            if !sim.args.is_empty() || !sim.prepare.is_empty() || sim.uart_file.is_some() {
                e.add(
                    &ck,
                    "a cocotb variant has no args, prepare or uart_file: upstream's tests drive the design",
                );
            }
        }
        if sim.workload.is_empty() {
            e.add(
                &format!("{mk}.workload"),
                "a variant needs at least one workload",
            );
        }
        let mut seen_workloads = BTreeSet::new();
        for (wi, w) in sim.workload.iter().enumerate() {
            let wk = format!("{mk}.workload[{wi}]");
            if !seen_workloads.insert(&w.id) {
                e.add(&format!("{wk}.id"), format!("`{}` is used twice", w.id));
            }
            match (&w.image, &sim.cocotb) {
                (Some(image), None) => {
                    exists(&mut e, dir, &format!("{wk}.image"), image, &mut listed)
                }
                (None, None) => e.add(&format!("{wk}.image"), "a workload needs an image"),
                (Some(_), Some(_)) => e.add(
                    &format!("{wk}.image"),
                    "a cocotb workload has no image: it names its tests",
                ),
                (None, Some(_)) => {}
            }
            if sim.cocotb.is_some() {
                if w.tests.is_empty() {
                    e.add(&format!("{wk}.tests"), "a cocotb workload needs tests");
                }
                if !matches!(w.pass, Pass::Cocotb { .. }) {
                    e.add(
                        &format!("{wk}.pass"),
                        "a cocotb workload needs kind = \"cocotb\"",
                    );
                }
            } else {
                if !w.tests.is_empty() {
                    e.add(&format!("{wk}.tests"), "only a cocotb variant has tests");
                }
                if matches!(w.pass, Pass::Cocotb { .. }) {
                    e.add(&format!("{wk}.pass"), "kind = \"cocotb\" needs sim.cocotb");
                }
            }
            for (i, t) in w.tests.iter().enumerate() {
                if !is_py_ident(t) {
                    e.add(
                        &format!("{wk}.tests[{i}]"),
                        format!("`{t}` is not a Python function name"),
                    );
                }
            }
            for (i, s) in w.sources.iter().enumerate() {
                exists(&mut e, dir, &format!("{wk}.sources[{i}]"), s, &mut listed);
            }
            match w.timeout_s {
                None if w.max_cycles.is_none() => e.add(
                    &format!("{wk}.timeout_s"),
                    "needed when there is no max_cycles",
                ),
                Some(0) => e.add(&format!("{wk}.timeout_s"), "must be above 0"),
                _ => {}
            }
            for (i, a) in w.args.iter().enumerate() {
                if placeholders_left(a) {
                    e.add(
                        &format!("{wk}.args[{i}]"),
                        "only {workload}, {image} and {dir} can be used",
                    );
                }
            }
            if w.max_cycles == Some(0) {
                e.add(&format!("{wk}.max_cycles"), "must be above 0");
            }
            match &w.pass {
                Pass::Signature { reference } => exists(
                    &mut e,
                    dir,
                    &format!("{wk}.pass.reference"),
                    reference,
                    &mut listed,
                ),
                Pass::Cocotb { cases: 0 } => e.add(&format!("{wk}.pass.cases"), "must be above 0"),
                Pass::Stdout { contains, .. } | Pass::Uart { contains } if contains.is_empty() => {
                    e.add(&format!("{wk}.pass.contains"), "must not be empty")
                }
                _ => {}
            }
        }
    }

    // every file under src/ is listed by a view or by recipe/unused.txt
    if vendored {
        let unused = read_unused(&mut e, dir);
        for u in &unused {
            if !src_files.contains(u) {
                e.add(
                    "recipe/unused.txt",
                    format!("`{u}` is not a file under src/"),
                );
            }
            if listed.contains(u) {
                e.add("recipe/unused.txt", format!("`{u}` is listed by a view"));
            }
        }
        for p in &src_files {
            if !listed.contains(p) && !unused.contains(p) {
                e.add(
                    p,
                    "under src/ but listed by no view and not in recipe/unused.txt",
                );
            }
        }
    }
    e.list
}

fn check_source(e: &mut Errors, _dir: &Path, key: &str, commit: &str, repo: &str) {
    if commit.len() != 40 || !commit.chars().all(|c| c.is_ascii_hexdigit()) {
        e.add(
            &format!("{key}.commit"),
            format!("`{commit}` is not 40 hex digits"),
        );
    }
    if !repo.starts_with("https://") {
        e.add(
            &format!("{key}.repository"),
            format!("`{repo}` is not an https URL"),
        );
    }
}

/// Does the text have a `{...}` that is not {workload}, {image}, {dir} or a ${NAME}?
fn placeholders_left(a: &str) -> bool {
    let mut s = a.to_string();
    while let Some(i) = s.find("${") {
        match s[i..].find('}') {
            Some(j) => s.replace_range(i..i + j + 1, ""),
            None => return true,
        }
    }
    s.replace("{workload}", "")
        .replace("{image}", "")
        .replace("{dir}", "")
        .contains('{')
}

/// A Python identifier of the ASCII kind: what cocotb test functions and test modules are named.
fn is_py_ident(s: &str) -> bool {
    let mut c = s.chars();
    c.next()
        .is_some_and(|f| f.is_ascii_alphabetic() || f == '_')
        && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

/// `1ns/1ps`: a magnitude of 1, 10 or 100 and a unit, twice.
pub fn valid_timescale(s: &str) -> bool {
    let part = |p: &str| {
        let t = p.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        let u = &p[t.len()..];
        matches!(t, "1" | "10" | "100") && matches!(u, "s" | "ms" | "us" | "ns" | "ps" | "fs")
    };
    s.split_once('/').is_some_and(|(a, b)| part(a) && part(b))
}

fn is_id(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

/// A path in design.toml is relative to the design directory and stays inside it.
fn path_ok(e: &mut Errors, key: &str, p: &str) -> bool {
    let bad = Path::new(p).is_absolute()
        || Path::new(p)
            .components()
            .any(|c| matches!(c, Component::ParentDir));
    if bad {
        e.add(
            key,
            format!("`{p}` must be relative to the design directory, without `..`"),
        );
    }
    !bad
}

fn norm(p: &str) -> String {
    Path::new(p)
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect::<std::path::PathBuf>()
        .to_string_lossy()
        .into_owned()
}

/// The file must exist; it counts as listed.
/// The Tcl variables and the defects of the constraint files: every record points at something the
/// files really contain.
fn check_sdc_records(e: &mut Errors, dir: &Path, kk: &str, c: &crate::schema::Constraints) {
    let text: Vec<(&String, String)> = c
        .sdc
        .iter()
        .filter_map(|s| fs::read_to_string(dir.join(s)).ok().map(|t| (s, t)))
        .collect();
    let mut seen = BTreeSet::new();
    for (i, t) in c.tcl.iter().enumerate() {
        let key = format!("{kk}.tcl[{i}]");
        if !seen.insert(t.name.as_str()) {
            e.add(&key, format!("`{}` is listed twice", t.name));
        }
        if t.source.trim().is_empty() {
            e.add(&format!("{key}.source"), "needs a source");
        }
        let name = regex::escape(&t.name);
        // `$name` or `${name}` that is not followed by more name characters.
        let read = Regex::new(&format!(r"\$\{{?{name}([^A-Za-z0-9_]|$)")).unwrap();
        let set = Regex::new(&format!(r"(?m)^\s*set\s+{name}\s")).unwrap();
        if c.sdc.is_empty() {
            e.add(&key, "the variant has no `sdc` file");
        } else if !text.iter().any(|(_, t)| read.is_match(t)) {
            e.add(&key, format!("no `sdc` file reads `{}`", t.name));
        }
        if text.iter().any(|(_, t)| set.is_match(t)) {
            e.add(
                &key,
                format!(
                    "an `sdc` file sets `{}` itself, so it needs no value",
                    t.name
                ),
            );
        }
    }
    for (i, d) in c.defect.iter().enumerate() {
        let key = format!("{kk}.defect[{i}]");
        if d.reason.trim().is_empty() {
            e.add(&format!("{key}.reason"), "needs a reason");
        }
        let Some((_, t)) = text.iter().find(|(s, _)| norm(s) == norm(&d.file)) else {
            e.add(
                &format!("{key}.file"),
                format!("`{}` is not an `sdc` file of the variant", d.file),
            );
            continue;
        };
        if let Some(l) = d.line {
            if l == 0 || l as usize > t.lines().count() {
                e.add(
                    &format!("{key}.line"),
                    format!("`{}` has {} lines, not {l}", d.file, t.lines().count()),
                );
            }
        }
    }
}

fn declares_module(text: &str, name: &str) -> bool {
    regex::Regex::new(&format!(r"\bmodule\s+{}\b", regex::escape(name)))
        .is_ok_and(|re| re.is_match(text))
}

/// A file of a kit: relative, under `kits/<name>/`, and present. Returns its text.
fn kit_file(e: &mut Errors, dir: &Path, key: &str, p: &str, prefix: &str) -> Option<String> {
    if !path_ok(e, key, p) {
        return None;
    }
    if !norm(p).starts_with(prefix) {
        e.add(key, format!("`{p}` must be a file under `{prefix}`"));
        return None;
    }
    match read_text(dir, p) {
        Ok(t) => Some(t),
        Err(_) => {
            e.add(key, format!("`{p}` does not exist"));
            None
        }
    }
}

fn exists(e: &mut Errors, dir: &Path, key: &str, p: &str, listed: &mut BTreeSet<String>) {
    if !path_ok(e, key, p) {
        return;
    }
    if !dir.join(p).is_file() {
        e.add(key, format!("`{p}` does not exist"));
    }
    listed.insert(norm(p));
}

/// A file list: the list file and every file in it must exist.
fn read_paths(e: &mut Errors, dir: &Path, key: &str, list: &str) -> Vec<String> {
    if !path_ok(e, key, list) {
        return Vec::new();
    }
    match read_list(dir, list) {
        Ok(files) => {
            let mut first: std::collections::BTreeMap<String, usize> =
                std::collections::BTreeMap::new();
            for (i, f) in files.iter().enumerate() {
                if path_ok(e, key, f) && !dir.join(f).is_file() {
                    e.add(key, format!("`{list}` names `{f}`, which does not exist"));
                }
                // A path in a file list once only: a tool that reads the list as given reads
                // the file twice, and tools differ in what that means.
                if let Some(at) = first.get(&norm(f)) {
                    e.add(
                        key,
                        format!(
                            "`{list}` names `{f}` twice (entries {} and {})",
                            at + 1,
                            i + 1
                        ),
                    );
                } else {
                    first.insert(norm(f), i);
                }
            }
            files
        }
        Err(m) => {
            e.add(key, m);
            Vec::new()
        }
    }
}

fn read_text(dir: &Path, rel: &str) -> Result<String, String> {
    if Path::new(rel).is_absolute() || rel.contains("..") {
        return Err(format!(
            "`{rel}` must be relative to the design directory, without `..`"
        ));
    }
    fs::read_to_string(dir.join(rel)).map_err(|err| format!("`{rel}`: {err}"))
}

fn read_unused(e: &mut Errors, dir: &Path) -> BTreeSet<String> {
    let path = dir.join("recipe/unused.txt");
    let Ok(text) = fs::read_to_string(&path) else {
        return BTreeSet::new();
    };
    let mut out = BTreeSet::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        match line.split_once(char::is_whitespace) {
            Some((p, reason)) if !reason.trim().is_empty() => {
                out.insert(norm(p));
            }
            _ => e.add(
                "recipe/unused.txt",
                format!("`{line}`: expected `<path> <reason>`"),
            ),
        }
    }
    out
}

/// All files below `dir`, as paths relative to the parent of `dir` (so `src/...`).
fn list_files(dir: &Path) -> BTreeSet<String> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeSet<String>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for entry in rd.filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_dir() {
                walk(base, &p, out);
            } else if let Ok(rel) = p.strip_prefix(base) {
                out.insert(rel.to_string_lossy().into_owned());
            }
        }
    }
    let mut out = BTreeSet::new();
    if let Some(base) = dir.parent() {
        walk(base, dir, &mut out);
    }
    out
}

/// The parts of an SPDX expression, split at `AND` and `OR` (`A WITH B` stays one part).
pub fn licence_parts(expr: &str) -> Vec<String> {
    expr.replace(['(', ')'], " ")
        .replace(" AND ", "|")
        .replace(" OR ", "|")
        .split('|')
        .map(|p| p.trim().to_string())
        .collect()
}

/// The first part of an SPDX expression that no licence text states, if any. The parts
/// are split at `AND` and `OR` and every one must be stated (the check is conservative);
/// `A WITH B` is stated by a text with exactly that line, or by texts of both A and B.
pub fn unstated(expr: &str, texts: &[String]) -> Option<String> {
    for part in licence_parts(expr) {
        let part = part.as_str();
        let stated = |id: &str| texts.iter().any(|t| licence_matches(id, t));
        let ok = stated(part)
            || part
                .split_once(" WITH ")
                .is_some_and(|(a, b)| stated(a.trim()) && stated(b.trim()));
        if !ok {
            return Some(part.to_string());
        }
    }
    None
}

/// Does the licence text state this SPDX expression? An `SPDX-License-Identifier:`
/// line decides; otherwise the text of a few common licences is recognised.
pub fn licence_matches(expr: &str, text: &str) -> bool {
    let ids: Vec<&str> = text
        .lines()
        .filter_map(|l| {
            l.split_once("SPDX-License-Identifier:")
                .map(|(_, r)| r.trim())
        })
        .collect();
    if !ids.is_empty() {
        return ids.contains(&expr);
    }
    let has = |s: &str| text.contains(s);
    let lower = text.to_lowercase();
    let has_nocase = |s: &str| lower.contains(s);
    match expr {
        "Apache-2.0" => has("Apache License") && has("Version 2.0"),
        "MIT" => has("Permission is hereby granted, free of charge"),
        "BSD-3-Clause" => {
            has("Redistribution and use in source and binary forms") && has("Neither the name")
        }
        "BSD-2-Clause" => {
            has("Redistribution and use in source and binary forms") && !has("Neither the name")
        }
        // The Solderpad texts are written in several cases ("SOLDERPAD HARDWARE LICENSE version 0.51").
        "SHL-0.51" => has_nocase("solderpad hardware licen") && has("0.51"),
        "SHL-2.1" => {
            has_nocase("solderpad hardware licen") && (has_nocase("version 2.1") || has("v2.1"))
        }
        // The SHL-2.0 text names itself "Solderpad Hardware Licence v2.0" (solderpad.org/licenses/SHL-2.0).
        "SHL-2.0" => has_nocase("solderpad hardware licen") && has("v2.0"),
        // The text of the LGPL does not say "or later" (that is the choice of the file header, which
        // carries the SPDX line); both ids are stated by the one text of version 2.1.
        "LGPL-2.1" | "LGPL-2.1-only" | "LGPL-2.1-or-later" => {
            has("GNU LESSER GENERAL PUBLIC LICENSE") && has("Version 2.1")
        }
        "ISC" => has("Permission to use, copy, modify, and/or distribute this software"),
        "CERN-OHL-S-2.0" => has("CERN Open Hardware Licence Version 2 - Strongly Reciprocal"),
        "MulanPSL-2.0" => has("Mulan Permissive Software License") && has("Mulan PSL v2"),
        "LicenseRef-NVDLA-1.0" => has("NVIDIA Open NVDLA License and Agreement v1.0"),
        "CC-BY-4.0" => has("CC-BY 4.0") || has("Creative Commons Attribution 4.0"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::design::load;
    use std::fs;
    use tempfile::TempDir;

    const GOOD: &str = r#"
[design]
category = "core"
id = "demo"
name = "Demo"
description = "d"

[source]
repository = "https://example.org/demo"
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
include_dirs = ["src/inc"]

[[variant.clock]]
name = "clk"
port = "clk"
period_ps = { asap7 = 1000 }
source = "demo"

[variant.constraints]
input_delay_fraction = 0.2
output_delay_fraction = 0.2
source = "demo"
false_paths = [{ from = "rst" }]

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
timeout_s = 60
"#;

    /// A design directory that passes every check, as a base for the tests.
    fn good() -> TempDir {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().join("designs/demo");
        for dir in ["src/inc", "v", "sim"] {
            fs::create_dir_all(d.join(dir)).unwrap();
        }
        fs::write(d.join("design.toml"), GOOD).unwrap();
        fs::write(
            d.join("src/LICENSE"),
            "Permission is hereby granted, free of charge, to any person",
        )
        .unwrap();
        fs::write(d.join("src/top.sv"), "module top; endmodule").unwrap();
        fs::write(d.join("src/tb.sv"), "module tb; endmodule").unwrap();
        fs::write(d.join("src/inc/a.vh"), "").unwrap();
        fs::write(d.join("v/synth.f"), "src/top.sv\n").unwrap();
        fs::write(d.join("v/sim.f"), "# testbench\nsrc/tb.sv\n").unwrap();
        fs::write(d.join("sim/w.bin"), "x").unwrap();
        t
    }

    fn run(t: &TempDir) -> Vec<String> {
        let d = t.path().join("designs/demo");
        match load(t.path(), &d) {
            Ok(l) => check_design(&l),
            Err(e) => vec![e],
        }
    }

    fn edit(t: &TempDir, from: &str, to: &str) {
        let p = t.path().join("designs/demo/design.toml");
        let s = fs::read_to_string(&p).unwrap();
        assert!(s.contains(from), "test bug: `{from}` not in design.toml");
        fs::write(p, s.replace(from, to)).unwrap();
    }

    #[test]
    fn good_design_passes() {
        let t = good();
        assert_eq!(run(&t), Vec::<String>::new());
    }

    fn with_kit(t: &TempDir, kit: &str) {
        let d = t.path().join("designs/demo");
        fs::create_dir_all(d.join("kits/sky130")).unwrap();
        fs::write(d.join("kits/sky130/top.sv"), "module top; endmodule").unwrap();
        fs::write(
            d.join("kits/sky130/cells.v"),
            "module sky130_fd_sc_hd__dlclkp_1 (CLK, GATE, GCLK);\nendmodule\n",
        )
        .unwrap();
        let p = d.join("design.toml");
        let s = fs::read_to_string(&p).unwrap();
        fs::write(p, format!("{s}\n{kit}")).unwrap();
    }

    const KIT: &str =
        "[[variant.synth.kit]]\nname = \"sky130\"\ncells_file = \"kits/sky130/cells.v\"\n\
        [[variant.synth.kit.replace]]\nfile = \"src/top.sv\"\nwith = \"kits/sky130/top.sv\"\n\
        cells = [\"sky130_fd_sc_hd__dlclkp_1\"]\nreason = \"r\"\n";

    #[test]
    fn a_kit_replacement_is_checked() {
        // the sections of the variant come last in GOOD, so the kit rows are appended to it
        let t = good();
        with_kit(&t, KIT);
        let errs = run(&t);
        // `[[variant.synth.kit]]` after `[[variant.sim.workload]]` is still a key of the synth table
        assert_eq!(errs, Vec::<String>::new());

        for (from, to, msg) in [
            (
                "name = \"sky130\"",
                "name = \"tsmc\"",
                "`tsmc` is not an open PDK",
            ),
            (
                "file = \"src/top.sv\"",
                "file = \"src/tb.sv\"",
                "`src/tb.sv` is not in `v/synth.f`",
            ),
            (
                "with = \"kits/sky130/top.sv\"",
                "with = \"kits/sky130/none.sv\"",
                "`kits/sky130/none.sv` does not exist",
            ),
            (
                "with = \"kits/sky130/top.sv\"",
                "with = \"src/top.sv\"",
                "must be a file under `kits/sky130/`",
            ),
            (
                "sky130_fd_sc_hd__dlclkp_1\"]",
                "sky130_fd_sc_hd__other\"]",
                "does not declare the cell `sky130_fd_sc_hd__other`",
            ),
            ("reason = \"r\"", "reason = \" \"", "needs a reason"),
        ] {
            let t = good();
            with_kit(&t, &KIT.replace(from, to));
            let errs = run(&t);
            assert!(errs.iter().any(|m| m.contains(msg)), "{msg}: {errs:?}");
        }
    }

    #[test]
    fn a_kit_row_without_cells_must_declare_the_replaced_module() {
        // no library cell: no cells_file, and the file is a black box of the module `top`
        let bb = "[[variant.synth.kit]]\nname = \"sky130\"\n\
            [[variant.synth.kit.replace]]\nfile = \"src/top.sv\"\nwith = \"kits/sky130/top.sv\"\nreason = \"r\"\n";
        let t = good();
        with_kit(&t, bb);
        assert_eq!(run(&t), Vec::<String>::new());
        // a file that declares another module is refused
        let d = t.path().join("designs/demo");
        fs::write(
            d.join("kits/sky130/top.sv"),
            "module other(input a);\nendmodule\n",
        )
        .unwrap();
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("must declare the module `top` itself")),
            "{errs:?}"
        );
        // cells without a cells_file are refused
        let t = good();
        with_kit(&t, &bb.replace("reason", "cells = [\"c\"]\nreason"));
        let errs = run(&t);
        assert!(
            errs.iter().any(|m| m.contains("needs a `cells_file`")),
            "{errs:?}"
        );
    }

    #[test]
    fn the_kit_list_swaps_the_replaced_files_and_adds_the_cells() {
        let t = good();
        with_kit(&t, KIT);
        let d = t.path().join("designs/demo");
        let l = load(t.path(), &d).unwrap();
        let v = &l.file.variant[0];
        let plain = crate::design::synth_files(&l.dir, v, None).unwrap();
        assert_eq!(plain, vec!["src/top.sv"]);
        let kit = crate::design::synth_files(&l.dir, v, Some("sky130")).unwrap();
        assert_eq!(kit, vec!["kits/sky130/top.sv", "kits/sky130/cells.v"]);
        assert!(crate::design::synth_files(&l.dir, v, Some("asap7")).is_err());
    }

    #[test]
    fn a_path_listed_twice_in_a_file_list_is_an_error() {
        let t = good();
        fs::write(
            t.path().join("designs/demo/v/synth.f"),
            "src/top.sv\nsrc/top.sv\n",
        )
        .unwrap();
        let errs = run(&t);
        assert!(
            errs.iter().any(
                |m| m.starts_with("designs/demo/design.toml: variant[0].synth.files:")
                    && m.ends_with("`v/synth.f` names `src/top.sv` twice (entries 1 and 2)")
            ),
            "{errs:?}"
        );
        // The same file written with a `./` is the same path.
        fs::write(
            t.path().join("designs/demo/v/synth.f"),
            "src/top.sv\n./src/top.sv\n",
        )
        .unwrap();
        assert!(run(&t).iter().any(|m| m.contains("twice")));
        // Two different files are fine.
        fs::write(
            t.path().join("designs/demo/v/synth.f"),
            "src/top.sv\nsrc/tb.sv\n",
        )
        .unwrap();
        assert!(!run(&t).iter().any(|m| m.contains("twice")));
    }

    fn with_sdc(t: &TempDir, sdc: &str, records: &str) {
        fs::create_dir_all(t.path().join("designs/demo/c")).unwrap();
        fs::write(t.path().join("designs/demo/c/a.sdc"), sdc).unwrap();
        edit(
            t,
            "false_paths = [{ from = \"rst\" }]\n",
            &format!("false_paths = [{{ from = \"rst\" }}]\nsdc = [\"c/a.sdc\"]\n{records}"),
        );
    }

    #[test]
    fn tcl_variables_and_defects_of_the_constraint_files_are_checked() {
        let sdc = "set A 1\nif {$MODE eq \"x\"} { puts ${CELL} }\nbad_command\n";
        let ok =
            "[[variant.constraints.tcl]]\nname = \"MODE\"\nvalue = \"x\"\nsource = \"a.sdc:2\"\n\
                  [[variant.constraints.tcl]]\nname = \"CELL\"\nsource = \"a.sdc:2\"\n\
                  [[variant.constraints.defect]]\nfile = \"c/a.sdc\"\nline = 3\nreason = \"r\"\n";
        let t = good();
        with_sdc(&t, sdc, ok);
        assert_eq!(run(&t), Vec::<String>::new());

        // a variable that no file reads, one that a file sets, a name that is only a prefix
        for (rec, msg) in [
            (
                "name = \"OTHER\"\nsource = \"s\"",
                "no `sdc` file reads `OTHER`",
            ),
            (
                "name = \"A\"\nvalue = \"2\"\nsource = \"s\"",
                "sets `A` itself",
            ),
            (
                "name = \"MOD\"\nsource = \"s\"",
                "no `sdc` file reads `MOD`",
            ),
            ("name = \"MODE\"\nsource = \" \"", "needs a source"),
        ] {
            let t = good();
            with_sdc(&t, sdc, &format!("[[variant.constraints.tcl]]\n{rec}\n"));
            let errs = run(&t);
            assert!(
                errs.iter()
                    .any(|m| m.contains("constraints.tcl[0]") && m.contains(msg)),
                "{msg}: {errs:?}"
            );
        }
        let t = good();
        with_sdc(
            &t,
            sdc,
            "[[variant.constraints.tcl]]\nname = \"MODE\"\nsource = \"s\"\n\
             [[variant.constraints.tcl]]\nname = \"MODE\"\nsource = \"s\"\n",
        );
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("tcl[1]") && m.contains("listed twice")));

        // a defect in a file that is not listed, a line beyond the end, no reason
        for (rec, msg) in [
            ("file = \"c/b.sdc\"\nreason = \"r\"", "not an `sdc` file"),
            (
                "file = \"c/a.sdc\"\nline = 4\nreason = \"r\"",
                "has 3 lines, not 4",
            ),
            (
                "file = \"c/a.sdc\"\nline = 0\nreason = \"r\"",
                "has 3 lines, not 0",
            ),
            ("file = \"c/a.sdc\"\nreason = \"\"", "needs a reason"),
        ] {
            let t = good();
            with_sdc(&t, sdc, &format!("[[variant.constraints.defect]]\n{rec}\n"));
            let errs = run(&t);
            assert!(
                errs.iter()
                    .any(|m| m.contains("constraints.defect[0]") && m.contains(msg)),
                "{msg}: {errs:?}"
            );
        }
    }

    #[test]
    fn variant_without_a_simulation_view_passes() {
        let t = good();
        let p = t.path().join("designs/demo/design.toml");
        let s = fs::read_to_string(&p).unwrap();
        fs::write(&p, &s[..s.find("[variant.sim]").unwrap()]).unwrap();
        fs::remove_file(t.path().join("designs/demo/src/tb.sv")).unwrap();
        assert_eq!(run(&t), Vec::<String>::new());
    }

    #[test]
    fn file_of_a_view_that_does_not_exist_is_still_an_error_without_simulation() {
        let t = good();
        let p = t.path().join("designs/demo/design.toml");
        let s = fs::read_to_string(&p).unwrap();
        fs::write(&p, &s[..s.find("[variant.sim]").unwrap()]).unwrap();
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("src/tb.sv") && m.contains("listed by no view")),
            "{errs:?}"
        );
    }

    #[test]
    fn solderpad_text_in_capitals_and_the_nvdla_text_are_recognised() {
        let shl = "SOLDERPAD HARDWARE LICENSE version 0.51\n\nThis license is based closely on the Apache License Version 2.0";
        assert!(licence_matches("SHL-0.51", shl));
        assert!(!licence_matches("SHL-2.1", shl));
        let shl21 = "Solderpad Hardware License v2.1\n\nThis license operates as a wraparound license to the Apache License";
        assert!(licence_matches("SHL-2.1", shl21));
        assert!(!licence_matches("SHL-0.51", shl21));
        let nvdla =
            "NVIDIA Open NVDLA License and Agreement v1.0\n\nNVIDIA's Deep Learning Accelerator";
        assert!(licence_matches("LicenseRef-NVDLA-1.0", nvdla));
        assert!(!licence_matches("LicenseRef-NVDLA-1.0", shl));
    }

    #[test]
    fn missing_listed_file_names_file_and_key() {
        let t = good();
        fs::remove_file(t.path().join("designs/demo/src/tb.sv")).unwrap();
        let errs = run(&t);
        assert!(
            errs.iter().any(
                |m| m.starts_with("designs/demo/design.toml: variant[0].sim.files:")
                    && m.contains("src/tb.sv")
            ),
            "{errs:?}"
        );
    }

    #[test]
    fn file_under_src_that_no_view_lists_is_an_error() {
        let t = good();
        fs::write(t.path().join("designs/demo/src/extra.sv"), "").unwrap();
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("src/extra.sv") && m.contains("listed by no view")),
            "{errs:?}"
        );
        // a reason in recipe/unused.txt fixes it
        fs::create_dir_all(t.path().join("designs/demo/recipe")).unwrap();
        fs::write(
            t.path().join("designs/demo/recipe/unused.txt"),
            "src/extra.sv not needed by this variant\n",
        )
        .unwrap();
        assert_eq!(run(&t), Vec::<String>::new());
    }

    #[test]
    fn unused_entry_needs_a_reason_and_must_exist() {
        let t = good();
        fs::create_dir_all(t.path().join("designs/demo/recipe")).unwrap();
        fs::write(
            t.path().join("designs/demo/recipe/unused.txt"),
            "src/top.sv\nsrc/none.sv why\n",
        )
        .unwrap();
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("expected `<path> <reason>`")),
            "{errs:?}"
        );
        assert!(
            errs.iter()
                .any(|m| m.contains("src/none.sv") && m.contains("not a file under src/")),
            "{errs:?}"
        );
    }

    #[test]
    fn licence_must_match_the_files() {
        let t = good();
        edit(&t, "licence = \"MIT\"", "licence = \"Apache-2.0\"");
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("source.licence") && m.contains("`Apache-2.0` is not stated")),
            "{errs:?}"
        );
    }

    #[test]
    fn spdx_line_decides_the_licence() {
        assert!(licence_matches(
            "Apache-2.0 WITH SHL-2.1",
            "// SPDX-License-Identifier: Apache-2.0 WITH SHL-2.1\n"
        ));
        assert!(!licence_matches(
            "Apache-2.0",
            "// SPDX-License-Identifier: Apache-2.0 WITH SHL-2.1\n"
        ));
        assert!(!licence_matches("GPL-3.0-only", "some text"));
    }

    #[test]
    fn cern_ohl_s_text_is_recognised() {
        let text = "CERN Open Hardware Licence Version 2 - Strongly Reciprocal\n\nPreamble\n";
        assert!(licence_matches("CERN-OHL-S-2.0", text));
        assert!(!licence_matches(
            "CERN-OHL-S-2.0",
            "CERN Open Hardware Licence Version 2 - Permissive"
        ));
        assert!(!licence_matches("MIT", text));
        assert_eq!(
            unstated("CERN-OHL-S-2.0 AND MIT", &[text.to_string()]),
            Some("MIT".into())
        );
    }

    #[test]
    fn mulan_psl_text_is_recognised() {
        let text = "Mulan Permissive Software License, Version 2 (Mulan PSL v2)\n\nJanuary 2020\n";
        assert!(licence_matches("MulanPSL-2.0", text));
        assert!(!licence_matches(
            "MulanPSL-2.0",
            "Mulan Permissive Software License, Version 1"
        ));
        assert!(!licence_matches("MIT", text));
    }

    #[test]
    fn shl_versions_are_told_apart() {
        let old = "licensed under the Solderpad Hardware License, Version 0.51".to_string();
        assert_eq!(unstated("SHL-0.51", std::slice::from_ref(&old)), None);
        assert_eq!(
            unstated("SHL-2.1", std::slice::from_ref(&old)),
            Some("SHL-2.1".to_string())
        );
    }

    #[test]
    fn shl_2_0_text_is_recognised_and_told_apart() {
        let text = "Solderpad Hardware Licence v2.0\n\nThis licence operates as a wraparound licence to the Apache License Version 2.0\n";
        assert!(licence_matches("SHL-2.0", text));
        assert!(!licence_matches("SHL-0.51", text));
        // the SHL-2.1 text (spelled `License`, `version 2.1`) is not SHL-2.0
        let v21 = "Solderpad Hardware License, version 2.1";
        assert!(licence_matches("SHL-2.1", v21));
        assert!(!licence_matches("SHL-2.0", v21));
        assert!(!licence_matches("SHL-2.0", "Apache License\nVersion 2.0"));
        // `Apache-2.0 WITH SHL-2.0` needs the SHL text and an Apache text, or the exact SPDX line
        let apache = "Apache License\nVersion 2.0".to_string();
        let expr = "Apache-2.0 WITH SHL-2.0";
        assert_eq!(unstated(expr, &[apache.clone(), text.to_string()]), None);
        assert_eq!(
            unstated(expr, std::slice::from_ref(&apache)),
            Some(expr.to_string())
        );
        assert_eq!(
            unstated(
                expr,
                &["// SPDX-License-Identifier: Apache-2.0 WITH SHL-2.0".to_string()]
            ),
            None
        );
    }

    #[test]
    fn lgpl_2_1_text_is_recognised() {
        let text = "                  GNU LESSER GENERAL PUBLIC LICENSE\n                       Version 2.1, February 1999\n";
        for id in ["LGPL-2.1", "LGPL-2.1-only", "LGPL-2.1-or-later"] {
            assert!(licence_matches(id, text), "{id}");
        }
        assert!(!licence_matches(
            "LGPL-2.1-or-later",
            "GNU LESSER GENERAL PUBLIC LICENSE\nVersion 3, 29 June 2007"
        ));
        assert!(!licence_matches(
            "LGPL-2.1-or-later",
            "GNU GENERAL PUBLIC LICENSE\nVersion 2.1"
        ));
        assert!(!licence_matches("MIT", text));
        assert!(!licence_matches(
            "LGPL-2.1-or-later",
            "GNU LESSER GENERAL PUBLIC LICENSE\nVersion 2.0"
        ));
        let mit = "Permission is hereby granted, free of charge".to_string();
        assert_eq!(
            unstated("MIT AND LGPL-2.1-or-later", &[mit]),
            Some("LGPL-2.1-or-later".to_string())
        );
    }

    const DEP: &str = "licence_files = [\"src/LICENSE\"]\n\n[[source.dependency]]\nrepository = \"https://example.org/dep\"\ncommit = \"0123456789abcdef0123456789abcdef01234567\"\nlicence = \"Apache-2.0\"\nlicence_files = [\"src/APACHE\"]\n";

    #[test]
    fn design_licence_must_cover_dependency_licences() {
        let t = good();
        fs::write(
            t.path().join("designs/demo/src/APACHE"),
            "Apache License\nVersion 2.0",
        )
        .unwrap();
        edit(&t, "licence_files = [\"src/LICENSE\"]\n", DEP);
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("source.licence") && m.contains("does not cover `Apache-2.0`")),
            "{errs:?}"
        );
        // the combined expression passes, with the dependency's file as licence file of the design
        edit(&t, "licence = \"MIT\"", "licence = \"MIT AND Apache-2.0\"");
        assert_eq!(run(&t), Vec::<String>::new());
    }

    #[test]
    fn compound_expression_needs_every_part() {
        let apache = "Apache License\nVersion 2.0".to_string();
        let shl = "Solderpad Hardware License version 2.1".to_string();
        let mit = "Permission is hereby granted, free of charge".to_string();
        let expr = "(Apache-2.0 WITH SHL-2.1) AND MIT";
        assert_eq!(
            unstated(expr, &[apache.clone(), shl.clone(), mit.clone()]),
            None
        );
        assert_eq!(
            unstated(expr, &[apache.clone(), shl.clone()]),
            Some("MIT".to_string())
        );
        assert_eq!(
            unstated(expr, &[apache, mit]),
            Some("Apache-2.0 WITH SHL-2.1".to_string())
        );
    }

    #[test]
    fn vendored_design_needs_a_licence_file() {
        let t = good();
        edit(&t, "licence_files = [\"src/LICENSE\"]\n", "");
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("source.licence_files") && m.contains("needs a licence file")),
            "{errs:?}"
        );
    }

    #[test]
    fn clock_period_needs_a_source() {
        let t = good();
        edit(
            &t,
            "source = \"demo\"\n\n[variant.constraints]",
            "source = \" \"\n\n[variant.constraints]",
        );
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("variant[0].clock[0].source") && m.contains("needs a source")),
            "{errs:?}"
        );
    }

    #[test]
    fn clock_without_period_needs_no_source() {
        let t = good();
        edit(&t, "period_ps = { asap7 = 1000 }\nsource = \"demo\"\n", "");
        edit(
            &t,
            "input_delay_fraction = 0.2\noutput_delay_fraction = 0.2\nsource = \"demo\"\n",
            "",
        );
        assert_eq!(run(&t), Vec::<String>::new());
    }

    #[test]
    fn zero_period_and_bad_fraction_are_errors() {
        let t = good();
        edit(&t, "asap7 = 1000", "asap7 = 0");
        edit(
            &t,
            "input_delay_fraction = 0.2",
            "input_delay_fraction = 1.5",
        );
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("clock[0].period_ps.asap7") && m.contains("above 0")),
            "{errs:?}"
        );
        assert!(
            errs.iter()
                .any(|m| m.contains("input_delay_fraction") && m.contains("1.5")),
            "{errs:?}"
        );
    }

    #[test]
    fn reference_design_has_no_files_under_src() {
        let t = good();
        edit(&t, "mode = \"vendored\"", "mode = \"reference\"");
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("source.mode") && m.contains("reference design has no files")),
            "{errs:?}"
        );
    }

    #[test]
    fn unknown_key_names_the_file() {
        let t = good();
        edit(&t, "name = \"Demo\"", "name = \"Demo\"\nnmae = \"x\"");
        let errs = run(&t);
        assert_eq!(errs.len(), 1);
        assert!(
            errs[0].starts_with("designs/demo/design.toml:")
                && errs[0].contains("unknown field `nmae`"),
            "{errs:?}"
        );
    }

    #[test]
    fn paths_stay_inside_the_design() {
        let t = good();
        edit(&t, "image = \"sim/w.bin\"", "image = \"../w.bin\"");
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("workload[0].image") && m.contains("without `..`")),
            "{errs:?}"
        );
    }

    #[test]
    fn undefine_must_name_a_synthesis_define() {
        let t = good();
        edit(
            &t,
            "dut = \"tb.dut\"",
            "dut = \"tb.dut\"\nundefine = [\"NOPE\"]",
        );
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("sim.undefine[0]") && m.contains("not a define")),
            "{errs:?}"
        );
    }

    #[test]
    fn timeout_is_needed_without_max_cycles() {
        let t = good();
        edit(&t, "max_cycles = 100\ntimeout_s = 60\n", "");
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("workload[0].timeout_s") && m.contains("no max_cycles")),
            "{errs:?}"
        );
        edit(&t, "pass = {", "timeout_s = 0\npass = {");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("timeout_s") && m.contains("above 0")));
        edit(&t, "timeout_s = 0", "timeout_s = 60");
        assert_eq!(run(&t), Vec::<String>::new());
    }

    #[test]
    fn period_keys_are_open_pdks() {
        let t = good();
        edit(&t, "asap7 = 1000", "tsmc28 = 1000");
        let errs = run(&t);
        assert!(
            errs.iter().any(|m| m.contains("period_ps.tsmc28")
                && m.contains("not an open PDK")
                && m.contains("asap7, sky130, gf180mcu, ihp-sg13g2, freepdk45")),
            "{errs:?}"
        );
    }

    #[test]
    fn reference_frequency_needs_process_and_source() {
        let t = good();
        edit(
            &t,
            "source = \"demo\"\n\n[variant.constraints]",
            "source = \"demo\"\n\n[[variant.clock.reference]]\nfrequency_mhz = 0\nprocess = \" \"\nsource = \"\"\n\n[variant.constraints]",
        );
        let errs = run(&t);
        for key in ["frequency_mhz", "process", "source"] {
            assert!(
                errs.iter()
                    .any(|m| m.contains(&format!("clock[0].reference[0].{key}"))),
                "{key}: {errs:?}"
            );
        }
    }

    #[test]
    fn uart_pass_needs_a_uart_file() {
        let t = good();
        edit(
            &t,
            "pass = { kind = \"exit_code\", value = 0 }",
            "pass = { kind = \"uart\", contains = \"PASS!\" }",
        );
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("workload[0].pass") && m.contains("uart_file")),
            "{errs:?}"
        );
        edit(
            &t,
            "dut = \"tb.dut\"",
            "dut = \"tb.dut\"\nuart_file = \"uart0.log\"",
        );
        assert_eq!(run(&t), Vec::<String>::new());
    }

    #[test]
    fn env_references_are_allowed_in_args() {
        assert!(!placeholders_left("--a=${DESIGN_DIR}/x {image}"));
        assert!(placeholders_left("{nope}"));
        assert!(placeholders_left("${open"));
    }

    #[test]
    fn standalone_simulation_excludes_nothing() {
        let t = good();
        edit(
            &t,
            "dut = \"tb.dut\"",
            "dut = \"tb.dut\"\nstandalone = true\nexclude = [\"src/top.sv\"]",
        );
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("sim.exclude") && m.contains("standalone")),
            "{errs:?}"
        );
    }

    #[test]
    fn exclude_must_name_a_synthesis_file() {
        let t = good();
        edit(
            &t,
            "dut = \"tb.dut\"",
            "dut = \"tb.dut\"\nexclude = [\"src/other.sv\"]",
        );
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("sim.exclude[0]") && m.contains("not a synthesis file")),
            "{errs:?}"
        );
    }

    #[test]
    fn prepare_placeholders_are_checked() {
        let t = good();
        edit(
            &t,
            "dut = \"tb.dut\"",
            "dut = \"tb.dut\"\nprepare = [[\"cp\", \"{image}\", \"{nope}\"]]",
        );
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("sim.prepare[2]") && m.contains("{dir}")),
            "{errs:?}"
        );
    }

    #[test]
    fn only_verilator_is_supported() {
        let t = good();
        edit(&t, "simulator = \"verilator\"", "simulator = \"questa\"");
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("sim.simulator") && m.contains("only `verilator`")),
            "{errs:?}"
        );
    }

    #[test]
    fn cycles_pattern_needs_one_group() {
        let t = good();
        edit(
            &t,
            "dut = \"tb.dut\"",
            "dut = \"tb.dut\"\ncycles_pattern = \"cycles\"",
        );
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("cycles_pattern") && m.contains("one capture group")),
            "{errs:?}"
        );
    }

    #[test]
    fn commit_must_be_40_hex_digits() {
        let t = good();
        edit(&t, "0123456789abcdef0123456789abcdef01234567", "abc");
        let errs = run(&t);
        assert!(
            errs.iter()
                .any(|m| m.contains("source.commit") && m.contains("40 hex digits")),
            "{errs:?}"
        );
    }

    /// The good design as a cocotb variant: a test module, tests in the workload, a cocotb pass check.
    fn cocotb_design() -> TempDir {
        let t = good();
        let d = t.path().join("designs/demo");
        fs::create_dir_all(d.join("src/tb")).unwrap();
        fs::write(d.join("src/tb/test_top.py"), "").unwrap();
        edit(
            &t,
            "dut = \"tb.dut\"\n",
            "dut = \"tb.dut\"\n\n[variant.sim.cocotb]\ndir = \"src/tb\"\nmodule = \"test_top\"\ntimescale = \"1ns/1ps\"\n",
        );
        edit(
            &t,
            "image = \"sim/w.bin\"\npass = { kind = \"exit_code\", value = 0 }\nmax_cycles = 100\ntimeout_s = 60",
            "tests = [\"run_test\"]\npass = { kind = \"cocotb\", cases = 1 }\ntimeout_s = 60",
        );
        fs::remove_file(d.join("sim/w.bin")).unwrap();
        t
    }

    #[test]
    fn cocotb_design_passes() {
        assert_eq!(run(&cocotb_design()), Vec::<String>::new());
    }

    #[test]
    fn cocotb_workload_has_tests_and_a_cocotb_pass_check_and_no_image() {
        let t = cocotb_design();
        edit(&t, "tests = [\"run_test\"]\n", "");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("workload[0].tests") && m.contains("needs tests")));
        edit(
            &t,
            "pass = { kind = \"cocotb\", cases = 1 }",
            "pass = { kind = \"exit_code\", value = 0 }",
        );
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("workload[0].pass") && m.contains("cocotb")));
        let t = cocotb_design();
        edit(&t, "tests = ", "image = \"src/tb/test_top.py\"\ntests = ");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("workload[0].image") && m.contains("no image")));
        let t = cocotb_design();
        edit(&t, "cases = 1", "cases = 0");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("pass.cases") && m.contains("above 0")));
    }

    #[test]
    fn cocotb_module_and_timescale_are_checked() {
        let t = cocotb_design();
        fs::remove_file(t.path().join("designs/demo/src/tb/test_top.py")).unwrap();
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("cocotb.module") && m.contains("test_top.py")));
        let t = cocotb_design();
        edit(&t, "timescale = \"1ns/1ps\"", "timescale = \"2ns/1ps\"");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("cocotb.timescale") && m.contains("2ns/1ps")));
        let t = cocotb_design();
        edit(&t, "module = \"test_top\"", "module = \"test-top\"");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("cocotb.module") && m.contains("Python module name")));
        assert!(valid_timescale("100ps/1fs"));
        assert!(!valid_timescale("1ns"));
        assert!(!valid_timescale("1xs/1ps"));
    }

    #[test]
    fn cocotb_pass_and_tests_need_a_cocotb_variant() {
        let t = good();
        edit(&t, "pass = {", "tests = [\"a\"]\npass = {");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("workload[0].tests") && m.contains("only a cocotb variant")));
        let t = good();
        edit(
            &t,
            "kind = \"exit_code\", value = 0",
            "kind = \"cocotb\", cases = 1",
        );
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("workload[0].pass") && m.contains("needs sim.cocotb")));
        let t = good();
        edit(&t, "image = \"sim/w.bin\"\n", "");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("workload[0].image") && m.contains("needs an image")));
    }

    #[test]
    fn vhdl_design_and_ghdl_simulator_are_checked() {
        let t = good();
        edit(&t, "language = \"sv-2017\"", "language = \"vhdl-2008\"");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("sim.simulator") && m.contains("ghdl")));
        edit(&t, "simulator = \"verilator\"", "simulator = \"ghdl\"");
        assert!(run(&t).is_empty(), "{:?}", run(&t));
        let t = good();
        edit(&t, "simulator = \"verilator\"", "simulator = \"ghdl\"");
        assert!(run(&t)
            .iter()
            .any(|m| m.contains("sim.simulator") && m.contains("VHDL language")));
    }

    #[test]
    fn cc_by_4_0_text_is_recognised() {
        assert!(licence_matches(
            "CC-BY-4.0",
            "This softcore is licensed under the CC-BY 4.0 license."
        ));
        assert!(licence_matches(
            "CC-BY-4.0",
            "Creative Commons Attribution 4.0 International"
        ));
        assert!(!licence_matches("CC-BY-4.0", "MIT License"));
    }
}
