# Recipe of cheshire

`src/` is the folder `cheshire/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh cheshire.default
# benchmarks/cheshire/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/cheshire/main designs/cheshire/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/cheshire | `55650af4adf63fa2f445c063983bb91e363b3ff1` |
| `dependencies/apb` | https://github.com/pulp-platform/apb | `77ddf073f194d44b9119949d2421be59789e69ae` |
| `dependencies/apb_uart` | https://github.com/pulp-platform/apb_uart | `8182a85d234417db46fe833533f8536644d3bee3` |
| `dependencies/axi` | https://github.com/pulp-platform/axi | `78831b6feba265d5ee2683bbf42b4150f8a35c43` |
| `dependencies/axi_llc` | https://github.com/pulp-platform/axi_llc | `559bcbd09a5a884dbe31e2d72fd95d024e357f39` |
| `dependencies/axi_riscv_atomics` | https://github.com/pulp-platform/axi_riscv_atomics | `0ac3a78fe342c5a5b9b10bff49d58897f773059e` |
| `dependencies/axi_rt` | https://github.com/pulp-platform/axi_rt | `50153a346b753dc2bc7723c446656a43db35d02d` |
| `dependencies/axi_stream` | https://github.com/pulp-platform/axi_stream | `54891ff40455ca94a37641b9da4604647878cc07` |
| `dependencies/axi_vga` | https://github.com/pulp-platform/axi_vga | `3718b9930f94a9eaad8ee50b4bccc71df0403084` |
| `dependencies/clic` | https://github.com/pulp-platform/clic | `6515a71eb4ae3b143ab912d265e79832b3179a76` |
| `dependencies/clint` | https://github.com/pulp-platform/clint | `d5390a805c20f9226758a152ba1645f61da73349` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `9afda9abb565971649c2aa0985639c096f351171` |
| `dependencies/cva6` | https://github.com/pulp-platform/cva6 | `4c02b24fe7c04690f626776a92274da24f80d1da` |
| `dependencies/fpnew` | https://github.com/pulp-platform/cvfpu | `e5aa6a01b5bbe1675c3aa8872e1203413ded83d1` |
| `dependencies/fpu_div_sqrt_mvp` | https://github.com/pulp-platform/fpu_div_sqrt_mvp | `86e1f558b3c95e91577c41b2fc452c86b04e85ac` |
| `dependencies/idma` | https://github.com/pulp-platform/iDMA | `ff5d56fffb3767814db88d6bf8f381974ea33aa5` |
| `dependencies/irq_router` | https://github.com/pulp-platform/irq_router | `d1d31350b24f3965b3a51e1bc96c71eb34e94db3` |
| `dependencies/obi` | https://github.com/pulp-platform/obi | `0155fc34e900c7c884e081c0a1114a247937ff69` |
| `dependencies/obi_peripherals` | https://github.com/pulp-platform/obi_peripherals | `079894a6cbd4e544c477643d184a4c340bd4e391` |
| `dependencies/opentitan_peripherals` | https://github.com/pulp-platform/opentitan_peripherals | `cd3153de2783abd3d03d0595e6c4b32413c62f14` |
| `dependencies/register_interface` | https://github.com/pulp-platform/register_interface | `5daa85d164cf6b54ad061ea1e4c6f3624556e467` |
| `dependencies/riscv-dbg` | https://github.com/pulp-platform/riscv-dbg | `358f90110220adf7a083f8b65d157e836d706236` |
| `dependencies/serial_link` | https://github.com/pulp-platform/serial_link | `d4e513aebd368d77808c5e6629a1e2729c16eba0` |
| `dependencies/tech_cells_generic` | https://github.com/pulp-platform/tech_cells_generic | `7968dd6e6180df2c644636bc6d2908a49f2190cf` |
| `dependencies/unbent` | https://github.com/pulp-platform/unbent | `e9c9d5cfb635f2d4668c816ce9235798cfecb297` |
| `core/cache_subsystem/hpdcache` of the CVA6 tree | https://github.com/openhwgroup/cv-hpdcache | `04de80896981527c34fbbd35d7b1ef787a082d7c` (submodule) |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/cheshire/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 8 file(s) under `src/` do:

- `src/dependencies/cva6/core/controller.sv`
- `src/dependencies/cva6/core/cva6.sv`
- `src/dependencies/cva6/core/include/aes_pkg.sv`
- `src/dependencies/fpnew/src/fpnew_cast_multi.sv`
- `src/dependencies/idma/src/idma_pkg.sv`
- `src/dependencies/serial_link/src/slink_phys_layer.sv`
- `src/main/hw/cheshire_idma_wrap.sv`
- `src/main/hw/cheshire_soc.sv`

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

## Files with an outdated header

These files carry an outdated header ("not yet released ... redistribution strictly forbidden without written permission from ETH Zurich"). The PULP project publishes them under the licence of their repository: `src/dependencies/cva6/common/local/util/find_first_one.sv`.

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
