//! The types of `design.toml`, as described in `docs/schema.md`.
//! Unknown keys are an error.
//! Some fields are only read by `check` or only describe the design, not used by a command.
#![allow(dead_code)]

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DesignFile {
    pub design: Design,
    pub source: Source,
    #[serde(default)]
    pub variant: Vec<Variant>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Design {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: Category,
}

/// The group of a design in the tables of README.md.
#[derive(Debug, Deserialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Core,
    System,
    Accelerator,
    Interface,
}

impl Category {
    pub const ALL: [Category; 4] = [
        Category::Core,
        Category::System,
        Category::Accelerator,
        Category::Interface,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Category::Core => "Processor cores",
            Category::System => "Systems and many-core clusters",
            Category::Accelerator => "Accelerators and arithmetic units",
            Category::Interface => "Interfaces",
        }
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Vendored,
    Reference,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Vendored => "vendored",
            Mode::Reference => "reference",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub repository: String,
    pub commit: String,
    pub mode: Mode,
    pub licence: String,
    #[serde(default)]
    pub licence_files: Vec<String>,
    #[serde(default)]
    pub dependency: Vec<Dependency>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dependency {
    pub repository: String,
    pub commit: String,
    pub licence: String,
    #[serde(default)]
    pub licence_files: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub id: String,
    pub description: String,
    pub synth: Synth,
    #[serde(default)]
    pub clock: Vec<Clock>,
    pub constraints: Constraints,
    /// The simulation view. A variant without one is checked and elaborated, not simulated.
    pub sim: Option<Sim>,
}

impl Variant {
    /// The simulation view. Callers check `sim.is_some()` first.
    pub fn sim(&self) -> &Sim {
        self.sim
            .as_ref()
            .expect("the caller checked that the variant has a simulation view")
    }
}

#[derive(Debug, Deserialize, PartialEq, Clone, Copy)]
pub enum Language {
    #[serde(rename = "sv-2017")]
    Sv2017,
    #[serde(rename = "verilog-2005")]
    Verilog2005,
    #[serde(rename = "vhdl-2008")]
    Vhdl2008,
    #[serde(rename = "vhdl-1993")]
    Vhdl1993,
}

impl Language {
    pub fn is_vhdl(self) -> bool {
        matches!(self, Language::Vhdl2008 | Language::Vhdl1993)
    }

    pub fn ghdl_std(self) -> Option<&'static str> {
        match self {
            Language::Vhdl2008 => Some("08"),
            Language::Vhdl1993 => Some("93"),
            Language::Sv2017 | Language::Verilog2005 => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Language::Sv2017 => "sv-2017",
            Language::Verilog2005 => "verilog-2005",
            Language::Vhdl2008 => "vhdl-2008",
            Language::Vhdl1993 => "vhdl-1993",
        }
    }

