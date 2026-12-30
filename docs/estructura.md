# abi — estructura

Referencia de organización del crate neutral `kavrion-abi` (repositorio
`repos/abi`): qué hay en `src/`, qué responsabilidad tiene cada archivo, dónde
va el código nuevo y qué no debe entrar.

## 1. Vista general

```text
repos/abi/
├── Cargo.toml            # package kavrion-abi; sin dependencias
├── README.md
├── LICENSE / NOTICE
├── rust-toolchain.toml
├── docs/
│   ├── README.md
│   ├── contrato.md
│   ├── estado.md
│   ├── estructura.md
│   ├── licencia.md
│   ├── tecnica.md
│   └── uso.md
└── src/
    ├── lib.rs
    ├── abi.rs
    ├── caps.rs
    ├── error.rs
    ├── flags.rs
    ├── handle.rs
    ├── identity.rs
    ├── ipc.rs
    ├── ipc_hub.rs
    ├── memory.rs
    ├── mount.rs
    ├── syscall.rs
    ├── time.rs
    └── types.rs
```

No hay carpeta `tests/`, `benches/` ni `examples/`: los tests de host viven
dentro de cada módulo en `#[cfg(test)] mod tests`.

## 2. Responsabilidad por archivo

| Archivo | Líneas | Responsabilidad | API principal |
|---|---:|---|---|
| `lib.rs` | 50 | Declara módulos, aplica `no_std` fuera de tests y `#![forbid(unsafe_code)]`, y reexporta los tipos base. | Reexporta `AbiId`, `AbiDescriptor`, `AbiPersonality`, `ABI_CAP_*`, `KvError`, `KvResult`, `OpenFlags`, `AccessMode`, `Handle`, `HandleInfo`, `Rights`, `ObjectKind`, `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, `ClockId`, `Timespec`, `PeerCredentials`, `FileKind`, `FileMetadata`, `FsDirEntry`. |
| `abi.rs` | 132 | Identificadores de personalidad, bits de capacidad, descriptor y trait de adaptador. | `AbiId` (`UNKNOWN`, `NATIVE`, `LINUX`), `ABI_CAP_*`, `ABI_CAPABILITIES`, `AbiDescriptor::NATIVE`, `AbiPersonality`. |
| `caps.rs` | 120 | Números neutrales de capacidades, máscara completa y atenuación. | `LAST_CAP`, `CHOWN`..`CHECKPOINT_RESTORE`, `ALL`, `has`, `attenuate`. |
| `error.rs` | 175 | Errores semánticos del núcleo y codificación de estado KNA-1. | `KvError` (60 variantes), `ALL`, `code`, `name`, `from_code`, `STATUS_ERROR_BASE`, `as_status`, `from_status`, `is_success`, `KvResult`. |
| `flags.rs` | 134 | Flags neutrales de apertura, acceso y xattr como newtypes `repr(transparent)`. | `OpenFlags`, `AccessMode`, `xattr::*`, `XATTR_*`. |
| `handle.rs` | 198 | Handles opacos de 64 bits, derechos explícitos y clases de objeto. | `Handle`, `INDEX_BITS`, `INDEX_MASK`, `Rights`, `ObjectKind`. |
| `identity.rs` | 44 | Identidad visible del producto y release Kavrion. | `PRODUCT`, `PRODUCT_VERSION`, `RELEASE`, `VERSION`, `MACHINE`, `VERSION_LINE`, `OS_RELEASE`, `VERSION_SYSCTL`. |
| `ipc.rs` | 187 | Contratos de canales IPC, mensajes, transferencia de handles y esperas con plazo. | `MessageKind`, `MessageHeader`, `ChannelLimits`, `ChannelFlags`, `Message`, `EventMask`, `Deadline`, `EventRecord`. |
| `ipc_hub.rs` | 762 | Tabla acotada de handles/canales/timers/mappings VM y eventos de disponibilidad para el dispatcher KNA-1 (sin locks ni allocs). | `IpcHub`, `FsHandle`, `HubMessage`, `ClosedTarget`, `MAX_HANDLES`, `MAX_CHANNELS`, `MAX_TIMERS`, `MAX_MAPPINGS`. |
| `memory.rs` | 464 | Protección W^X, flags de mapeo, validación VM y tabla acotada de mappings. | `VmProtection`, `VmMapFlags`, `VmMapRequest`, `validate_vm_range`, `VM_PAGE_SIZE`, `MAX_VM_OBJECT_SIZE`. |
| `mount.rs` | 43 | Bits neutrales de atributos de montaje del VFS. | `RDONLY`, `NOSUID`, `NODEV`, `NOEXEC`, `ATIME_MASK`, `RELATIME`, `NOATIME`, `STRICTATIME`, `NODIRATIME`, `IDMAP`, `NOSYMFOLLOW`, `SUPPORTED`. |
| `syscall.rs` | 532 | Versión KNA-1, números/nombres de syscalls, bits de característica, layouts y validación de flags FS. | `KNA_VERSION_MAJOR`, `KNA_VERSION_MINOR`, `nr::*` (`0..=25`, `NEXT=26`), `feature::*`, `KnaVersion`, `SyscallRequest`, `name`, `FS_PATH_MAX`, `FS_IO_MAX`, `validate_open_flags`. |
| `time.rs` | 10 | Reexport de constantes y tipos de reloj neutrales de `types` (sin lógica propia). | `CLOCK_*`, `USEC_PER_SEC`, `NSEC_PER_SEC`, `NSEC_PER_SEC_U64`, `Timespec`. |
| `types.rs` | 319 | Newtypes escalares, tiempo, credenciales, `seek` y metadata/dirents FS neutrales. | `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, `ClockId`, `Timespec`, `PeerCredentials`, `FileKind`, `FileMetadata`, `FsDirEntry`, `seek::{SET,CUR,END}`. |

