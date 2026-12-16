# 07. Host resources and their conclusions

Measured directly on this instabox machine (`lscpu`, `free`, `df`,
cgroups, disk-write test, network latency). Focus: host feasibility per
phase, especially the provider decision (D3 revision to the NVIDIA API).

> **Status: a one-time measurement snapshot — not the current machine
> state.** The numbers in this document were recorded to support the D3
> provider decision (revised 2026-12-09); the original measurement's
> calendar date is not recorded in the repo, and the original snapshot
> is preserved as-is as the record of that decision's origin. A dated
> re-measurement from 2026-12-15 is in the last section of this
> document. Fast-changing numbers — disk usage percentage, ±5.7 GiB free
> space, `target/` and cargo-registry footprints, toolchain versions,
> and network latency — must be **re-measured** before driving new
> decisions. What stands as the decision basis is the qualitative
> conclusion: a host without a GPU, so inference runs remotely (D3).

## What was measured
| Resource | Measured result |
|---|---|
| OS / architecture | Debian 13 (trixie), x86_64 |
| CPU | AMD EPYC, **4 cores** (1 thread/core), no readable cgroup quota |
| RAM | **7.8 GiB total, ±6.6 GiB available**, 4.0 GiB swap (barely used) |
| Project disk (`/data`) | 20 GiB, 72% used at measurement time, ±5.7 GiB free — the tightest resource |
| Disk write | ±1.5 GB/s (64 MiB direct test) — fast |
| GPU | **None** |
| Network | to the NVIDIA endpoint ±40 ms total; to crates.io ±18 ms |
| Toolchain | rustc/cargo 1.99.0, poppler 25.03.0, python3 present; Ollama not installed |
| Build footprint | `target/` ±1.8 GiB; cargo registry ±1.3 GiB (both on `/data`) |

## Per-phase feasibility
The operational numbers in the table below are the original first
measurement's snapshot; today's numbers (8.6 GiB disk free, NVIDIA
latency ±67–73 ms) are in “Re-measurement 2026-12-15” at the end of
this document.

| Phase | Feasible? | Reason |
|---|---|---|
| Scaffold/build | Yes, proven | Rig+reqwest+rustls compiled in ±35 seconds; `verify.sh` green |
| PDF extraction + chunking | Yes, comfortably | Seconds of CPU text work, negligible RAM |
| Local BM25/retrieval | Yes | A ±10k-chunk index is far below RAM |
| Dense embedding **via the NVIDIA API** | Yes, the right choice | 40 ms latency; batches of 32 texts at the operational 30 RPM finish in requests, not minutes |
| **Local-CPU** embedding/chat | Not practical | No GPU: large model downloads onto ±5.7 GiB of remaining disk + slow CPU inference for interactive use |
| Local fine-tuning | No | No GPU; training is separate hosted work (D25) |
| Deploying from this host | Not relevant | The host is for developing/testing, not public serving (D26) |

## Conclusions
1. This host is a very capable **develop-and-test** machine, not a
   model-serving one — as long as inference is remote.
2. The NVIDIA API decision (D3) is confirmed: without a GPU, the local
   alternative loses on disk and speed at once.
3. `/data` disk is the tightest resource: do not download large local
   models on this host; when space runs low, `cargo clean` reclaims
   ±1.8 GiB and a rebuild takes only ±35 seconds — both footprints
   measured **at snapshot time**; re-measure before relying on the
   numbers today.

## Re-measurement 2026-12-15

Measured directly on this sandbox instance during the second audit
round (`lscpu`, `free`, `df`, `rustc`/`cargo --version`,
`pdftotext -v`, `du`, `curl` timing 3×). This instance was created on
2026-12-15 in the same class as the original snapshot (4 vCPU, 8192 MiB
RAM, 20 GiB `/data` disk), so the comparison is meaningful:

| Resource | 2026-12-15 measurement | vs. original snapshot |
|---|---|---|
| OS / architecture | Debian 13 (trixie), x86_64 | same |
| CPU | AMD EPYC, **4 cores** (1 thread/core, `nproc` 4), cgroup quota unreadable | same |
| RAM | **7.8 GiB total, ±5.5 GiB available**, 4.0 GiB swap (barely used) | same class; availability depends on session load |
| Project disk (`/data`) | 20 GiB, **57%** used, **8.6 GiB** free | much emptier → **8.6 GiB** is the current free-disk figure, not ±5.7 GiB |
| GPU | **None** (no `/dev/nvidia*`; `lspci` shows no VGA/3D) | same |
| Network | NVIDIA **±67–73 ms** (3× curl); crates.io **±17–22 ms** | crates.io consistent (±18 ms); NVIDIA slower than the ±40 ms snapshot |
| Toolchain | rustc/cargo **1.99.0**, poppler **25.03.0**, python3 3.13.5 present; Ollama not installed | exactly the same |
| Build footprint | `target/` absent (this checkout was never built); cargo registry **±1.1 GiB** | similar registry (±1.3 GiB); `target/` now zero |

**Comparison conclusion:** the hardware class and every qualitative
feasibility conclusion above are unchanged — still no GPU, still
remote inference (D3), still `/data` disk as the tightest resource.
Only the operational numbers moved: free space is now 8.6 GiB and NVIDIA
latency measured ±67–73 ms in this session. If this instance is ever
replaced, this section stops applying and must be re-measured the same
way.