    /// The name as a reader knows it.
    pub fn title(self) -> &'static str {
        match self {
            Language::Sv2017 => "SystemVerilog",
            Language::Verilog2005 => "Verilog",
            Language::Vhdl2008 | Language::Vhdl1993 => "VHDL",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Synth {
    pub top: String,
    pub language: Language,
    /// A file with one path per line, in compilation order.
    pub files: String,
    #[serde(default)]
    pub include_dirs: Vec<String>,
    #[serde(default)]
    pub defines: BTreeMap<String, String>,
    #[serde(default)]
    pub parameters: BTreeMap<String, String>,
    #[serde(default)]
    pub macros: Vec<MemoryMacro>,
    /// All files are one compilation unit, so that a header-like file listed before the files
    /// that use its macros applies to them (slang `--single-unit`).
    #[serde(default)]
    pub single_unit: bool,
    /// Further slang options for `rtl-bench elaborate`, with the reason in a comment.
    #[serde(default)]
    pub slang_flags: Vec<String>,
    /// Options of a synthesis frontend that slang does not have (what to ignore, loop unroll limits),
    /// as its driver writes them. `rtl-bench elaborate` does not pass them.
    #[serde(default)]
    pub frontend_flags: Vec<String>,
    /// VHDL library name for synthesis files (default: `work`).
    pub vhdl_library: Option<String>,
    /// Further GHDL options for `rtl-bench elaborate`, with the reason in a comment.
    #[serde(default)]
    pub ghdl_flags: Vec<String>,
    /// Per-kit replacements of files of the synthesis list (library cells instead of stand-in models).
    #[serde(default)]
    pub kit: Vec<Kit>,
}

/// The synthesis view of one open PDK: the files of the list that it replaces.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    /// The PDK, one of the open PDKs of `period_ps`.
    pub name: String,
    /// A file (`kits/<name>/...`) that declares every library cell of the replacements as a
    /// module without a body, with the pins of the cell. A consumer that reads the cells from
    /// the library of the kit binds each to the cell of the same name; it adds this file after
    /// the synthesis list. Without library cells in any replacement there is none.
    pub cells_file: Option<String>,
    #[serde(default)]
    pub replace: Vec<KitReplace>,
}

/// A file of the synthesis list that a kit reads in place of the upstream file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KitReplace {
    /// The upstream file, as the synthesis list names it.
    pub file: String,
    /// The file of this repository (`kits/<name>/...`, not under `src/`) that stands for it:
    /// the same modules, parameters and ports.
    pub with: String,
    /// Library cells that the file instantiates; the `cells_file` of the kit declares each.
    /// Empty when the file instantiates none and itself declares the module of the replaced file
    /// (a black box of the same name, with the ports and without a body).
    #[serde(default)]
    pub cells: Vec<String>,
    /// Why the stand-in of the upstream file does not do, and how the cell stands for it.
    pub reason: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryMacro {
    pub module: String,
    pub model: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    pub name: String,
    /// The input port of the clock; without it the clock is virtual (a block without a clock input).
    pub port: Option<String>,
    /// A pin of the netlist, `<instance>/<pin>`, that the clock is defined on instead of the port,
    /// for a clock that enters through a pad cell: the core-side output of the pad. The port stays
    /// the name of the chip input (no input delay on it).
    pub pin: Option<String>,
    /// Technology name to period in picoseconds. Empty until a period is decided.
    #[serde(default)]
    pub period_ps: BTreeMap<String, f64>,
    /// Where the periods come from; needed as soon as there is one.
    #[serde(default)]
    pub source: String,
    /// Frequencies published for the design, on any process (commercial ones included).
    #[serde(default)]
    pub reference: Vec<Reference>,
}

/// A published frequency. The process is named only here, as the source writes it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub frequency_mhz: f64,
    pub process: String,
    pub source: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constraints {
    /// Not set until decided; `rtl-bench sdc` then fails.
    pub input_delay_fraction: Option<f64>,
    pub output_delay_fraction: Option<f64>,
    /// Where the two fractions come from; needed as soon as one is set.
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub resets: Vec<String>,
    #[serde(default)]
    pub false_paths: Vec<FalsePath>,
    #[serde(default)]
    pub sdc: Vec<String>,
    /// Tcl variables that the `sdc` files read and do not set.
    #[serde(default)]
    pub tcl: Vec<TclVariable>,
    /// Faults of the `sdc` files, recorded and not edited.
    #[serde(default)]
    pub defect: Vec<SdcDefect>,
}

/// A Tcl variable that a constraint file reads and nothing in the files sets. The consumer sets it
/// before it reads the files.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TclVariable {
    pub name: String,
    /// The value that makes the file take its branches for a synthesis run. Without it the value
    /// is a name of the target library (a library cell, a library, a pin), which the consumer
    /// supplies from its kit; `source` says what the name stands for.
    pub value: Option<String>,
    /// Where the file reads the variable, and why the value is this one.
    pub source: String,
}

