# Recipe of nvdla

`src/` is the folder `nvdla/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh nvdla.top
# benchmarks/nvdla/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/nvdla/main designs/nvdla/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/nvdla/hw | `1a65f1f5b48268accaa47c95f95c2601918be095` |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/nvdla/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 95 file(s) under `src/` do:

- `src/main/outdir/nv_small_256_full/vmod/nvdla/csc/NV_NVDLA_CSC_dl.v`
- `src/main/outdir/nv_small_256_full/vmod/nvdla/nocif/NV_NVDLA_nocif.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_128X11_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_128X6_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_16X128_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_16X14_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_16X16_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_16X256_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_16X272_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_16X64_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_16X66_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_20X16_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_20X288_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_20X32_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_20X80_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_20X8_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_256X4_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_256X7_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_256X8_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_32X16_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_32X32_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_32X64_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_60X22_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_64X10_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_64X14_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_64X16_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_64X18_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_64X32_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_80X14_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_80X15_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_80X18_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_80X9_GL_M2_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_8X130_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_8X258_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMDP_8X66_GL_M1_E2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X128_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X18_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X224_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X256_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X258_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X288_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X32_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X60_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_128X64_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_160X144_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_160X16_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_160X65_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_160X82_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_160X93_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_248X144_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_248X82_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X112_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X113_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X11_GL_M4_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X128_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X144_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X14_GL_M4_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X16_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X64_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_256X80_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_32X128_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_32X130_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_32X192_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_32X224_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_32X256_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_32X272_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_32X288_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_512X40_GL_M4_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_512X56_GL_M4_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_512X64_GL_M4_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_512X72_GL_M4_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_512X8_GL_M4_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_60X168_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_60X42_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_60X84_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X116_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X128_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X130_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X160_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X224_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X226_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X256_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X288_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X64_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_64X66_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X16_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X17_GL_M2_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X226_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X238_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X256_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X288_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X36_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X66_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/rams/model/RAMPDP_80X72_GL_M1_D2.v`
- `src/main/outdir/nv_small_256_full/vmod/vlibs/NV_DW_lsd.v`

## Generated files

The RTL under `src/main/outdir/nv_small_256_full` is the output of the NVDLA generator (`make` in each component directory of `spec/` and `vmod/` of the upstream tree, with Java 17, Perl and `tree.make` for `nv_small_256_full`). The package then replaces the RAM models `vmod/rams/model/RAMDP_*.v` and `RAMPDP_*.v` by black boxes (`recipe/patches/stub_ram_model.py`).

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.

## Kit cells

`kits/<kit>/` (not part of the package of the PULP platform) holds the files that a kit reads in place of three files of `vlibs/`: `CKLNQD12.v`, `CKLNQD12PO4.v` and `LNQD1PO4.v`. The upstream models write the clock gates as a falling-edge flop and an AND, and the lock-up latch as a falling-edge flop. The kit files have the same modules and ports and instantiate the cell of the open library (`dlclkp`/`sdlclkp`/`dlxtn` for sky130, `ICGx1`/`DLLx1` for ASAP7). The other cells of `vlibs/` (AND, OR, mux, scan and reset flops, synchronisers, tie and sink cells) are plain logic and stay as they are. `rtl-bench elaborate nvdla.top --kit sky130` reads the list with the swap.
