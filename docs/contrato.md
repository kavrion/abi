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
| `types` | Newtypes `Pid`/`Uid`/`Gid`/`Mode`/`Dev`/`Ino`/`Off`/`Size`/`ClockId`; `NSEC_PER_SEC`, `NSEC_PER_SEC_U64`, `USEC_PER_SEC`; `Timespec` (16 bytes), `PeerCredentials` (12), `FileKind`, `FileMetadata` (112 bytes), `FsDirEntry` (24 bytes), `FS_NAME_MAX=255`, `FILE_METADATA_VERSION=1`; `CLOCK_REALTIME=0`..`CLOCK_BOOTTIME=7`; módulo `seek`. Los layouts Linux (`UtsName`, `SockaddrIn`, `SigEvent`, `SignalfdSiginfo`) viven en `abi-linux`. |
| `time` | Reexporta `CLOCK_*`, `USEC_PER_SEC`, `NSEC_PER_SEC`, `NSEC_PER_SEC_U64` y `Timespec` desde `types`. |
| `flags` | `OpenFlags` (`RDONLY`, `WRONLY`, `RDWR`, `CREAT`, `EXCL`, `TRUNC`, `APPEND`, `NONBLOCK`, `DSYNC`, `DIRECT`, `DIRECTORY`, `NOFOLLOW`, `CLOEXEC`, `SYNC`, `PATH`, `TMPFILE`), `AccessMode` (`READ`, `WRITE`, `EXEC`, `F_OK`), módulo `xattr` (`CREATE`, `REPLACE`, `NAME_MAX`, `SIZE_MAX`, `LIST_MAX`) y alias `XATTR_*`. |
| `caps` | Números neutrales de capacidad `0..=40` sin prefijo `CAP_` (`CHOWN`..`CHECKPOINT_RESTORE`), `LAST_CAP=40`, `ALL`, `has(mask, cap)` y `attenuate(parent, requested)`. |
| `mount` | Bits neutrales de atributos de montaje: `RDONLY`, `NOSUID`, `NODEV`, `NOEXEC`, `ATIME_MASK`, `RELATIME`, `NOATIME`, `STRICTATIME`, `NODIRATIME`, `IDMAP`, `NOSYMFOLLOW` y `SUPPORTED` (excluye `IDMAP`). |
| `identity` | Identidad del producto: `PRODUCT`, `PRODUCT_VERSION`, `RELEASE`, `VERSION`, `MACHINE`, `VERSION_LINE`, `OS_RELEASE`, `VERSION_SYSCTL`. No define `SYSNAME`; la capa Linux opcional añade el valor que requiere su userland. |
| `handle` | `Handle(u64)` con índice de 32 bits y generación de 32 bits (`generation << 32 | index`), `Rights(u64)` con derechos explícitos y atenuables, `ObjectKind` (`repr(u16)`, 14 clases) y `HandleInfo` (24 bytes) para `HANDLE_INFO`. |
| `abi` | `AbiId` (`UNKNOWN=0`, `NATIVE=1`, `LINUX=2`), bits `ABI_CAP_*` (`NONE`, `NATIVE`, `LINUX_COMPAT`, `HANDLE_TRANSFER`, `COEXISTENT`, `ABI_CAPABILITIES`), `AbiDescriptor`, `AbiDescriptor::NATIVE` y el trait `AbiPersonality`. |
| `syscall` | Versión KNA-1 (`KNA_VERSION_MAJOR=1`, `KNA_VERSION_MINOR=0`), números `nr` de `VERSION=0` a `TIMER_SET=25` con `NEXT=26` y sus contratos de argumentos, bits de característica `feature::*` (implementados `HANDLES`, `IPC`, `EVENT_QUEUE`, `HANDLE_FS`, `TIMERS`, `VM` y `CONSOLE`/`TIME`; solo `ASYNC_SOCKETS` y `TASK_SPAWN` reservados), `FS_PATH_MAX`, `FS_IO_MAX`, `validate_open_flags`, `KnaVersion`, `SyscallRequest` y `name(number)`. El layout de entrada x86_64 es configurable en el core; el default neutral y el perfil Linux usan `rax`/`rdi,rsi,rdx,r10,r8,r9`/`rax`. |
| `memory` | `VmProtection` (`NONE`, `READ`, `WRITE`, `EXEC`, `ALL`) con validación W^X y `contains`/`is_subset_of`; `VmMapFlags` (`FIXED`, `SHARED`, `RESERVE`, `GUARD`, `LAZY`, `ALL`) con subconjuntos `CREATE_ALLOWED`/`MAP_ALLOWED`; `VmMapRequest`, `validate_vm_range`, `VM_PAGE_SIZE=4096`, `MAX_VM_OBJECT_SIZE=256 MiB` y `MAX_VM_MAPPINGS=16`. |
| `ipc` | `MessageKind`, `MessageHeader` (16 bytes), límites `MAX_PAYLOAD`/`MAX_HANDLES`, `ChannelLimits`, `ChannelFlags`, `Message`, `EventMask`, `Deadline`, `EventRecord` (24 bytes), colas acotadas del hub, `TimerSpec` (40 bytes), `TimerFlags`, `TIMER_SPEC_VERSION` y `ClosedTarget`. |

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
  x86_64 movido, la traducción `convert` entre `KvError` y su error Linux, el
  adaptador `LinuxPersonality`, el dispatcher `dispatch/` y las políticas/codecs
  Linux extraídos (prioridad CFS, ELF64, `F_SEAL_*`, montaje/VFS, DRM
  master/auth, rtnetlink, uevent, device numbers, credenciales, wait status,
  eventfd, namespaces, `BLK*`, `pending_address_writer`, input/firmware).
- `kernel-services` (`repos/services`, 773 tests): servicios neutrales sobre
  `KvError`/`KvResult`, los tipos neutrales de este crate y hooks ABI neutrales
  (sin uAPI/tablas Linux ni `AllowUser` por defecto en core); no depende de
  `abi-linux` ni `abi-native`.
- Kernel: `repos/kernel/src/abi.rs` registra `NativePersonality` siempre y
  `LinuxPersonality` solo con la feature `abi-linux`; enruta según el `AbiId`
  de cada tarea. El default de `kernel` es native-only y sin la feature ejecuta
  `repos/kernel/src/native.rs`; el perfil Arch-compat activa `abi-linux`
  explícitamente.
  `kernel-user` (`repos/user`) es ahora userland nativo KNA-1 sobre
  `kavrion-abi`; el runtime Linux se movió a `abi_linux::user_runtime` (feature
  `user-runtime` de `abi-linux`). `repos/abi-linux` incluye manifiesto
  `abi-linux.toml` y `PKGBUILD` de `kavrion-abi-linux`.

## Referencias canónicas

- Decisiones de diseño, API pública y versionado: [`tecnica.md`](tecnica.md).
- Archivos, módulos, tests y límites: [`estructura.md`](estructura.md) y
  [`docs/README.md`](README.md).
- Estado, fases y pendientes: [`estado.md`](estado.md).
