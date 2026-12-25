# Recipe of spatz

`src/` is the folder `spatz/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh spatz.default
# benchmarks/spatz/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/spatz/main designs/spatz/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/spatz | `c4efc376cf04b35ede6548ac5444cd83b0a9a770` |
| `dependencies/apb` | https://github.com/pulp-platform/apb | `77ddf073f194d44b9119949d2421be59789e69ae` |
| `dependencies/axi` | https://github.com/pulp-platform/axi | `da423834b45f2e1878ecb28a11dc5b72b437f9c1` |
| `dependencies/axi_stream` | https://github.com/pulp-platform/axi_stream | `54891ff40455ca94a37641b9da4604647878cc07` |
| `dependencies/cluster_icache` | https://github.com/pulp-platform/cluster_icache | `64e21ae455bbdde850c4df13bef86ea55ac42537` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `9afda9abb565971649c2aa0985639c096f351171` |
| `dependencies/fpnew` | https://github.com/pulp-platform/cvfpu | `a8e0cba6dd50f357ece73c2c955d96efc3c6c315` |
| `dependencies/fpu_div_sqrt_mvp` | https://github.com/pulp-platform/fpu_div_sqrt_mvp | `86e1f558b3c95e91577c41b2fc452c86b04e85ac` |
| `dependencies/idma` | https://github.com/pulp-platform/iDMA | `ff5d56fffb3767814db88d6bf8f381974ea33aa5` |
| `dependencies/obi` | https://github.com/pulp-platform/obi | `0155fc34e900c7c884e081c0a1114a247937ff69` |
| `dependencies/register_interface` | https://github.com/pulp-platform/register_interface | `146501d80052b61475cdc333d3aab4cd769fd5dc` |
| `dependencies/riscv-dbg` | https://github.com/pulp-platform/riscv-dbg | `122510063a02e0d012f0497ffdbafca53d4e716b` |
| `dependencies/scm` | https://github.com/pulp-platform/scm | `472f99affe44ff7b282b519c047a3cfeb35b16c6` |
| `dependencies/tech_cells_generic` | https://github.com/pulp-platform/tech_cells_generic | `7968dd6e6180df2c644636bc6d2908a49f2190cf` |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/spatz/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 2 file(s) under `src/` do:

- `src/dependencies/fpnew/src/fpnew_cast_multi.sv`
- `src/dependencies/idma/src/idma_pkg.sv`

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
