# Recipe of cva6

`src/` is the folder `cva6/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh cva6.default
# benchmarks/cva6/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/cva6/main designs/cva6/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/cva6 | `4c02b24fe7c04690f626776a92274da24f80d1da` |
| `dependencies/axi` | https://github.com/pulp-platform/axi | `9251564ed67e3e71adf46dbeba62ef4435d2524c` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `1281545696eb3fcba50ec5b4275993476a3c710e` |
| `dependencies/fpnew` | https://github.com/pulp-platform/cvfpu | `e5aa6a01b5bbe1675c3aa8872e1203413ded83d1` |
| `dependencies/fpu_div_sqrt_mvp` | https://github.com/pulp-platform/fpu_div_sqrt_mvp | `86e1f558b3c95e91577c41b2fc452c86b04e85ac` |
| `core/cache_subsystem/hpdcache` of the CVA6 tree | https://github.com/openhwgroup/cv-hpdcache | `04de80896981527c34fbbd35d7b1ef787a082d7c` (submodule) |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/cva6/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 4 file(s) under `src/` do:

- `src/dependencies/fpnew/src/fpnew_cast_multi.sv`
- `src/main/core/controller.sv`
- `src/main/core/cva6.sv`
- `src/main/core/include/aes_pkg.sv`

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

## Files with an outdated header

These files carry an outdated header ("not yet released ... redistribution strictly forbidden without written permission from ETH Zurich"). The PULP project publishes them under the licence of their repository: `src/main/common/local/util/find_first_one.sv`.

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
