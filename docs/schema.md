# design.toml

One file per design. Paths are relative to the design directory. Unknown keys are an error.

```toml
[design]
id = "blackparrot"                       # directory name, lower case
name = "BlackParrot"
description = "Linux-capable RISC-V multicore."
category = "core"                        # core | system | accelerator | interface: the table of README.md

[source]
repository = "https://github.com/black-parrot/black-parrot"
commit = "<40 hex digits>"
mode = "vendored"                        # vendored | reference
licence = "BSD-3-Clause"                 # SPDX expression, read from the licence file
licence_files = ["src/LICENSE"]          # kept next to the sources (vendored only)

# Further upstream repositories that the sources come from (submodules, libraries).
[[source.dependency]]
repository = "https://github.com/bespoke-silicon-group/basejump_stl"
commit = "<40 hex digits>"
licence = "BSD-3-Clause"
licence_files = ["src/basejump_stl/LICENSE"]

[[variant]]
id = "unicore"                           # full id: <design>.<variant>
description = "One core, L2 slice, default configuration."

[variant.synth]
top = "bp_unicore"
language = "sv-2017"                     # sv-2017 | verilog-2005 | vhdl-2008 | vhdl-1993
files = "variants/unicore/synth.f"       # one path per line (blank lines and # comments allowed), in compilation order
include_dirs = ["src/bp_common/src/include"]
defines = { BP_CFG = "e_bp_unicore_cfg" }
slang_flags = []                         # further slang options of `rtl-bench elaborate`, with the reason in a comment
frontend_flags = []                      # options of a synthesis frontend that slang does not have (what to ignore, loop unroll limits), as its driver writes them; `rtl-bench elaborate` does not pass them
single_unit = false                      # true: one compilation unit for slang, so listed include files apply to the files after them
vhdl_library = "work"                    # optional: VHDL library name for synthesis files (default: work)
ghdl_flags = []                          # further GHDL options of `rtl-bench elaborate`, with the reason in a comment
parameters = { }                         # top-level parameter overrides
# Memories kept as macros: the module name pattern and the file with the behavioural model that simulation uses
# (`*` and `?` match as in a shell; `name$*` is the module `name` with every set of parameters)
# (or, when there is none, the file that declares the module as a black box).
macros = [{ module = "bsg_mem_1rw_sync_mask_write_bit*", model = "src/basejump_stl/bsg_mem/bsg_mem_1rw_sync_mask_write_bit.sv" }]

# Optional, one table for each open PDK: files of the synthesis list that this kit reads in place of the upstream file.
# For a stand-in model of a foundry cell (a model that is not the function of the cell, such as a latch clock gate written
# as a flop) the kit instantiates the cell of the open library. Upstream files stay as they are; the files of the kit are in
# `kits/<name>/` of the design directory, with the same modules, parameters and ports as the file they replace.
[[variant.synth.kit]]
name = "sky130"                          # one of the open PDKs of `period_ps`, once for each variant
cells_file = "kits/sky130/cells.v"       # declares every library cell of the kit as a module without a body, with the pins of the cell (no supply pins)

[[variant.synth.kit.replace]]
file = "src/main/vlibs/CKLNQD12.v"       # a file of the synthesis list
with = "kits/sky130/CKLNQD12.v"          # not in the synthesis list
cells = ["sky130_fd_sc_hd__dlclkp_1"]    # the library cells that the file instantiates; `cells_file` declares each
replaces_macros = []                     # optional: modules of `macros` that the file defines in this kit; the kit view does not black-box them
reason = "the model is a flop and an AND, the cell is the latch clock gate"

[[variant.clock]]
name = "core_clk"
port = "clk_i"                           # optional: without it the clock is virtual (a block without a clock input)
pin = "iocell_clk/i"                     # optional, needs `port`: the clock is defined on this pin (`<instance>/<pin>`) instead of the port, for a clock that enters through a pad cell: its core-side output; `port` stays the chip input, without input delay
period_ps = { asap7 = 1000, sky130 = 10000 }   # optional, picoseconds (decimals allowed); keys: asap7, sky130, gf180mcu, ihp-sg13g2, freepdk45 (docs/constraints.md)
source = "docs/constraints.md, rule 2: the 1 GHz figure of the upstream paper for these PDKs, page 3"

[[variant.clock.reference]]               # optional: a frequency published for any process
frequency_mhz = 920
process = "as the source writes it"
source = "where it is published"

[variant.constraints]
input_delay_fraction = 0.2               # optional, like period_ps; of the period of the first clock, which launches the inputs
output_delay_fraction = 0.2              # and captures the outputs
source = "docs/constraints.md, rule 1"   # where the two fractions come from (mandatory)
resets = ["reset_i"]                     # no input delay on resets
false_paths = [{ from = "reset_i" }]
sdc = []                                 # upstream SDC files, unmodified, if any

# Tcl variables that the sdc files read and nothing in them sets. The consumer sets them before it reads the files.
# With `value`: the value that makes the file take the branches of a synthesis run. Without it: a name of the target
# library (a library cell, a library, a pin) that the consumer supplies from its kit; `source` says what it stands for.
[[variant.constraints.tcl]]
name = "IS_CDC_RUN"
value = "0"
source = "chip_earlgrey_asic.sdc:25, :283: 1 selects the constraints of a clock-domain-crossing run; this is a synthesis run"

# A fault of an sdc file, recorded and not edited: a command that does not exist, an object that the design does
# not have, a name that the synthesis view cannot resolve. `line` is optional; without it the fault is of the whole file.
[[variant.constraints.defect]]
file = "constraints/chip_earlgrey_asic.sdc"
line = 1500
reason = "what is wrong, with the line or source that shows it"

# Optional: a variant without a simulation view is checked and elaborated, but has no workloads.
[variant.sim]
simulator = "verilator"                  # verilator | ghdl
top = "testbench"
files = "variants/unicore/sim.f"         # testbench files (C++ files are passed by absolute path); the synthesis files are added first
verilator = "${NAX_VERILATOR4}/bin/verilator"   # optional: the Verilator program of this variant (${NAME} is replaced); default: `verilator` of the PATH
verilator_flags = []                     # Verilator options of this variant (a .vlt file goes here, before the sources), with the reason in a comment;
                                         # ${NAME} is replaced by an environment variable and ${DESIGN_DIR} by the absolute design directory;
                                         # --exe: the design has its own C++ main (built with --cc --build instead of --binary)
vhdl_library = "work"                    # optional: VHDL library name for simulation files (defaults to synth.vhdl_library or work)
vhdl_libraries = { }                     # optional: extra VHDL libraries for simulation (library name -> file list path)
ghdl_flags = []                          # further GHDL options for this variant
standalone = false                       # true: the simulation lists all its files in `files` and takes none from the synthesis view
include_dirs = []                        # include directories of the simulation, after those of the synthesis view
undefine = []                            # names of synthesis defines that the simulation does not inherit
exclude = []                             # synthesis files that the simulation leaves out (a generated synthesis wrapper)
defines = { }                            # value "" defines a macro without a value
parameters = { }                         # parameter overrides of the simulation top (for ghdl, passed at run time as -gNAME=VALUE)
dut = "testbench.wrapper.dut"            # instance path of the synthesis top
support = []                             # files needed at run time: scripts, makefiles, headers
path = []                                # directories appended to PATH when a workload runs
env_dirs = { }                           # variable = directory of the design, set to its absolute path
prepare = []                             # commands run in the run directory first, as word lists; for image conversion
args = ["+TEST={workload}", "+ElfFile={image}"]   # arguments of the run; in args and prepare, {workload}, {image} (the copy of the image in the run directory) and {dir} (the run directory) are replaced
cycles_pattern = "Cycles: ([0-9]+)"      # optional regular expression with one group: the cycles in the output (commas in the group are dropped: `1,234` is 1234)
uart_file = "uart0.log"                  # file of the run directory with the UART text, for `uart` pass checks
cycles_file = "perf.trace"               # optional: a file of the run directory that cycles_pattern reads instead of the output

# Optional: a cocotb simulation. Upstream's Python tests drive the design (`top` is the cocotb toplevel), built with
# Verilator by the makefiles of cocotb. files, include_dirs, defines, parameters and verilator_flags are those of the
# build; args, prepare and uart_file are not used. A workload has no image: it names its tests.
[variant.sim.cocotb]
dir = "src/eth/tb/taxi_eth_phy_10g"      # directory of the test module, put on the Python path
module = "test_taxi_eth_phy_10g"         # the Python module with the cocotb tests
timescale = "1ns/1ps"                    # COCOTB_HDL_TIMEUNIT/COCOTB_HDL_TIMEPRECISION: 1, 10 or 100 and a unit, twice
config = "${COCOTB_ENV}/bin/cocotb-config"   # optional: the cocotb-config program; default: `cocotb-config` of the PATH
random_seed = 1                          # optional: COCOTB_RANDOM_SEED; without it cocotb picks a seed for each run

[[variant.sim.workload]]
id = "coremark"
image = "sim/coremark.riscv"             # prebuilt, with the recipe in recipe/ (a cocotb variant has none)
tests = ["run_test_rx"]                  # cocotb variants only: the test functions of the module to run; a parametrized test runs all its cases
sources = ["src/coremark/core_main.c"]   # upstream files that the image is built from (optional)
pass = { kind = "exit_code", value = 0 } # see below
max_cycles = 20000000                    # optional: a limit for the cycle count; without it the count is not read
args = []                                # further arguments of this run, after those of the variant
timeout_s = 600                          # wall-clock limit of a run; needed when there is no max_cycles
activity = { start = "roi_begin", stop = "roi_end" }   # markers for switching activity, optional
```

