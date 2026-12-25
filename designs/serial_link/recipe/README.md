# Recipe of serial_link

`src/` is the folder `serial_link/` of the benchmark package of the PULP platform (https://github.com/pulp-platform/eda-benchmarks, release v0.1.0, commit `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2`), file for file, without its flow files (`variants/<variant>/filelist.f`, `yosys-slang.args` and the technology folders). Nothing under `src/` is edited here. The package prepares the sources: it takes the upstream tree at a pinned commit, applies patches, resolves the dependencies and exports the files that the synthesis tops reach.

## Reproduce

```
git clone https://github.com/pulp-platform/eda-benchmarks /path/to/eda-benchmarks
git -C /path/to/eda-benchmarks checkout 03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2
/path/to/eda-benchmarks/setup.sh serial_link.default
# benchmarks/serial_link/ is the package folder
diff -r /path/to/eda-benchmarks/benchmarks/serial_link/main designs/serial_link/src/main
```

`setup.sh` needs network access (submodules, Bender). The dependencies are those of the `Bender.lock` of the package repository.

## Upstream

| tree in `src/` | repository | commit |
|---|---|---|
| `main` | https://github.com/pulp-platform/serial_link | `164d327b6ebe72c8d72c93e9d7c7169fa41d9b16` |
| `dependencies/apb` | https://github.com/pulp-platform/apb | `77ddf073f194d44b9119949d2421be59789e69ae` |
| `dependencies/axi` | https://github.com/pulp-platform/axi | `a8c53cee2520d328d390c507c88818e8ac144c8c` |
| `dependencies/axi_stream` | https://github.com/pulp-platform/axi_stream | `54891ff40455ca94a37641b9da4604647878cc07` |
| `dependencies/common_cells` | https://github.com/pulp-platform/common_cells | `1281545696eb3fcba50ec5b4275993476a3c710e` |
| `dependencies/tech_cells_generic` | https://github.com/pulp-platform/tech_cells_generic | `3a3de73632a06826b1bd9c65a0a2e92b32016845` |
| `support`, `variants/<variant>/*.sv`, `constraints/` | https://github.com/pulp-platform/eda-benchmarks | `03d3d0ee9331ac1c54a535b5f8b86738bcb9eca2` |

## Patches

The package patches the upstream trees for its flows (`recipe/patches/`, from `patches/serial_link/` of the package repository). The files that it changed start with the line `// Modified by pulp-benchmarks: benchmark compatibility changes.`; 1 file(s) under `src/` do:

- `src/main/src/slink_phys_layer.sv`

## Views

`variants/<variant>/synth.f` is `variants/<variant>/filelist.f` of the package without its `+incdir+` and `+define+` lines, with the paths from the root of the design (`../../main/x` becomes `src/main/x`, a file next to the list becomes `src/variants/<variant>/x`). The `+incdir+` lines are `include_dirs`, the `+define+` lines are `defines`, in the order of the list. `yosys-slang.args` is `frontend_flags`. `--compat=vcs` and `--allow-use-before-declare` are the options that `common/yosys.tcl` of the package passes to Slang for every variant (`slang_flags`); the others of that command (`--compat-mode`, `--best-effort-hierarchy`, `--error-limit`) only configure the Yosys plug-in. The top of each variant is its `TOP` in `targets.mk` of the package.

The clock names, ports and periods are the `create_clock` commands of the ASAP7 SDC of the package (`constraints/<variant>.asap7.sdc`, unmodified). The package README calls them approximate synthesis targets, not measured frequencies. `resets` are the reset inputs that the SDC excludes from timing (`set_false_path -from`). The SDC is listed in `sdc`; no I/O delay fraction is given, because the SDC sets its own delays.

## Left out

The Yosys flows of the package (`common/`, `variants/<variant>/asap7/yosys.tcl`, `technologies/`, `Makefile`): they are choices of its own flow, not design data.