Total de `src/`: ~3730 líneas. Todos los layouts Linux/POSIX de tiempo,
terminal, límites y señales (`Timeval`, `Itimerval`, `Itimerspec`, `Termios`,
`WinSize`, `Rlimit`, `SigEvent`, `SignalfdSiginfo`, `SockaddrIn` y `UtsName`)
viven en `repos/abi-linux/src/structs.rs`; `SEEK_DATA`/`SEEK_HOLE` viven en
`abi_linux::types::seek`. Tras el corte de extracción/neutralización de
2026-12-29, `kernel-services` (773 tests) expone hooks/APIs neutrales y
`abi-linux` (880 tests default = 60 contrato + 820 adaptador) concentra la
uAPI/políticas/codecs Linux; `kernel-core` usa `Strict` por defecto,
`AllowUser` solo lo instala `abi-linux/src/linux_entry.rs`, no hay wrapper
`dynamic::plan_main`, los fallbacks de `sysfs/fallback.rs` y
`devfs/catalog.rs` son neutrales vacíos (vistas Linux en
`abi-linux/src/linux_views/`), `kernel-net` no contiene tablas rtnetlink (modelo
neutral en `network`/`netlink::route`, mapeos en
`abi-linux/src/dispatch/net/netlink/route/linux.rs`) y el codec 9P2000.L
(`wire_error`/`map_wire_error`) vive en `repos/fs/src/ninep/wire.rs`. La deuda
residual honesta está en servicios (sesión/tty/fork POSIX, DAC chmod/chown en
`services/src/vfs/permissions.rs:197-245`, opciones tmpfs en
`services/src/fd/mount.rs:291-333`, rutas/sysfs DRM, `ping_group_range` movido a `abi-linux`; antes en
`services/src/net/icmp_socket.rs:10-75`, comentarios UTS y catálogo devfs de
test-support) y en `kernel-fs` (comentarios de vistas), no en este contrato.

