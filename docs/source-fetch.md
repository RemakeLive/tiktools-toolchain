# Locked Cargo source downloads

[Issue #1](https://github.com/RemakeLive/tiktools-toolchain/issues/1) tracks upstream Vize download time. Both compilers still resolve the upstream Vize commit from `Cargo.lock`. The build keeps the pinned Rust release and the Linux and Windows checks.

## Before the change

The [v0.1.2 release run](https://github.com/RemakeLive/tiktools-toolchain/actions/runs/49846387332) took 15m56s from run creation to completion. The previous [v0.1.1 run](https://github.com/RemakeLive/tiktools-toolchain/actions/runs/49839594729) took 7m57s. These runs used different source revisions and runners.

| v0.1.2 job | First Git fetch (UTC) | First crate compiled (UTC) | Interval |
| --- | --- | --- | --- |
| [Linux release](https://github.com/RemakeLive/tiktools-toolchain/actions/runs/49846387332/job/153593429123) | 16:31:13.086 | 16:34:19.802 | 186.7 s |
| [Windows release](https://github.com/RemakeLive/tiktools-toolchain/actions/runs/49846387332/job/153593430099) | 16:28:47.862 | 16:34:31.285 | 343.4 s |

The interval includes registry access and checkout work, so it is broader than Vize network transfer alone. The logs show Oxc, tsrs and Microsoft TypeScript submodules. Vize already excludes its test-only submodules from automatic checkout. The same locked Git refs were fetched directly with depth one on Linux. The resulting packs totalled roughly 228 MiB. The four concurrent probes took 23 seconds for Vize, 4 for Oxc, 9 for tsrs and 16 for TypeScript, independently. These commands omit Cargo registry access and source checkout, so their timings do not represent the whole job.

## After the change

The fetch step adds depth one only for Cargo's exact commit refspecs against Vize and those three upstream repositories. Git still validates the objects, and Cargo still selects the locked commit and corresponding submodule revisions. If a shallow fetch fails, the shim retries Cargo's original command. A small Rust executable implements the same policy on Linux and Windows. Only the initial fetch command uses it. Windows retains its short Cargo home.

Both platforms record the locked fetch separately and then repeat it offline to verify the saved inputs cover the target. The cache contains Git repositories and registry downloads. It excludes build output. The default branch populates caches for matching OS, architecture, target and lockfile, with a same-target fallback for previous lockfiles. Linux test and release jobs use the same Cargo home path to share the cache. To warm both platforms before tagging, dispatch the workflow on `main`, then wait for it to succeed. Windows uses a separate v2 key to avoid restoring full Git history from the original cache.

Compare the cache restore step and the fetch timing together. A fast fetch after a slow restore overstates the gain. For each platform, record an empty cache run, a rerun with a restored cache, and the elapsed time to the required result. The [initial Linux pull request](https://github.com/RemakeLive/tiktools-toolchain/actions/runs/49854442858) spent 52 seconds on the cold composite step. The [main run](https://github.com/RemakeLive/tiktools-toolchain/actions/runs/49855415648) spent 61 seconds including cache creation. In the [manual build](https://github.com/RemakeLive/tiktools-toolchain/actions/runs/49855763298) the Linux test runner spent 12 seconds and the release container spent 20 seconds restoring and validating the 489 MiB cache. The first Windows run still fetched full history, spending 506 seconds to populate a 5.79 GiB archive. This motivated the Windows v2 cache and native shim.

On a local Linux run with Rust 1.100.1 and an empty Cargo home on disk, the full locked fetch with the shim completed in 101.24 seconds, including registry downloads. Repeating the same command without the shim took 0.50 seconds, and the offline check took 0.53 seconds. Vize and the three submodule commits matched their pins. The populated Git cache used 1.7 GiB and the registry used 292 MiB before archiving. These local data points exclude hosted cache restore and are not directly comparable to the hosted baseline.
