# Recipe of snitch_cluster

`src/` is the folder `snitch_cluster/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh snitch_cluster.minimal snitch_cluster.default snitch_cluster.default_latch snitch_cluster.occamy
# benchmarks/snitch_cluster/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/snitch_cluster/main designs/snitch_cluster/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/snitch_cluster | `3334a6ae5c0e0c1553c809c17dcfe5e4108da644` |
| `dependencies/apb` | https://github.com/pulp-platform/apb | `c36e398b5e9b02f3a5fb1511be02764c94e1c413` |
| `dependencies/axi` | https://github.com/colluca/axi | `0d337aa3cb51d34f149e3666ab574f6ccda193ea` |
| `dependencies/axi_stream` | https://github.com/pulp-platform/axi_stream | `54891ff40455ca94a37641b9da4604647878cc07` |
| `dependencies/cluster_icache` | https://github.com/pulp-platform/cluster_icache | `f878cdd1a48c4a2fcc9d6dcad5c8de41c10e1ebd` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `03d98106aa19952a10360d2230def85144a0008b` |
| `dependencies/fpnew` | https://github.com/pulp-platform/cvfpu | `46cb33a4ce6b04b83ec38ebd288dd58a031a6390` |
| `dependencies/fpu_div_sqrt_mvp` | https://github.com/pulp-platform/fpu_div_sqrt_mvp | `86e1f558b3c95e91577c41b2fc452c86b04e85ac` |
| `dependencies/idma` | https://github.com/pulp-platform/idma | `83260ebc146e848b4a13356db01414fc81c7a188` |
| `dependencies/obi` | https://github.com/pulp-platform/obi | `ddeced68bf1d180750171384eed809628eb890c7` |
| `dependencies/register_interface` | https://github.com/pulp-platform/register_interface | `f04dc815b72e32ae483b2abafcb87a8f4b6c37e7` |
| `dependencies/riscv-dbg` | https://github.com/pulp-platform/riscv-dbg | `358f90110220adf7a083f8b65d157e836d706236` |
| `dependencies/scm` | https://github.com/pulp-platform/scm | `1976c7efb4979271eee2abe262fde0f9a20e2557` |
| `dependencies/tech_cells_generic` | https://github.com/pulp-platform/tech_cells_generic | `3a3de73632a06826b1bd9c65a0a2e92b32016845` |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/snitch_cluster/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 3 file(s) under `src/` do:

- `src/dependencies/fpnew/src/fpnew_cast_multi.sv`
- `src/main/hw/snitch/src/snitch_regfile_latch.sv`
- `src/main/hw/snitch_cluster/src/snitch_tcdm_fc_interconnect.sv`

## Generated files

Each `src/variants/<variant>/snitch_cluster_wrapper_pkg.sv` is the output of the cluster generator of the upstream tree (`util/clustergen/clustergen.py`, configuration `cfg/yosys-ci.json` for `minimal` and `cfg/default.json` for the others, with the Python packages pinned in `setup.sh` of the package repository).

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
