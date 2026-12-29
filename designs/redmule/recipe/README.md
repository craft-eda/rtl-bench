# Recipe of redmule

`src/` is the folder `redmule/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). One file under `src/` is patched here, see [Patches](#patches). The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh redmule.default
# benchmarks/redmule/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/redmule/main designs/redmule/src/main   # only rtl/redmule_streamer.sv differs
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/redmule | `4c7bdf3c46483780c6f2e18f833be2ea664af36c` |
| `dependencies/apb` | https://github.com/pulp-platform/apb | `77ddf073f194d44b9119949d2421be59789e69ae` |
| `dependencies/axi` | https://github.com/pulp-platform/axi | `2f395b176bee1c769c80f060a4345fda965bb04b` |
| `dependencies/cluster_interconnect` | https://github.com/pulp-platform/cluster_interconnect | `1284def6c0b7f7e9355eb093d00883ad9dead1b7` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `1281545696eb3fcba50ec5b4275993476a3c710e` |
| `dependencies/cv32e40p` | https://github.com/pulp-platform/cv32e40p | `1a93f340e9dadb9f7c8c471f27a40932c8b1c62e` |
| `dependencies/cv32e40x` | https://github.com/pulp-platform/cv32e40x | `baba1eeb3b845306c45be714f677ff786753f136` |
| `dependencies/fpnew` | https://github.com/pulp-platform/cvfpu | `a8e0cba6dd50f357ece73c2c955d96efc3c6c315` |
| `dependencies/hci` | https://github.com/pulp-platform/hci | `a8d8132b7f7839fd55f92df65cdc3e361ea80a6b` |
| `dependencies/hwpe-ctrl` | https://github.com/pulp-platform/hwpe-ctrl | `a52dc9cd2a5a8bb68fbf7e445bf51ac5e2e3cade` |
| `dependencies/hwpe-stream` | https://github.com/pulp-platform/hwpe-stream | `05cb8303693065812e9d6bfe10976220fb455666` |
| `dependencies/ibex` | https://github.com/pulp-platform/ibex | `b18f7ef178ed07f5085051f96042c670a919fd5c` |
| `dependencies/redundancy_cells` | https://github.com/pulp-platform/redundancy_cells | `c37bdb47339bf70e8323de8df14ea8bbeafb6583` |
| `dependencies/register_interface` | https://github.com/pulp-platform/register_interface | `146501d80052b61475cdc333d3aab4cd769fd5dc` |
| `dependencies/tech_cells_generic` | https://github.com/pulp-platform/tech_cells_generic | `3a3de73632a06826b1bd9c65a0a2e92b32016845` |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/redmule/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 4 file(s) under `src/` do:

- `src/dependencies/fpnew/src/fpnew_cast_multi.sv`
- `src/main/rtl/x_buffer/redmule_x_buffer_scm.sv`
- `src/main/rtl/x_buffer/redmule_x_pad_scm.sv`
- `src/main/rtl/z_buffer/redmule_z_buffer_scm.sv`

One patch is of this repository, `recipe/patches/main/0002-streamer-fpformat-enum-type.patch`, applied on top of the package. The file that it changes, `src/main/rtl/redmule_streamer.sv`, starts with the line `// Modified by rtl-bench: FpFormat is declared with its enum type.` The streamer declares its parameter `FpFormat` as `int unsigned` and passes it to parameters of the type `fpnew_pkg::fp_format_e` of `redmule_castin` and `redmule_castout`. IEEE 1800-2023 (6.19.3) needs a cast there. slang accepts it only with `--compat=vcs`. No value changes. Upstream has the same line at `bda4b9fa3a0ef9ec84dee7cc4c3078dcd40460ef`; drop the patch once the sources come from a commit that has the fix.

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
