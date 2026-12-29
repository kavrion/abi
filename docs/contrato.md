# abi — contrato

## Propósito

`repos/abi` contiene el crate neutral `kavrion-abi` (import
`kavrion_abi`), que define el contrato **Kavrion Native ABI 1 (KNA-1)**. Es la
frontera común entre el núcleo de Kavrion, los servicios del kernel y las
personalidades ABI. No describe ninguna ABI de usuario concreta por sí mismo:
las personalidades traducen su contrato externo a estas primitivas.

El crate es deliberadamente puro: tipos, constantes, flags, handles y
estructuras de contrato. No implementa syscalls, no accede a memoria y no
depende de Linux ni de ningún otro crate.

## Contenido

| Módulo | Qué define |
|---|---|
| `error` | `KvError` (`repr(u16)`, 60 variantes con código 1..=60), `ALL`, `code`, `name`, `from_code`, `KvResult`; codificación de estado `as_status`/`from_status`/`is_success` en el rango negativo propio `-0x1000_0000 - code`, disjunto de los errores de Linux. |
| `types` | Newtypes `Pid`/`Uid`/`Gid`/`Mode`/`Dev`/`Ino`/`Off`/`Size`/`ClockId`; `NSEC_PER_SEC`, `NSEC_PER_SEC_U64`, `USEC_PER_SEC`; `Timespec` (16 bytes), `Timeval` (16), `PeerCredentials` (12), `Rlimit` (16), `Termios` (36), `WinSize` (8), `Itimerval`/`Itimerspec` (32); `CLOCK_REALTIME=0`..`CLOCK_BOOTTIME=7`; módulo `seek` (`SET`, `CUR`, `END`, `DATA`, `HOLE`). `UtsName`, `SockaddrIn`, `SigEvent` y `SignalfdSiginfo` no están aquí: se movieron a `repos/abi-linux/src/structs.rs`. |
| `time` | Reexporta `CLOCK_*`, `USEC_PER_SEC`, `NSEC_PER_SEC`, `NSEC_PER_SEC_U64`, `Timespec`, `Timeval`, `Itimerspec` e `Itimerval` desde `types`. |
| `flags` | `OpenFlags` (`RDONLY`, `WRONLY`, `RDWR`, `CREAT`, `EXCL`, `TRUNC`, `APPEND`, `NONBLOCK`, `DSYNC`, `DIRECT`, `DIRECTORY`, `NOFOLLOW`, `CLOEXEC`, `SYNC`, `PATH`, `TMPFILE`), `AccessMode` (`READ`, `WRITE`, `EXEC`, `F_OK`), módulo `xattr` (`CREATE`, `REPLACE`, `NAME_MAX`, `SIZE_MAX`, `LIST_MAX`) y alias `XATTR_*`. |
| `caps` | Números neutrales de capacidad `0..=40` sin prefijo `CAP_` (`CHOWN`..`CHECKPOINT_RESTORE`), `LAST_CAP=40`, `ALL`, `has(mask, cap)` y `attenuate(parent, requested)`. |
| `mount` | Bits neutrales de atributos de montaje: `RDONLY`, `NOSUID`, `NODEV`, `NOEXEC`, `ATIME_MASK`, `RELATIME`, `NOATIME`, `STRICTATIME`, `NODIRATIME`, `IDMAP`, `NOSYMFOLLOW` y `SUPPORTED` (excluye `IDMAP`). |
| `identity` | Identidad del producto: `PRODUCT`, `PRODUCT_VERSION`, `RELEASE`, `VERSION`, `MACHINE`, `VERSION_LINE`, `OS_RELEASE`, `VERSION_SYSCTL`. No define `SYSNAME`; la capa Linux opcional añade el valor que requiere su userland. |
| `handle` | `Handle(u64)` con índice de 32 bits y generación de 32 bits (`generation << 32 | index`), `Rights(u64)` con derechos explícitos y atenuables, y `ObjectKind` (`repr(u16)`, 14 clases). |
| `abi` | `AbiId` (`UNKNOWN=0`, `NATIVE=1`, `LINUX=2`), bits `ABI_CAP_*` (`NONE`, `NATIVE`, `LINUX_COMPAT`, `HANDLE_TRANSFER`, `COEXISTENT`, `ABI_CAPABILITIES`), `AbiDescriptor`, `AbiDescriptor::NATIVE` y el trait `AbiPersonality`. |
| `syscall` | Versión KNA-1 (`KNA_VERSION_MAJOR=1`, `KNA_VERSION_MINOR=0`), números `nr` de `VERSION=0` a `TIMER_SET=25` con `NEXT=26`, bits de característica `feature::*`, `KnaVersion`, `SyscallRequest` y `name(number)`. |
| `memory` | `VmProtection` (`NONE`, `READ`, `WRITE`, `EXEC`) con validación W^X y `VmMapFlags` (`FIXED`, `SHARED`, `RESERVE`, `GUARD`, `LAZY`) con validación cerrada. |
| `ipc` | `MessageKind`, `MessageHeader` (16 bytes), límites `MAX_PAYLOAD`/`MAX_HANDLES`, `ChannelLimits`, `ChannelFlags`, `Message`, `EventMask`, `Deadline` y `EventRecord` (24 bytes). |