## 3. Mapa de módulos

```text
lib
├── abi ─────────> syscall (KNA_VERSION_*), error (KvError)
├── caps
├── error
├── flags
├── handle
├── identity
├── ipc ─────────> handle (Handle)
├── memory ──────> error (KvError)
├── mount
├── syscall
├── time ─────────> types (constantes `CLOCK_*` y tipos de tiempo)
└── types
```

El resto de módulos son independientes entre sí. No hay dependencias externas
ni ciclos. `lib` reexporta la superficie principal; los módulos conservan sus
tipos propios y sub-módulos (`nr`, `feature`, `seek`, `xattr`) accesibles por
ruta.

## 4. Dónde añadir código

### Nuevo error

1. Añade la variante al final de `define_errors!` en `error.rs` con el
   siguiente código consecutivo; nunca reutilices ni renumeres códigos.
2. Actualiza `ALL` (la macro lo genera) y ejecuta los tests de unicidad e
   ida/vuelta; `as_status`/`from_status` se derivan del código.
3. No añadas semántica de otra ABI; si la capa Linux necesita un error propio,
   su traducción vive en `abi-linux::convert`.

### Nueva syscall KNA-1

1. Añade la constante a `pub mod nr` en `syscall.rs` con el valor de `NEXT`.
2. Incrementa `NEXT` en uno y añade el nombre en `name(number)`.
3. Si introduce una capacidad nueva, añade un bit en `feature`, inclúyelo en
   `KNA1` solo cuando el servicio esté realmente disponible y actualiza los
   tests de versión.
4. No renumeres llamadas existentes ni cambies `KnaVersion`/`SyscallRequest`.
5. Conecta el servicio en la composición del kernel o en `abi-native` según
   corresponda; el contrato solo declara la interfaz.

### Nuevos flags o tipos

- Flags de apertura/acceso/xattr: `flags.rs`, como newtype `repr(transparent)`
  con macro `flags!` y test de unión/bits.
- Newtypes escalares o helpers de tiempo/credenciales: `types.rs`; mantén
  `repr(transparent)` para escalares y `repr(C)` con test de tamaño/offset para
  estructuras.
- Bits de montaje: `mount.rs`; documenta si entran en `SUPPORTED`.
- Derechos o clases de objeto: `handle.rs`; actualiza `Rights::ALL` (o añade el
  bit) y los tests de atenuación/unicidad.
- Capacidades: `caps.rs`; si añades una, incrementa `LAST_CAP` y actualiza
  `ALL` y los tests.

### Nueva personalidad

1. Define el identificador en `AbiId` y su bit de capacidad si procede.
2. Implementa `AbiPersonality` en el crate de la personalidad
   (`abi-native` o `abi-linux`, o un crate futuro), nunca dentro del contrato
   neutral.
3. El registro estático y el enrutado viven en `repos/kernel/src/abi.rs`.

### Nuevos tests

- Unitarios en `#[cfg(test)] mod tests` al final del archivo afectado.
- Fijan valores canónicos del contrato: códigos, tamaños, offsets, bits y
  descriptores, no solo comportamiento interno.
- No crees un directorio `tests/` en este repo; la conformidad externa y los
  e2e viven en `repos/tests` y en los crates de personalidad.

## 5. Tests actuales