## Pass checks

| `kind` | keys | passes when |
|---|---|---|
| `exit_code` | `value` | the simulator exits with `value` |
| `stdout` | `contains`, optional `exit_code` (default 0) | the simulator exits with `exit_code` and its output contains `contains` |
| `uart` | `contains` | the simulator exits with 0 and the file `sim.uart_file` of the run directory contains `contains` |
| `signature` | `reference` | the signature equals the reference file (parsed; `rtl-bench sim` does not run it yet) |
| `cocotb` | `cases` | no test case of the `results.xml` of the run failed or errored, and exactly `cases` passed (cocotb lists the test cases that the filter leaves out, and those that upstream skips, as skipped; they do not count) |

With `cycles_pattern`, `rtl-bench sim` also reads the cycle count from the output (or from `cycles_file`) and fails above `max_cycles`.

With `sim.cocotb`, `rtl-bench sim` builds the model once with the cocotb makefiles (`build/<variant>/sim_build`), runs the workload with `COCOTB_TEST_FILTER` set to its `tests`, and reads `results.xml` (not only the exit code). The summary has the simulated time of the test cases that cocotb reports (`sim_time_ns`); there is no cycle count. Parameters that upstream's own makefile passes to the simulator go in `sim.parameters`.

`period_ps` and the two delay fractions are optional. `rtl-bench sdc` fails with a message that names the clock or the missing key when one is not set; a variant without periods needs no `source` for them.

