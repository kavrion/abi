# abi (kavrion-abi)

`repos/abi` aloja el crate neutral `kavrion-abi` (import `kavrion_abi`):
el contrato de la ABI nativa de Kavrion, **Kavrion Native ABI 1 (KNA-1)**.

Define errores semánticos propios, tipos escalares y de tiempo (incluidos
`Timespec`, `Timeval`, `Rlimit`, `Termios`, `WinSize`, `Itimerval`,
`Itimerspec`, `PeerCredentials`, `CLOCK_*` y el módulo `time`), flags neutrales,
handles opacos con derechos, capacidades, atributos de montaje, identidad del
producto, identificadores de personalidad ABI, la tabla versionada de syscalls
KNA-1 y los contratos de memoria e IPC. No contiene `errno`, números de syscall
ni estructuras `repr(C)` de Linux: esos viven en la capa opcional `abi-linux`,
que traduce su contrato a estas primitivas neutrales. Los structs `UtsName`,
`SockaddrIn`, `SigEvent` y `SignalfdSiginfo` tampoco están en el contrato
neutral: se movieron a `repos/abi-linux/src/structs.rs` y `abi-linux` los
mantiene en su frontera Linux.

Estado actual: contrato neutral KNA-1 de Fase 2/3, base de servicios y
personalidades; el crate es `no_std`, sin dependencias, con
`#![forbid(unsafe_code)]` y 22 tests de host. El package y el crate son
`kavrion-abi` (import `kavrion_abi`) en el repositorio `repos/abi` (antes
`kernel-abi`). El servicio neutral `kernel-services` (`repos/services`) suma
779 tests y la personalidad Linux opcional `abi-linux` 404 tests (49
standalone).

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
