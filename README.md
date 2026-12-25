# rtl-bench

Open RTL benchmark designs for synthesis, place-and-route and simulation tools.

Each design is real-world RTL from its upstream repository, pinned to a commit and kept as upstream wrote it: no patches, no conversions, no stripped constructs. Each variant comes with:

- a **synthesis view**: top, files, include directories, defines and memory macros;
- **constraints**: clocks, I/O delays, resets and false paths in TOML, with the SDC generated from them, plus any SDC that upstream ships;
- a **simulation view** (where the design has one): a testbench, prebuilt workloads and a pass check, so that the variant runs, for example to record switching activity for power analysis.

The release is a tarball. Tools pin it by hash.

## Designs

<!-- designs:begin -->
| Design | Variant | Upstream | Licence | Source |
|---|---|---|---|---|
| Ara | default | [pulp-platform/ara](https://github.com/pulp-platform/ara) at `ab4158aeeb55` | SHL-0.51 AND Apache-2.0 AND BSD-3-Clause AND Apache-2.0 WITH SHL-2.0 AND Apache-2.0 WITH SHL-2.1 | vendored |
| BlackParrot | unicore | [black-parrot/black-parrot](https://github.com/black-parrot/black-parrot) at `909619a68f35` | BSD-3-Clause AND SHL-0.51 | vendored |
| SonicBOOM | smallv3 | [ucb-bar/chipyard](https://github.com/ucb-bar/chipyard) at `157dd69e49b9` | BSD-3-Clause AND Apache-2.0 AND BSD-2-Clause | vendored |
| BSG Manycore | pod_1x1_4x2y | [bespoke-silicon-group/bsg_manycore](https://github.com/bespoke-silicon-group/bsg_manycore) at `aa62185eca76` | SHL-0.51 AND BSD-3-Clause AND MIT | vendored |
| BSG Manycore | pod_1x1 | [bespoke-silicon-group/bsg_manycore](https://github.com/bespoke-silicon-group/bsg_manycore) at `aa62185eca76` | SHL-0.51 AND BSD-3-Clause AND MIT | vendored |
| Caliptra | core | [chipsalliance/caliptra-rtl](https://github.com/chipsalliance/caliptra-rtl) at `49370266d12c` | Apache-2.0 AND BSD-2-Clause AND Unlicense | vendored |
| Cheshire | default | [pulp-platform/cheshire](https://github.com/pulp-platform/cheshire) at `55650af4adf6` | SHL-0.51 AND Apache-2.0 AND BSD-3-Clause AND Apache-2.0 WITH SHL-2.0 AND Apache-2.0 WITH SHL-2.1 | vendored |
| CV32E40P | default | [pulp-platform/cv32e40p](https://github.com/pulp-platform/cv32e40p) at `e1891cd1f760` | SHL-0.51 AND Apache-2.0 | vendored |
| CVA6 | default | [pulp-platform/cva6](https://github.com/pulp-platform/cva6) at `4c02b24fe7c0` | SHL-0.51 AND BSD-3-Clause AND Apache-2.0 AND Apache-2.0 WITH SHL-2.0 AND Apache-2.0 WITH SHL-2.1 | vendored |
| CVFPU | fp32_fma | [pulp-platform/cvfpu](https://github.com/pulp-platform/cvfpu) at `841b19b9fc01` | Apache-2.0 AND SHL-0.51 | vendored |
| CVFPU | full | [pulp-platform/cvfpu](https://github.com/pulp-platform/cvfpu) at `841b19b9fc01` | Apache-2.0 AND SHL-0.51 | vendored |
| Gemmini | rocket16x16 | [ucb-bar/chipyard](https://github.com/ucb-bar/chipyard) at `157dd69e49b9` | BSD-3-Clause AND Apache-2.0 AND BSD-2-Clause | vendored |
| Ibex | minimal | [lowRISC/ibex](https://github.com/lowRISC/ibex) at `c6edaa4060b1` | Apache-2.0 | vendored |
| Ibex | full | [lowRISC/ibex](https://github.com/lowRISC/ibex) at `c6edaa4060b1` | Apache-2.0 | vendored |
| ITA | default | [pulp-platform/ITA](https://github.com/pulp-platform/ITA) at `ba96519becce` | SHL-0.51 AND Apache-2.0 | vendored |
| MemPool | minpool | [pulp-platform/mempool](https://github.com/pulp-platform/mempool) at `3855df6da189` | Apache-2.0 AND SHL-0.51 | vendored |
| MemPool | mempool | [pulp-platform/mempool](https://github.com/pulp-platform/mempool) at `3855df6da189` | Apache-2.0 AND SHL-0.51 | vendored |
| MemPool | terapool | [pulp-platform/mempool](https://github.com/pulp-platform/mempool) at `3855df6da189` | Apache-2.0 AND SHL-0.51 | vendored |
| Microwatt | core | [antonblanchard/microwatt](https://github.com/antonblanchard/microwatt) at `f341bed306a9` | CC-BY-4.0 | vendored |
| NaxRiscv | rv64 | [SpinalHDL/NaxRiscv](https://github.com/SpinalHDL/NaxRiscv) at `9f452d50560d` | MIT AND BSD-3-Clause AND Apache-2.0 | vendored |
| NEORV32 | default | [stnolting/neorv32](https://github.com/stnolting/neorv32) at `cae866608c89` | BSD-3-Clause | vendored |
| NVDLA | top | [nvdla/hw](https://github.com/nvdla/hw) at `1a65f1f5b482` | LicenseRef-NVDLA-1.0 AND Apache-2.0 | vendored |
| Occamy | full | [pulp-platform/occamy](https://github.com/pulp-platform/occamy) at `d5d0d8320bb6` | SHL-0.51 AND Apache-2.0 AND Apache-2.0 WITH SHL-2.0 AND LGPL-2.1-or-later | vendored |
| Occamy | q2c2 | [pulp-platform/occamy](https://github.com/pulp-platform/occamy) at `d5d0d8320bb6` | SHL-0.51 AND Apache-2.0 AND Apache-2.0 WITH SHL-2.0 AND LGPL-2.1-or-later | vendored |
| OpenTitan Earl Grey | earlgrey | [lowRISC/opentitan](https://github.com/lowRISC/opentitan) at `96c62c527b18` | Apache-2.0 AND SHL-0.51 | vendored |
| O-POPE | default | [pulp-platform/opope](https://github.com/pulp-platform/opope) at `76e544bab5f8` | SHL-0.51 AND Apache-2.0 | vendored |
| PULP C910 | default | [pulp-platform/pulp-c910](https://github.com/pulp-platform/pulp-c910) at `896e5d339480` | SHL-0.51 AND Apache-2.0 | vendored |
| RedMulE | default | [pulp-platform/redmule](https://github.com/pulp-platform/redmule) at `4c7bdf3c4648` | SHL-0.51 AND Apache-2.0 | vendored |
| Saturn | rocketv256d128 | [ucb-bar/chipyard](https://github.com/ucb-bar/chipyard) at `157dd69e49b9` | BSD-3-Clause AND Apache-2.0 AND BSD-2-Clause | vendored |
| Serial Link | default | [pulp-platform/serial_link](https://github.com/pulp-platform/serial_link) at `164d327b6ebe` | SHL-0.51 AND Apache-2.0 | vendored |
| Snitch Cluster | minimal | [pulp-platform/snitch_cluster](https://github.com/pulp-platform/snitch_cluster) at `3334a6ae5c0e` | Apache-2.0 AND SHL-0.51 | vendored |
| Snitch Cluster | default | [pulp-platform/snitch_cluster](https://github.com/pulp-platform/snitch_cluster) at `3334a6ae5c0e` | Apache-2.0 AND SHL-0.51 | vendored |
| Snitch Cluster | default_latch | [pulp-platform/snitch_cluster](https://github.com/pulp-platform/snitch_cluster) at `3334a6ae5c0e` | Apache-2.0 AND SHL-0.51 | vendored |
| Snitch Cluster | occamy | [pulp-platform/snitch_cluster](https://github.com/pulp-platform/snitch_cluster) at `3334a6ae5c0e` | Apache-2.0 AND SHL-0.51 | vendored |
| Spatz | default | [pulp-platform/spatz](https://github.com/pulp-platform/spatz) at `c4efc376cf04` | Apache-2.0 AND SHL-0.51 | vendored |
| SPI Host | default | [pulp-platform/opentitan_peripherals](https://github.com/pulp-platform/opentitan_peripherals) at `cd3153de2783` | Apache-2.0 AND SHL-0.51 | vendored |
| Taxi | eth_phy_10g | [fpganinja/taxi](https://github.com/fpganinja/taxi) at `cc70b270b910` | CERN-OHL-S-2.0 AND MIT | vendored |
| Taxi | kc705_gmii | [fpganinja/taxi](https://github.com/fpganinja/taxi) at `cc70b270b910` | CERN-OHL-S-2.0 AND MIT | vendored |
| Vortex | default | [vortexgpgpu/vortex](https://github.com/vortexgpgpu/vortex) at `ca18837bd087` | Apache-2.0 | vendored |
| CORE-V Wally | rv64gc | [openhwfoundation/cvw](https://github.com/openhwfoundation/cvw) at `90259bdca99c` | (Apache-2.0 WITH SHL-2.1) AND MIT AND Apache-2.0 | vendored |
| XiangShan | minimal | [OpenXiangShan/XiangShan](https://github.com/OpenXiangShan/XiangShan) at `0303f76a84fd` | MulanPSL-2.0 AND Apache-2.0 AND BSD-3-Clause | vendored |
<!-- designs:end -->

Generated from `designs/*/design.toml` by `rtl-bench table`.

## Layout

```
designs/<design>/
  design.toml     source, licence and variants (schema: docs/schema.md)
  src/            upstream files as they are (empty for designs included by reference)
  recipe/         how src/ was produced: file-list resolution, generator runs and their options
  sim/            testbench files, workload images, expected results
  constraints/    SDC shipped by upstream, unmodified
```

## Rules

- **Upstream as is.** Sources are copied from the pinned commit without change. The designs that come from the package of `pulp-platform/eda-benchmarks` have the files of that package; it patches some of them, and the patches are in `recipe/patches/`. Generated RTL (Chisel, register tops, crossbars) is the output of a recorded generator run, with its version and options in `recipe/`. A design that a tool cannot read is a gap in that tool, not in the package.
- **Licences from the files.** A design is vendored when its licence file allows redistribution; the file is kept next to the sources and its SPDX id is recorded. A design without a licence that allows redistribution is included by reference: `design.toml` names the repository, commit and files, and `rtl-bench fetch` gets them.
- **Every variant runs, or is only elaborated.** CI runs every workload of every variant that has a simulation view in Verilator and checks its pass condition, and elaborates every synthesis view with slang. A variant without a simulation view (`[variant.sim]` is optional) is only elaborated. A variant whose simulation model does not fit a CI runner (occamy, xiangshan) is only elaborated in CI, and its simulation is run on a larger host.
- **Every number has a source.** A clock period, an I/O delay or a cycle count names where it comes from: the upstream SDC or a published paper; a clock period is given only for open PDKs (`docs/constraints.md`).
- **Tool-neutral.** No results of any particular implementation tool live here.

## Use

```
nix develop
rtl-bench check                 # schema, licences, file lists, the Designs table
rtl-bench sim <variant> <workload>
rtl-bench elaborate <variant>   # slang on the synthesis view
rtl-bench sdc <variant> --technology <name>
rtl-bench table                 # regenerate the Designs table
rtl-bench package               # release tarball
```

## Licence

The tooling and metadata of this repository are under the Apache License 2.0 (`LICENSE`). Each design stays under its own licence, named in its `design.toml` and kept in its directory.
