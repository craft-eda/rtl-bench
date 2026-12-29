# Recipe of ibex

`src/` is the folder `ibex/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.2.3, commit `07721f491c219878db85594037825441c83cbe94`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 07721f491c219878db85594037825441c83cbe94
SIMULATION=0 /path/to/eda-benchmarks/setup.sh ibex.full
# benchmarks/ibex/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/ibex/main designs/ibex/src/main
```

`setup.sh` needs network access (submodules, Bender). `SIMULATION=0` leaves out the testbenches and firmware of the package. `setup.sh` takes one variant for each run; `main` is the same for `ibex.minimal`. The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/lowRISC/ibex | `75db7946856ef0b4c83339dfb81ce2d54885e041` |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `07721f491c219878db85594037825441c83cbe94` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/ibex/` of the package repository). The files that it changed start with the line `// Modified by the PULP benchmark suite.`; 2 file(s) under `src/` do:

- `src/main/rtl/ibex_compressed_decoder.sv`
- `src/main/rtl/ibex_controller.sv`

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
