<div align="center">

# rtl-bench

**Real chips to test your chip tools on.**

Open RTL designs for synthesis, place-and-route and simulation, from a small RISC-V core<br>
to a 1024-core system. Each one is pinned, described in one format and checked in CI.

[![ci](https://github.com/craft-eda/rtl-bench/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/craft-eda/rtl-bench/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/craft-eda/rtl-bench?color=2f6f9f)](https://github.com/craft-eda/rtl-bench/releases/latest)
[![Tooling licence: Apache-2.0](https://img.shields.io/badge/tooling-Apache--2.0-2f6f9f)](LICENSE)

[**Download**](https://github.com/craft-eda/rtl-bench/releases/latest) ·
[Designs](#designs) ·
[Getting started](#getting-started) ·
[Format](docs/schema.md) ·
[Constraints](docs/constraints.md)

</div>

## Why rtl-bench

- **Real designs.** Processors, many-core systems, accelerators and interfaces that people build
  chips from, in SystemVerilog, Verilog and VHDL.
- **Ready to read.** One manifest lists the top, files, include directories, defines, parameters,
  memories, clocks and constraints of every variant. No build system of the design is needed.
- **Something to run.** Many variants come with a testbench, prebuilt programs and a pass check,
  for example to record switching activity for power analysis.
- **The same bytes for everyone.** Sources are pinned to a commit, and the release is one
  reproducible archive that you pin by its hash.
- **Every number has a source.** Clock periods and delays name the file or paper they come from.
- **No favourites.** No results of any tool are kept here.

## Getting started

Download the release and check it:

```sh
base=https://github.com/craft-eda/rtl-bench/releases/download/v0.2.0
curl -LO $base/rtl-bench-v0.2.0.tar.gz -LO $base/SHA256SUMS
sha256sum -c SHA256SUMS
tar -xzf rtl-bench-v0.2.0.tar.gz
```

`MANIFEST.toml` then has one entry per variant, with paths relative to the package. The one of
Vortex, shortened:

```toml
[[variant]]
id = "vortex.default"
top = "Vortex"
language = "sv-2017"
synthesis_files = "designs/vortex/variants/default/synth.f"
include_dirs = ["designs/vortex/src/generated/sw", ...]
resets = ["reset"]

[[variant.macros]]
module = "VX_sp_ram_asic"

[[variant.clocks]]
name = "clk"
port = "clk"
```

[docs/schema.md](docs/schema.md) describes every key.

## Designs

<!-- designs:begin -->
**31 designs, 41 variants.** ▶ marks a variant with a testbench and workloads.

### Processor cores

| Design | What it is | Variants | Language |
|---|---|---|---|
| [**BlackParrot**](https://github.com/black-parrot/black-parrot) | Linux-capable RISC-V multicore with a coherent cache system, in SystemVerilog. | `unicore` ▶ | SystemVerilog |
| [**SonicBOOM**](https://github.com/ucb-bar/chipyard) | Out-of-order RISC-V core (SmallBoom) in the Chipyard SoC, as Chisel generates it. | `smallv3` ▶ | SystemVerilog |
| [**CV32E40P**](https://github.com/pulp-platform/cv32e40p) | Compact 32-bit embedded RISC-V core (RV32IMFC with extensions). | `default` | SystemVerilog |
| [**CVA6**](https://github.com/pulp-platform/cva6) | 64-bit application-class RISC-V core (RV64GC, Linux-capable). | `default` | SystemVerilog |
| [**Ibex**](https://github.com/lowRISC/ibex) | 32-bit RISC-V core in two configurations, compact and feature-rich. | `minimal`<br>`full` | SystemVerilog |
| [**Microwatt**](https://github.com/antonblanchard/microwatt) | Open 64-bit OpenPOWER ISA 3.0 processor core with caches, FPU, MMU and Wishbone bus, in VHDL-2008. | `core` ▶ | VHDL |
| [**NaxRiscv**](https://github.com/SpinalHDL/NaxRiscv) | Out-of-order RISC-V core (RV64IMAFDCSU, two-way, Sv39 MMU) that SpinalHDL generates. | `rv64` ▶ | Verilog |
| [**PULP C910**](https://github.com/pulp-platform/pulp-c910) | AXI-wrapped 64-bit T-Head C910 RISC-V core. | `default` | SystemVerilog |
| [**CORE-V Wally**](https://github.com/openhwfoundation/cvw) | Configurable five-stage RISC-V core with caches, MMU and standard peripherals, in SystemVerilog. | `rv64gc` ▶ | SystemVerilog |
| [**XiangShan**](https://github.com/OpenXiangShan/XiangShan) | Out-of-order RISC-V core (the Kunminghu microarchitecture) that Chisel generates, in its MinimalConfig. | `minimal` ▶ | SystemVerilog |

### Systems and many-core clusters

| Design | What it is | Variants | Language |
|---|---|---|---|
| [**BSG Manycore**](https://github.com/bespoke-silicon-group/bsg_manycore) | Tiled manycore of RV32IMAF vanilla cores on a 2D mesh with half-ruche links and cache banks on the north and south edges. | `pod_1x1_4x2y` ▶<br>`pod_1x1` ▶ | SystemVerilog |
| [**Caliptra**](https://github.com/chipsalliance/caliptra-rtl) | Open-source silicon root of trust: a VeeR EL2 core with SHA, HMAC, ECC, AES, key vaults and the Adams Bridge ML-DSA and ML-KEM accelerator. | `core` ▶ | SystemVerilog |
| [**Cheshire**](https://github.com/pulp-platform/cheshire) | Linux-capable RISC-V SoC built around CVA6, with an AXI crossbar and peripherals. | `default` | SystemVerilog |
| [**MemPool**](https://github.com/pulp-platform/mempool) | Shared-L1 many-core RISC-V system in three sizes: 16, 256 and 1024 cores. | `minpool`<br>`mempool`<br>`terapool` | SystemVerilog |
| [**NEORV32**](https://github.com/stnolting/neorv32) | Open 32-bit RISC-V (RV32I/IMAC) microcontroller-class processor SoC with caches, peripherals and Wishbone/XBUS, in VHDL-2008. | `default` ▶ | VHDL |
| [**Occamy**](https://github.com/pulp-platform/occamy) | Many-core RISC-V system of ETH Zurich: a CVA6 host, Snitch clusters in quadrants, an AXI network and HBM2E ports, as its generator writes it. | `full` ▶<br>`q2c2` ▶ | SystemVerilog |
| [**OpenTitan Earl Grey**](https://github.com/lowRISC/opentitan) | Open-source silicon root of trust: the Earl Grey chip with an Ibex core, crypto accelerators and security peripherals. | `earlgrey` ▶ | SystemVerilog |
| [**Snitch Cluster**](https://github.com/pulp-platform/snitch_cluster) | Cluster of small RISC-V cores with a DMA core and a shared L1, in four configurations. | `minimal`<br>`default`<br>`default_latch`<br>`occamy` | SystemVerilog |

### Accelerators and arithmetic units

| Design | What it is | Variants | Language |
|---|---|---|---|
| [**Ara**](https://github.com/pulp-platform/ara) | RISC-V vector accelerator for the CVA6 core. | `default` | SystemVerilog |
| [**CVFPU**](https://github.com/pulp-platform/cvfpu) | Parametric floating-point unit for RISC-V cores, with the FP32 FMA datapath and a multi-format configuration. | `fp32_fma`<br>`full` | SystemVerilog |
| [**Gemmini**](https://github.com/ucb-bar/chipyard) | Systolic-array matrix accelerator (16x16 int8 mesh) with a Rocket core in the Chipyard SoC, as Chisel generates it. | `rocket16x16` ▶ | SystemVerilog |
| [**ITA**](https://github.com/pulp-platform/ITA) | Integer transformer-attention accelerator. | `default` | SystemVerilog |
| [**NVDLA**](https://github.com/nvdla/hw) | NVIDIA deep-learning accelerator in the nv_small_256_full configuration. | `top` | SystemVerilog |
| [**O-POPE**](https://github.com/pulp-platform/opope) | Pipelined outer-product GEMM accelerator. | `default` | SystemVerilog |
| [**RedMulE**](https://github.com/pulp-platform/redmule) | Reduced-precision matrix-multiplication accelerator. | `default` | SystemVerilog |
| [**Saturn**](https://github.com/ucb-bar/chipyard) | RISC-V Vector (RVV 1.0) unit with a 256-bit VLEN and a 128-bit datapath, attached to a Rocket core in the Chipyard SoC, as Chisel generates it. | `rocketv256d128` ▶ | SystemVerilog |
| [**Spatz**](https://github.com/pulp-platform/spatz) | Compact RISC-V vector coprocessor cluster. | `default` | SystemVerilog |
| [**Vortex**](https://github.com/vortexgpgpu/vortex) | Open RISC-V GPGPU with SIMT warps, caches and a kernel management unit, in SystemVerilog. | `default` ▶ | SystemVerilog |

### Interfaces

| Design | What it is | Variants | Language |
|---|---|---|---|
| [**Serial Link**](https://github.com/pulp-platform/serial_link) | Chip-to-chip serial-link controller. | `default` | SystemVerilog |
| [**SPI Host**](https://github.com/pulp-platform/opentitan_peripherals) | SPI host controller of the OpenTitan peripherals, as maintained by the PULP platform. | `default` | SystemVerilog |
| [**Taxi**](https://github.com/fpganinja/taxi) | AXI, AXI-Stream, Ethernet, PCIe and NIC cores in SystemVerilog with interfaces; here the 10GBASE-R PCS and the 1G Ethernet example core of a KC705. | `eth_phy_10g` ▶<br>`kc705_gmii` ▶ | SystemVerilog |

<details>
<summary><b>Pinned commits and licences</b></summary>

| Design | Upstream | Licence | Source |
|---|---|---|---|
| `ara` | [pulp-platform/ara](https://github.com/pulp-platform/ara) at `ab4158aeeb55` | SHL-0.51 AND Apache-2.0 AND BSD-3-Clause AND Apache-2.0 WITH SHL-2.0 AND Apache-2.0 WITH SHL-2.1 | vendored |
| `blackparrot` | [black-parrot/black-parrot](https://github.com/black-parrot/black-parrot) at `909619a68f35` | BSD-3-Clause AND SHL-0.51 | vendored |
| `boom` | [ucb-bar/chipyard](https://github.com/ucb-bar/chipyard) at `157dd69e49b9` | BSD-3-Clause AND Apache-2.0 AND BSD-2-Clause | vendored |
| `bsg-manycore` | [bespoke-silicon-group/bsg_manycore](https://github.com/bespoke-silicon-group/bsg_manycore) at `aa62185eca76` | SHL-0.51 AND BSD-3-Clause AND MIT | vendored |
| `caliptra` | [chipsalliance/caliptra-rtl](https://github.com/chipsalliance/caliptra-rtl) at `49370266d12c` | Apache-2.0 AND BSD-2-Clause AND Unlicense | vendored |
| `cheshire` | [pulp-platform/cheshire](https://github.com/pulp-platform/cheshire) at `55650af4adf6` | SHL-0.51 AND Apache-2.0 AND BSD-3-Clause AND Apache-2.0 WITH SHL-2.0 AND Apache-2.0 WITH SHL-2.1 | vendored |
| `cv32e40p` | [pulp-platform/cv32e40p](https://github.com/pulp-platform/cv32e40p) at `e1891cd1f760` | SHL-0.51 AND Apache-2.0 | vendored |
| `cva6` | [pulp-platform/cva6](https://github.com/pulp-platform/cva6) at `4c02b24fe7c0` | SHL-0.51 AND BSD-3-Clause AND Apache-2.0 AND Apache-2.0 WITH SHL-2.0 AND Apache-2.0 WITH SHL-2.1 | vendored |
| `cvfpu` | [pulp-platform/cvfpu](https://github.com/pulp-platform/cvfpu) at `841b19b9fc01` | Apache-2.0 AND SHL-0.51 | vendored |
| `gemmini` | [ucb-bar/chipyard](https://github.com/ucb-bar/chipyard) at `157dd69e49b9` | BSD-3-Clause AND Apache-2.0 AND BSD-2-Clause | vendored |
| `ibex` | [lowRISC/ibex](https://github.com/lowRISC/ibex) at `c6edaa4060b1` | Apache-2.0 | vendored |
| `ita` | [pulp-platform/ITA](https://github.com/pulp-platform/ITA) at `ba96519becce` | SHL-0.51 AND Apache-2.0 | vendored |
| `mempool` | [pulp-platform/mempool](https://github.com/pulp-platform/mempool) at `3855df6da189` | Apache-2.0 AND SHL-0.51 | vendored |
| `microwatt` | [antonblanchard/microwatt](https://github.com/antonblanchard/microwatt) at `f341bed306a9` | CC-BY-4.0 | vendored |
| `naxriscv` | [SpinalHDL/NaxRiscv](https://github.com/SpinalHDL/NaxRiscv) at `9f452d50560d` | MIT AND BSD-3-Clause AND Apache-2.0 | vendored |
| `neorv32` | [stnolting/neorv32](https://github.com/stnolting/neorv32) at `cae866608c89` | BSD-3-Clause | vendored |
| `nvdla` | [nvdla/hw](https://github.com/nvdla/hw) at `1a65f1f5b482` | LicenseRef-NVDLA-1.0 AND Apache-2.0 | vendored |
| `occamy` | [pulp-platform/occamy](https://github.com/pulp-platform/occamy) at `d5d0d8320bb6` | SHL-0.51 AND Apache-2.0 AND Apache-2.0 WITH SHL-2.0 AND LGPL-2.1-or-later | vendored |
| `opentitan` | [lowRISC/opentitan](https://github.com/lowRISC/opentitan) at `96c62c527b18` | Apache-2.0 AND SHL-0.51 | vendored |
| `opope` | [pulp-platform/opope](https://github.com/pulp-platform/opope) at `76e544bab5f8` | SHL-0.51 AND Apache-2.0 | vendored |
| `pulp_c910` | [pulp-platform/pulp-c910](https://github.com/pulp-platform/pulp-c910) at `896e5d339480` | SHL-0.51 AND Apache-2.0 | vendored |
| `redmule` | [pulp-platform/redmule](https://github.com/pulp-platform/redmule) at `4c7bdf3c4648` | SHL-0.51 AND Apache-2.0 | vendored |
| `saturn` | [ucb-bar/chipyard](https://github.com/ucb-bar/chipyard) at `157dd69e49b9` | BSD-3-Clause AND Apache-2.0 AND BSD-2-Clause | vendored |
| `serial_link` | [pulp-platform/serial_link](https://github.com/pulp-platform/serial_link) at `164d327b6ebe` | SHL-0.51 AND Apache-2.0 | vendored |
| `snitch_cluster` | [pulp-platform/snitch_cluster](https://github.com/pulp-platform/snitch_cluster) at `3334a6ae5c0e` | Apache-2.0 AND SHL-0.51 | vendored |
| `spatz` | [pulp-platform/spatz](https://github.com/pulp-platform/spatz) at `c4efc376cf04` | Apache-2.0 AND SHL-0.51 | vendored |
| `spi_host` | [pulp-platform/opentitan_peripherals](https://github.com/pulp-platform/opentitan_peripherals) at `cd3153de2783` | Apache-2.0 AND SHL-0.51 | vendored |
| `taxi` | [fpganinja/taxi](https://github.com/fpganinja/taxi) at `cc70b270b910` | CERN-OHL-S-2.0 AND MIT | vendored |
| `vortex` | [vortexgpgpu/vortex](https://github.com/vortexgpgpu/vortex) at `ca18837bd087` | Apache-2.0 | vendored |
| `wally` | [openhwfoundation/cvw](https://github.com/openhwfoundation/cvw) at `90259bdca99c` | (Apache-2.0 WITH SHL-2.1) AND MIT AND Apache-2.0 | vendored |
| `xiangshan` | [OpenXiangShan/XiangShan](https://github.com/OpenXiangShan/XiangShan) at `0303f76a84fd` | MulanPSL-2.0 AND Apache-2.0 AND BSD-3-Clause | vendored |

</details>
<!-- designs:end -->

## Work on the designs

Clone the repository and enter `nix develop`, which brings the simulators and checkers. A variant is
named `design.variant`:

```sh
cargo run -- check                           # schema, licences, file lists and the tables above
cargo run -- elaborate vortex.default        # read the synthesis view
cargo run -- sim vortex.default rv32ui-p-add # run a workload and check that it passes
cargo run -- table                           # write the tables above
cargo run -- package --version 0.2.0 --out dist
```

```
designs/<design>/
  design.toml     source, licence and variants
  src/            the upstream files
  recipe/         how src/ was made: generator runs, options and patches
  variants/       file lists of each variant
  sim/            testbench files, workloads, expected results
  constraints/    constraint files of upstream, unmodified
```

## Rules

- **Upstream as it is.** Sources are copied from the pinned commit. Generated RTL is the output of a
  recorded generator run. The PULP designs come from the package of
  [pulp-platform/eda-benchmarks](https://github.com/pulp-platform/eda-benchmarks), which patches some
  files; the patches are in `recipe/patches/` of the design. If a tool cannot read a design, that is a gap in the tool.
- **Licences from the files.** A design is included when its licence allows redistribution. The
  licence files are kept next to the sources.
- **Checked in CI.** Every variant is elaborated, and every workload runs. Two exceptions: the
  simulation models of Occamy and XiangShan are too large for a CI runner, and slang 12.1 cannot
  elaborate `taxi.kc705_gmii`.
- **Periods for open processes only.** A clock period needs a published source for that process
  ([docs/constraints.md](docs/constraints.md)).

## Licence

The tooling and metadata are under the [Apache License 2.0](LICENSE). Each design stays under its own
licence, listed [above](#designs) and kept in its directory.
