# Recipe of mempool

`src/` is the folder `mempool/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh mempool.minpool mempool.mempool mempool.terapool
# benchmarks/mempool/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/mempool/main designs/mempool/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/mempool | `3855df6da1893a5d18f34f3feaca5486d681738e` |
| `dependencies/apb` | https://github.com/pulp-platform/apb | `77ddf073f194d44b9119949d2421be59789e69ae` |
| `dependencies/axi` | https://github.com/pulp-platform/axi | `ac5deb3ff086aa34b168f392c051e92603d6c0e2` |
| `dependencies/cluster_icache` | https://github.com/pulp-platform/cluster_icache | `0e1fb6751d9684d968ba7fb40836e6118b448ecd` |
| `dependencies/cluster_interconnect` | https://github.com/pulp-platform/cluster_interconnect | `7d0a4f8acae71a583a6713cab5554e60b9bb8d27` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `13f28aa0021fc22c0d01a12d618fda58d2c93239` |
| `dependencies/fpnew` | https://github.com/pulp-platform/cvfpu | `9481d57c161bb160fd294eae07279082bff06698` |
| `dependencies/fpu_div_sqrt_mvp` | https://github.com/pulp-platform/fpu_div_sqrt_mvp | `917dd79cb2dc1a8f43df1a84e0e4231508a980e9` |
| `dependencies/register_interface` | https://github.com/pulp-platform/register_interface | `e25b36670ff7aab3402f40efcc2b11ee0f31cf19` |
| `dependencies/tech_cells_generic` | https://github.com/pulp-platform/tech_cells_generic | `7968dd6e6180df2c644636bc6d2908a49f2190cf` |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/mempool/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 6 file(s) under `src/` do:

- `src/dependencies/fpnew/src/fpnew_cast_multi.sv`
- `src/main/hardware/src/ctrl_registers.sv`
- `src/main/hardware/src/mempool_group.sv`
- `src/main/hardware/src/mempool_sub_group.sv`
- `src/main/hardware/src/mempool_system.sv`
- `src/main/hardware/src/mempool_tile.sv`

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

Four defines are not in the list of the package: `XPULPIMG`, `ZFINX`, `ZQUARTERINX` and `XDIVSQRT`. The makefile of MemPool (`hardware/Makefile`) always passes them, and without them `snitch_pkg` sets the parameters of the same names to `1'bX`, which a `bit` holds as 0: the cores then have no FPU and no DSP unit. The values are the defaults of `config/config.mk` at the upstream commit (`xpulpimg`, `zfinx`, `zquarterinx`, `xDivSqrt`), which no configuration of the three variants overrides.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

## Files with an outdated header

These files carry an outdated header ("not yet released ... redistribution strictly forbidden without written permission from ETH Zurich"). The PULP project publishes them under the licence of their repository: `src/main/hardware/deps/idma/src/axi_dma_backend.sv`, `src/main/hardware/deps/idma/src/axi_dma_data_mover.sv`, `src/main/hardware/deps/idma/src/axi_dma_burst_reshaper.sv`, `src/main/hardware/deps/idma/src/axi_dma_data_path.sv`.

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