## Package

`rtl-bench package --version <version> --out <dir>` writes `rtl-bench-v<version>.tar.gz`. Versions are `x.y.z` with an optional SemVer prerelease suffix, for example `0.2.0-rc1`. Omit the leading `v`; build metadata (`+...`) is not supported. It runs `check` first and refuses a git tree that is not clean. The archive holds the tracked files of `designs/`, `docs/`, the tool sources (`rtl-bench/`, `Cargo.toml`, `Cargo.lock`, `flake.nix`, `flake.lock`) and the top-level documents, under the folder `rtl-bench-v<version>/`, plus:

- `VERSION` and `SOURCE_COMMIT` (the git commit),
- `MANIFEST.toml`: one `[[variant]]` per variant with `id`, `design`, `top`, `licence`, the synthesis file list, include directories, defines, parameters, `single_unit`, `slang_flags`, `frontend_flags`, macros, kits (for each open PDK: `kit`, `cells_file` and the `replace` rows with `file`, `with`, `cells` and the optional `replaces_macros`, as for `synthesis_files`), clocks (with the periods of `period_ps` and the frequencies and processes of `reference`), resets, constraints (`constraints`: the sdc files; `tcl_variables`: name, optional value and source of each Tcl variable; `constraint_defects`: file, optional line and reason) and workloads (paths relative to the package root), so a consumer needs no tool. A variant without a simulation view has no `sim` table.

The bytes depend only on the commit and the version: entries are sorted by path, owner and group are 0, the time of every entry is the commit time, and gzip has no name and no time. A push of a tag `v*` builds the package in CI and attaches it to a GitHub release.

## Kit views

`rtl-bench elaborate <design.variant> --kit <name>` reads the synthesis list with every `file` of the kit swapped for its `with`, in the same place, and the `cells_file` last. A consumer does the same. A module that is both a macro and replaced (`replaces_macros`) is defined by the replacement in the kit view and is no longer a macro there; other kits keep the macro. It binds each module of `cells_file` to the library cell of the same name (a black box with the pins of the cell); the other files and the order stay. Without a kit the list is the one of `synthesis_files`.

## Rules checked by `rtl-bench check`

- Every listed file exists; every path is relative to the design directory and stays inside it.
- Every file under `src/` is listed by some view or by `recipe/unused.txt` (`<path> <reason>` per line). A view lists a file by its file lists, `macros`, `support`, `sdc`, workload `image` and `sources`, licence files, or by being directly in one of its `include_dirs`.
- `licence` matches the licence files: an `SPDX-License-Identifier:` line in a licence file decides; without one, the text of Apache-2.0, MIT, BSD-2-Clause, BSD-3-Clause, ISC and MulanPSL-2.0 is recognised. A vendored design without a licence file is an error. For an expression with `AND`, `OR` or `WITH`, every part must be stated by some licence file (`A WITH B`: by a line with exactly that expression, or by the texts of A and B); a source file that carries the notice can serve as the licence file of `MIT`. The `licence` of `[source]` covers everything vendored: every part of every dependency licence must be a part of it, and the licence files of the dependencies count as its licence files.
- A cocotb variant: `cocotb.dir` is a directory with `<module>.py`, the timescale is valid, and every workload has `tests` (Python names), a `cocotb` pass check with `cases` above 0 and no `image`. Only a cocotb variant has `tests` or the `cocotb` pass check; every other workload has an `image`.
- A kit is an open PDK, once for each variant, and replaces at least one file. Each `file` is in the synthesis list, once; `with` and `cells_file` exist under `kits/<name>/`, and `with` is not in the list. Every cell named in `cells` is declared in `cells_file`; every `replaces_macros` entry is a module of `macros`; a replacement has a reason.
- `period_ps` has only the keys of open PDKs; a `reference` record has a frequency above 0, a process and a source; a workload has `max_cycles` or `timeout_s`.
- Every clock that has a period has a `source`, and a variant that sets a delay fraction has a `constraints.source`.
- A `constraints.tcl` variable has a `source`, is read by some `sdc` file and is set by none; a `constraints.defect` names one of the `sdc` files, a line inside it when it has one, and has a reason.
- A `reference` design has no files under `src/`.
