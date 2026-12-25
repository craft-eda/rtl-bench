# Recipe of opope

`src/` is the folder `opope/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh opope.default
# benchmarks/opope/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/opope/main designs/opope/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/opope | `76e544bab5f821a199f5f82b80b8ad483bfaaa8f` |
| `dependencies/cluster_interconnect` | https://github.com/pulp-platform/cluster_interconnect | `1284def6c0b7f7e9355eb093d00883ad9dead1b7` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `1281545696eb3fcba50ec5b4275993476a3c710e` |
| `dependencies/fpnew` | https://github.com/pulp-platform/cvfpu | `a8e0cba6dd50f357ece73c2c955d96efc3c6c315` |
| `dependencies/fpu_div_sqrt_mvp` | https://github.com/pulp-platform/fpu_div_sqrt_mvp | `86e1f558b3c95e91577c41b2fc452c86b04e85ac` |
| `dependencies/hci` | https://github.com/pulp-platform/hci | `90d55999bf357df6af153d20fc2786fc35167c59` |
| `dependencies/hwpe-ctrl` | https://github.com/pulp-platform/hwpe-ctrl | `2e7f41c55284b502e5deb019ceae904702d06494` |
| `dependencies/hwpe-stream` | https://github.com/pulp-platform/hwpe-stream | `05cb8303693065812e9d6bfe10976220fb455666` |
| `dependencies/tech_cells_generic` | https://github.com/pulp-platform/tech_cells_generic | `3a3de73632a06826b1bd9c65a0a2e92b32016845` |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/opope/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 2 file(s) under `src/` do:

- `src/dependencies/fpnew/src/fpnew_cast_multi.sv`
- `src/main/rtl/opope_ctrl.sv`

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
