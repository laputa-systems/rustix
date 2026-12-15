Prefix: RSTX
Next: 6

# Open work
### RSTX-1 · P3 · Point fork badges at the fork package and CI

- **Area:** documentation
- **Where:** README.md:8-14
- **Problem:** The fork README identifies the Windows-free fork, but its CI, crate and API badges still link to bytecodealliance/rustix and the upstream rustix package. Readers following those badges see upstream status and documentation rather than this fork.
- **Recommendation:** Choose fork-specific status and package links and update the badge destinations when authorized to edit the inherited lines.
- **Fix with:** technical-writing
- **Effort:** S

### RSTX-2 · P3 · Measure representative consumer workloads

- **Area:** performance
- **Where:** benches/mod.rs:50
- **Problem:** The benchmarks time individual stat, fstat, clock and getpid calls; they do not measure a consumer journey, allocations, binary size or end-to-end throughput. A wrapper regression in a real workload can escape this microbenchmark set.
- **Recommendation:** Choose a representative consumer workload with a correctness oracle and resource measurements, then add a bounded comparison and attribution path.
- **Fix with:** refactor-benchmarks
- **Effort:** M

### RSTX-3 · P3 · Keep timed syscall results observable

- **Area:** performance
- **Where:** benches/mod.rs:135-175
- **Problem:** The clock and getpid benchmark loops discard their results without black-boxing or a correctness oracle, so optimizer elimination or hoisting can make the timing unrepresentative. The busy-host getpid run reported sub-nanosecond estimates; that run is not a performance verdict.
- **Recommendation:** Use observable inputs and results, verify completed work, and inspect the compiled workload before using it for comparisons.
- **Fix with:** refactor-benchmarks
- **Effort:** S

### RSTX-4 · P3 · Receive ancillary data without requesting a peer address

- **Area:** network
- **Where:** src/net/send_recv/msg.rs; src/backend/linux_raw/net/syscalls.rs; src/backend/libc/net/syscalls.rs
- **Problem:** laputa-rustix 1.1.6 always supplies sockaddr storage when recvmsg receives a descriptor on an already-connected Unix stream. Manganese's frozen appliance ABI records SCM_RIGHTS with msg_name=NULL. A native x86-64 musl trace of the network-worker TLS bootstrap reported an extra recvmsg argument combination only because the Rustix call requested a source address. A narrow libc receive call with msg_name=NULL lets that caller keep using Rustix's ancillary drain.
- **Recommendation:** Add a connected-socket receive API that leaves msg_name null and independently returns the byte count, flags and owned ancillary messages. Preserve the existing address-returning API. Test a Unix stream pair passing an SCM_RIGHTS descriptor with MSG_CMSG_CLOEXEC, a truncated control buffer with deterministic fd cleanup, and a trace showing msg_name=NULL on Linux. Verify both backends.
- **Fix with:** api-surface-and-module-boundaries
- **Effort:** S

### RSTX-5 · P3 · Expose F_BARRIERFSYNC on Apple targets

- **Area:** filesystem
- **Where:** src/fs/fcntl_apple.rs; src/backend/libc/fs/syscalls.rs (fcntl_fullfsync)
- **Problem:** laputa-rustix 1.1.6 wraps fcntl(F_FULLFSYNC) as rustix::fs::fcntl_fullfsync but has no wrapper for F_BARRIERFSYNC (85), the Apple request that orders a file's writes before later writes without flushing the drive cache. XSH (laputa-systems/xsh, fs.Durability.Barrier) needs it for its durable writes and calls libc::fcntl directly in an unsafe block instead, with its own EINTR retry.
- **Recommendation:** Add rustix::fs::fcntl_barrierfsync beside fcntl_fullfsync for Apple targets in the libc backend (Apple targets never select linux_raw; see build.rs:101-126), with a test that it succeeds on a regular file and a directory on APFS and returns the errno on an unsupported descriptor such as a pipe.
- **Fix with:** none
- **Effort:** S

