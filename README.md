# abi (kavrion-abi)

`repos/abi` aloja el crate neutral `kavrion-abi` (import `kavrion_abi`):
el contrato de la ABI nativa de Kavrion, **Kavrion Native ABI 1 (KNA-1)**.

Define errores semánticos propios, tipos escalares y de tiempo (`Timespec`,
`PeerCredentials`, `CLOCK_*` y el módulo `time`), flags neutrales, handles
opacos con derechos y `HandleInfo`, capacidades, atributos de montaje,
identidad del producto, identificadores de personalidad ABI, la tabla versionada
de syscalls KNA-1, los contratos de memoria e IPC, metadata de ficheros
(`FileMetadata`, `FsDirEntry`, `FileKind`) y timers (`TimerSpec`, `TimerFlags`).
No contiene `errno`, números de syscall ni estructuras `repr(C)` de Linux: esos
viven en la capa opcional `abi-linux`, que traduce su contrato a estas
primitivas neutrales. Todos los layouts POSIX/Linux de tiempo, terminal,
límites y señales (`Timeval`, `Itimerval`, `Itimerspec`, `Termios`, `WinSize`,
`Rlimit`, `UtsName`, `SockaddrIn`, `SigEvent`, `SignalfdSiginfo`) viven en
`repos/abi-linux/src/structs.rs`; las constantes `SEEK_DATA`/`SEEK_HOLE` están
en `abi_linux::types::seek`.

Estado actual: contrato neutral KNA-1 de Fase 2/3, base de servicios y
personalidades; el crate es `no_std`, sin dependencias, con
`#![forbid(unsafe_code)]` y 37 tests de host. `feature::KNA1` anuncia
`HANDLES`, `IPC`, `EVENT_QUEUE`, `HANDLE_FS`, `TIMERS`, `VM` (bit 8), `CONSOLE`
y `TIME`; `ASYNC_SOCKETS` y `TASK_SPAWN` quedan reservados. `ipc_hub` acota
handles de `VmObject`/`Mapping`/`File`/`Directory`/`Timer`, canales, timers y
mappings VM sin locks ni allocations; `memory` define W^X, flags y límites VM;
`types` añade la metadata FS neutral y `ipc` el `TimerSpec` neutral. El package
y el crate son `kavrion-abi` (import `kavrion_abi`) en el repositorio
`repos/abi` (antes `kernel-abi`). Tras el corte de extracción/neutralización de
2026-12-30, `kernel-services` expone hooks/APIs neutrales y no conserva
uAPI/tablas Linux, mientras `abi-linux` concentra la traducción Linux (ver
[`docs/estado.md`](docs/estado.md)). El servicio neutral `kernel-services`
(`repos/services`) suma 773 tests y la personalidad Linux opcional `abi-linux`
880 tests con el default (60 de contrato + 820 de adaptador) y 60 standalone.

| Documento | Contenido |
|---|---|
| [docs/contrato.md](docs/contrato.md) | Propósito, tabla de módulos, reglas del contrato y relación con las capas externas. |
| [docs/estado.md](docs/estado.md) | Estado actual, fases del refactor, límites y pendientes. |
| [docs/uso.md](docs/uso.md) | Build, verificación y dependencia del workspace. |
| [docs/licencia.md](docs/licencia.md) | Licencia doble y referencias. |
| [docs/tecnica.md](docs/tecnica.md) | Decisiones de diseño, API pública, versionado y fases. |
| [docs/estructura.md](docs/estructura.md) | Árbol de `src/`, responsabilidades, mapa de módulos y límites. |

Índice completo: [docs/README.md](docs/README.md).

Licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor; ver
[LICENSE](LICENSE), [LICENSE-GPL-3.0](LICENSE-GPL-3.0) y
[COMMERCIAL.md](COMMERCIAL.md).
