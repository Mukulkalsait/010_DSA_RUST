

### Groups F to J — Systems, I/O, Concurrency, Networking & Unix FFI

| Status | Code | Document | Modules Covered | Key Focus |
| :---: | :--- | :--- | :--- | :--- |
| [ ] | **F01** | [`F01_FileSystem.md`](./00_Docs/F01_FileSystem.md) | `std::fs`, `std::path`, `std::env`, `std::process` | Atomic file writes, directory walking, env/CLI args, `Command` spawning & piping |
| [ ] | **G01** | [`G01_InputOutput.md`](./00_Docs/G01_InputOutput.md) | `std::io` | `Read`, `Write`, `BufRead`, `Seek`, `BufReader`/`BufWriter`, `Cursor`, locked `stdio` |
| [ ] | **H01** | [`H01_Concurrency.md`](./00_Docs/H01_Concurrency.md) | `std::thread`, `std::sync`, `std::sync::atomic` | `thread::scope`, `mpsc` channels, `Condvar`, `Barrier`, CAS loops, memory `Ordering` |
| [ ] | **I01** | [`I01_Networking.md`](./00_Docs/I01_Networking.md) | `std::net` | `TcpListener`, `TcpStream` (half-close, `try_clone`), `UdpSocket`, `SocketAddr` |
| [ ] | **J01** | [`J01_Platform_specific_interfaces.md`](./00_Docs/J01_Platform_specific_interfaces.md) | `std::ffi`, `std::os::fd`, `std::os::unix` | `CString`/`CStr`, `OwnedFd`/`BorrowedFd`, `pread`/`pwrite`, `UnixStream`, `CommandExt::exec` |