| Módulo | Tests | Cubre |
|---|---:|---|
| `abi` | 2 | Descriptor nativo coexistente y exclusión de `LINUX_COMPAT`; identificadores de personalidad distintos. |
| `caps` | 1 | Máscara `ALL`, `has` y atenuación. |
| `error` | 2 | Códigos únicos, ida/vuelta por código y estado, rango negativo propio y rechazo de valores no válidos. |
| `flags` | 2 | Unión/intersección/`contains` y límites de xattr. |
| `ipc_hub` | 0 | Máquina de estados acotada de handles/canales/timers/mappings usada por el dispatcher nativo; sus pruebas viven en `ipc.rs`/`memory.rs`/`syscall.rs`. |
| `handle` | 4 | Empaquetado índice/generación, atenuación de derechos, clases de objeto únicas y `HandleInfo`. |
| `identity` | 1 | Identidad Kavrion, release y líneas de versión. |
| `ipc` | 4 | Layout y límites de `MessageHeader`, `EventMask`/`ChannelFlags`/`EventRecord`/`Deadline` y contrato `TimerSpec`. |
| `memory` | 3 | Rechazo W^X, cerradura de `VmMapFlags` y validación/configuración VM. |
| `mount` | 1 | Bits de atime acotados, `RELATIME=0` y `SUPPORTED` sin `IDMAP`. |
| `syscall` | 9 | Números contiguos y con nombre, contrato de versión, layout de `SyscallRequest`, validación FS y features. |
| `types` | 4 | Newtypes transparentes, layouts de `Timespec`/`PeerCredentials`/`FileMetadata`/`FsDirEntry`/`FileKind` y constantes `CLOCK_*`/`USEC_PER_SEC`. Los layouts Linux (`Timeval`, `Rlimit`, `Termios`, `WinSize`, `Itimerval`/`Itimerspec`, `SigEvent`, `SignalfdSiginfo`, `SockaddrIn`, `UtsName`) se testean en `abi-linux`. |
| `time` | 0 | Solo reexporta tipos/constantes de `types`. |
| `lib` | 0 | Solo reexporta. |
| **Total** | **33** | |

Comandos:

```bash
source scripts/env.sh
cargo test -p kavrion-abi --offline
cargo check -p kavrion-abi --target x86_64-unknown-none --offline
```

## 6. Qué no debe entrar

- Errores, números de syscall, flags, capacidades o estructuras propias de
  Linux: pertenecen a `abi-linux`. Este crate no define `errno`, `CAP_*`,
  `SYS_*` ni `struct stat`.
- Lógica de kernel o userland: implementaciones de syscalls, tablas de
  procesos, VFS, drivers, scheduler o traducción de personalidades.
- `unsafe`: `#![forbid(unsafe_code)]`; solo se describen tipos y constantes.
- Crates externos: el contrato debe permanecer sin dependencias.
- `std` fuera de tests; `alloc` solo está justificado para los vectores de
  `Message` y para los tests. No añadas asignaciones dinámicas a tipos de
  contrato.
- Ensamblador, port I/O, MMIO o detalles de arquitectura.
- Cambios incompatibles: renumerar syscalls/errores, reordenar campos o cambiar
  tamaños existentes. Si un layout debe evolucionar, se añade un tipo nuevo.

## 7. Límites de dependencia y tamaño

```text
kavrion-abi -> (nada)
abi-native, abi-linux, kernel, kernel-core, kernel-fs, kernel-net,
kernel-services
    -> kavrion-abi
```

- Es la base del grafo: ningún otro crate puede ser dependencia de
  `kavrion-abi`.
- `abi-native` depende solo de `kavrion-abi`; `abi-linux` depende de
  `kavrion-abi` (y opcionalmente de `kernel-core`/`kernel-services` con
  `kernel-adapter`); `kernel-services` no depende de capas ABI; `kernel`
  compone `abi-native` por defecto y `abi-linux` solo con su feature
  `abi-linux`.
- Sin dependencias circulares; el grafo de `Cargo.toml` manda.
- Límite blando de archivo: 600 líneas; duro: 800. `ipc_hub.rs` (762) supera
  el límite blando y `ipc.rs` (696) queda cerca; el resto de módulos
  (`syscall.rs` 543, `memory.rs` 464, `types.rs` 319, `handle.rs` 237,
  `error.rs` 175, etc.) queda dentro del límite blando.
- El repositorio es `repos/abi` y el package `kavrion-abi`; el nombre del
  contrato neutral no cambia con el renombrado de repositorios.
