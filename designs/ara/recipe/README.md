# Recipe of ara

`src/` is the folder `ara/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh ara.default
# benchmarks/ara/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/ara/main designs/ara/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/ara | `ab4158aeeb552a5b6f9aebed7fca0e51aa003534` |
| `dependencies/apb` | https://github.com/pulp-platform/apb | `77ddf073f194d44b9119949d2421be59789e69ae` |
| `dependencies/axi` | https://github.com/pulp-platform/axi | `853ede23b2a9837951b74dbdc6d18c3eef5bac7d` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `c27bce39ebb2e6bae52f60960814a2afca7bd4cb` |
| `dependencies/cva6` | https://github.com/pulp-platform/cva6 | `99eac9a649001bdf5b8f9da52e0ca73d5c48db1c` |
| `dependencies/fpnew` | https://github.com/pulp-platform/cvfpu | `e5aa6a01b5bbe1675c3aa8872e1203413ded83d1` |
| `dependencies/fpu_div_sqrt_mvp` | https://github.com/pulp-platform/fpu_div_sqrt_mvp | `86e1f558b3c95e91577c41b2fc452c86b04e85ac` |
| `dependencies/tech_cells_generic` | https://github.com/pulp-platform/tech_cells_generic | `7968dd6e6180df2c644636bc6d2908a49f2190cf` |
| `core/cache_subsystem/hpdcache` of the CVA6 tree | https://github.com/openhwgroup/cv-hpdcache | `04de80896981527c34fbbd35d7b1ef787a082d7c` (submodule) |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/ara/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 3 file(s) under `src/` do:

- `src/dependencies/fpnew/src/fpnew_cast_multi.sv`
- `src/main/hardware/include/ara_pkg.sv`
- `src/main/hardware/src/ara_dispatcher.sv`

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

## Files with an outdated header

These files carry an outdated header ("not yet released ... redistribution strictly forbidden without written permission from ETH Zurich"). The PULP project publishes them under the licence of their repository: `src/dependencies/cva6/common/local/util/find_first_one.sv`.

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