/// A fault of a constraint file, in the file as upstream ships it: a command that does not exist,
/// an object that the design does not have, a name that the synthesis view of the package cannot
/// resolve. A tool that reads the file reports it; it is not a limit of the tool.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SdcDefect {
    /// One of the `sdc` files.
    pub file: String,
    /// The first line of the fault; without it the fault is of the whole file.
    pub line: Option<u32>,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FalsePath {
    pub from: Option<String>,
    pub to: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sim {
    pub simulator: String,
    pub top: String,
    /// A file with one path per line; the synthesis files, minus `exclude`, come first.
    pub files: String,
    #[serde(default)]
    pub defines: BTreeMap<String, String>,
    #[serde(default)]
    pub parameters: BTreeMap<String, String>,
    /// The Verilator program of this variant (`${NAME}` is expanded); without it, `verilator` of the PATH.
    pub verilator: Option<String>,
    /// Extra Verilator options for this variant.
    #[serde(default)]
    pub verilator_flags: Vec<String>,
    /// VHDL library name for simulation files (defaults to `synth.vhdl_library` or `work`).
    pub vhdl_library: Option<String>,
    /// Extra VHDL libraries needed by simulation: library name to file list path.
    #[serde(default)]
    pub vhdl_libraries: BTreeMap<String, String>,
    /// Extra GHDL options for this variant.
    #[serde(default)]
    pub ghdl_flags: Vec<String>,
    /// Names of synthesis defines that the simulation does not inherit.
    #[serde(default)]
    pub undefine: Vec<String>,
    /// Include directories of the simulation, after those of the synthesis view.
    #[serde(default)]
    pub include_dirs: Vec<String>,
    /// The simulation lists all its files itself and takes none from the synthesis view.
    #[serde(default)]
    pub standalone: bool,
    /// Synthesis files that the simulation leaves out.
    #[serde(default)]
    pub exclude: Vec<String>,
    /// Instance path of the synthesis top.
    pub dut: String,
    /// Files that the simulation needs at run time (scripts, makefiles, headers).
    #[serde(default)]
    pub support: Vec<String>,
    /// Directories appended to PATH at run time.
    #[serde(default)]
    pub path: Vec<String>,
    /// Environment variables set to the absolute path of a directory of the design.
    #[serde(default)]
    pub env_dirs: BTreeMap<String, String>,
    /// Commands run in the run directory before the simulation (image conversion), as word lists.
    #[serde(default)]
    pub prepare: Vec<Vec<String>>,
    /// Arguments of the simulation. In these and in `prepare`, `{workload}`, `{image}` (the copy of the
    /// image) and `{dir}` (the run directory) are replaced.
    #[serde(default)]
    pub args: Vec<String>,
    /// Regular expression, one capture group: the cycle count in the output.
    pub cycles_pattern: Option<String>,
    /// File of the run directory with the UART text that `uart` pass checks read.
    pub uart_file: Option<String>,
    /// File of the run directory that `cycles_pattern` reads instead of the output.
    pub cycles_file: Option<String>,
    /// A cocotb simulation: upstream's Python tests drive the design, built with Verilator by the cocotb makefiles.
    pub cocotb: Option<Cocotb>,
    #[serde(default)]
    pub workload: Vec<Workload>,
}

/// The cocotb flow of a variant. `Sim::top` is the cocotb toplevel; the files, defines, include directories,
/// parameters and Verilator flags of the simulation are those of the build.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cocotb {
    /// Directory of the test module; it is put on the Python path.
    pub dir: String,
    /// Python module with the cocotb tests of upstream.
    pub module: String,
    /// Time unit and precision of the simulation, as `1ns/1ps` (COCOTB_HDL_TIMEUNIT and COCOTB_HDL_TIMEPRECISION).
    pub timescale: String,
    /// The `cocotb-config` program (`${NAME}` is expanded); without it, `cocotb-config` of the PATH.
    pub config: Option<String>,
    /// COCOTB_RANDOM_SEED; without it cocotb picks a seed for each run.
    pub random_seed: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workload {
    pub id: String,
    /// The program image; a cocotb variant has none.
    pub image: Option<String>,
    /// cocotb variants: the test functions of the module that this workload runs (a parametrized test counts with
    /// all its cases).
    #[serde(default)]
    pub tests: Vec<String>,
    /// Upstream sources of the image.
    #[serde(default)]
    pub sources: Vec<String>,
    pub pass: Pass,
    /// Limit of the cycle count; without it the count is not read.
    pub max_cycles: Option<u64>,
    /// Further arguments of the run, after those of the variant.
    #[serde(default)]
    pub args: Vec<String>,
    /// Wall-clock limit of a run in seconds; needed when there is no `max_cycles`.
    pub timeout_s: Option<u64>,
    pub activity: Option<Activity>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Activity {
    pub start: String,
    pub stop: String,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Pass {
    ExitCode {
        value: i32,
    },
    Stdout {
        contains: String,
        #[serde(default)]
        exit_code: i32,
    },
    Uart {
        contains: String,
    },
    Signature {
        reference: String,
    },
    /// cocotb: the results file has exactly `cases` test cases and all of them passed.
    Cocotb {
        cases: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_key_is_an_error() {
        let text = "[design]\nid = \"a\"\nname = \"A\"\ndescription = \"d\"\ncategory = \"core\"\nextra = 1\n";
        let err = toml::from_str::<DesignFile>(text).unwrap_err().to_string();
        assert!(err.contains("unknown field `extra`"), "{err}");
    }

    #[test]
    fn pass_kinds_parse_and_reject_unknown_keys() {
        let p: Pass = toml::from_str("kind = \"exit_code\"\nvalue = 0").unwrap();
        assert_eq!(p, Pass::ExitCode { value: 0 });
        let p: Pass = toml::from_str("kind = \"stdout\"\ncontains = \"ok\"").unwrap();
        assert_eq!(
            p,
            Pass::Stdout {
                contains: "ok".into(),
                exit_code: 0,
            }
        );
        let err = toml::from_str::<Pass>("kind = \"exit_code\"\nvalue = 0\nextra = 1")
            .unwrap_err()
            .to_string();
        assert!(err.contains("extra"), "{err}");
        assert!(toml::from_str::<Pass>("kind = \"magic\"").is_err());
    }
}