La API reexportada desde la raíz del crate está documentada en
[`tecnica.md`](tecnica.md) §4 y en [`estructura.md`](estructura.md) §2.

## Reglas del contrato

- `no_std` fuera de tests, sin dependencias externas y con
  `#![forbid(unsafe_code)]`; `alloc` se usa solo para los vectores de `Message`
  y para los tests.
- Solo se añade; nunca se rompe. Los números de syscall KNA-1, los códigos de
  `KvError`, los bits de flags/capacidades/montaje y los layouts `repr(C)` son
  superficie ABI versionada: no se renumeran, reordenan ni cambian de tamaño.
- Las syscalls nuevas empiezan en `nr::NEXT` y avanzan el contador; las
  características nuevas se declaran con un bit `feature::*` nuevo.
- `repr(C)` y `repr(transparent)` en todo lo que cruza la frontera; los tests
  fijan tamaños, offsets y códigos.
- Los errores neutrales son `KvError`/`KvResult`; el valor crudo de error es
  negativo y propio de KNA-1. Cualquier traducción a errores de otra ABI
  pertenece a la personalidad correspondiente.
- Ninguna regla, tipo ni número de Linux entra en este crate. La capa opcional
  `abi-linux` es la única que modela y traduce el contrato Linux; `abi-native`
  depende directamente de `kavrion-abi` sin pasar por ella.

## Relación con las capas externas

- `abi-native`: personalidad por defecto (`AbiId::NATIVE`) y adaptador directo
  al dispatcher KNA-1; solo depende de `kavrion-abi`.
- `abi-linux`: personalidad opcional (`AbiId::LINUX`) con el contrato Linux
  x86_64 movido, la traducción `convert` entre `KvError` y su error Linux y el
  adaptador `LinuxPersonality`.
- `kernel-services` (`repos/services`, 779 tests): servicios neutrales sobre
  `KvError`/`KvResult`, los tipos neutrales de este crate y hooks ABI
  neutrales; no depende de `abi-linux` ni `abi-native`.
- Kernel: `repos/kernel/src/abi.rs` registra `NativePersonality` siempre y
  `LinuxPersonality` solo con la feature `abi-linux`; enruta según el `AbiId`
  de cada tarea. El default de `kernel` es native-only y sin la feature ejecuta
  `src/native.rs`; el perfil Arch-compat activa `abi-linux` explícitamente.
  `kernel-user` usa `abi-linux` con `default-features = false` (solo contrato) e
  `repos/abi-linux` incluye manifiesto `abi-linux.toml` y `PKGBUILD` de
  `kavrion-abi-linux`.

## Referencias canónicas

- Decisiones de diseño, API pública y versionado: [`tecnica.md`](tecnica.md).
- Archivos, módulos, tests y límites: [`estructura.md`](estructura.md) y
  [`docs/README.md`](README.md).
- Estado, fases y pendientes: [`estado.md`](estado.md).
