# abi — documentación técnica

**Versión:** 0.1 · **Estado:** contrato neutral KNA-1 de Fase 2/3; 22 tests de
host.

## 1. Propósito

`kavrion-abi` (import `kavrion_abi`, repositorio `repos/abi`) es el crate
neutral que define **Kavrion Native ABI 1 (KNA-1)**. No contiene lógica de
kernel ni de userland: solo errores, tipos, flags, handles, capacidades,
identidad, descriptores de personalidad y contratos de syscalls, memoria e IPC.

Es la base sobre la que se construyen las personalidades ABI. `abi-native`
implementa la personalidad nativa por defecto y `abi-linux` implementa la capa
opcional de compatibilidad Linux; el núcleo de Kavrion solo comparte estas
primitivas neutrales.

## 2. Capa y dependencias

- Capa: contrato neutral de ABI (base del grafo).
- Depende de: nada.
- Lo consumen directamente: `abi-linux`, `abi-native`, `kernel`,
  `kernel-core`, `kernel-fs`, `kernel-net` y `kernel-services`. `kernel-user`
  usa `abi-linux` con `default-features = false` (solo contrato).
- `no_std` fuera de tests, `#![forbid(unsafe_code)]`, sin dependencias
  externas. `alloc` se usa para los vectores de `Message` y en tests.

## 3. Decisiones de diseño

1. **Errores neutrales propios (`error.rs`).** `KvError` es un enum
   `repr(u16)` con 60 variantes y códigos estables `1..=60`; `ALL` conserva el
   orden de códigos. `code()`, `name()` y `from_code()` son la superficie
   estable. El valor crudo de error es
   `as_status() = -(0x1000_0000 + code)`, un rango negativo propio de KNA-1
   disjunto del espacio de errores de Linux; `from_status()` rechaza `0`,
   valores positivos, `i64::MIN` y códigos desconocidos. `KvResult<T>` es el
   resultado neutral del kernel.
2. **Newtypes y layouts neutrales (`types.rs`, `time.rs`).** `Pid(i32)`,
   `Uid(u32)`, `Gid(u32)`, `Mode(u32)`, `Dev(u64)`, `Ino(u64)`, `Off(i64)`,
   `Size(usize)` y `ClockId(i32)` son `repr(transparent)` con `new`/`get`, e
   impiden mezclar argumentos. `Timespec` es `repr(C)` de 16 bytes (`tv_sec` en
   0, `tv_nsec` en 8) con `new`, `from_nanos` y `as_nanos`; `PeerCredentials`
   es `repr(C)` de 12 bytes (`pid` en 0, `uid` en 4, `gid` en 8). Comparte con
   servicios y personalidades los layouts neutrales `Rlimit` (16), `Termios`
   (36, `c_cc` en 17), `WinSize` (8), `Timeval` (16, `from_micros`) e
   `Itimerval`/`Itimerspec` (32), las constantes `CLOCK_REALTIME=0`..
   `CLOCK_BOOTTIME=7`, `USEC_PER_SEC`, `NSEC_PER_SEC`, `NSEC_PER_SEC_U64` y el
   módulo `time` que las reexporta. `seek` define `SET=0`, `CUR=1`, `END=2`,
   `DATA=3` y `HOLE=4`. Los layouts Linux `SigEvent` (64), `SignalfdSiginfo`
   (128), `SockaddrIn` (16) y `UtsName` (390) viven en
   `repos/abi-linux/src/structs.rs`, no en este crate.
3. **Flags como newtypes (`flags.rs`).** `OpenFlags` y `AccessMode` son
   `repr(transparent)` con constantes asociadas, `empty`, `bits`, `contains`,
   `union`, `intersection`, `BitOr`, `BitOrAssign` y `BitAnd`. Los bits son
   opacos para el núcleo; cada personalidad traduce sus flags en la frontera.
   `xattr` fija `CREATE=1`, `REPLACE=2`, `NAME_MAX=255`, `SIZE_MAX=65536` y
   `LIST_MAX=65536`, con alias `XATTR_*` de compatibilidad de nombres.
4. **Handles opacos y derechos (`handle.rs`).** Un `Handle(u64)` empaqueta
   `generation << 32 | index` (`INDEX_BITS=32`), con `Handle::NULL`,
   `new(index, generation)`, `raw`, `from_raw`, `index`, `generation` e
   `is_null`. Son locales a la tabla de handles de cada proceso; no hay
   descriptores ambientales ni espacio global. `Rights(u64)` define bits
   explícitos y atenuables: `READ`, `WRITE`, `EXEC`, `MAP`, `SIGNAL`, `WAIT`,
   `IOCTL`, `ADMIN`, `TRANSFER` y `ALL=0x1ff`; `attenuate` es intersección con
   `ALL` y `is_subset_of` valida subconjuntos. `ObjectKind` (`repr(u16)`, 14
   variantes, `Task=1`..`Endpoint=14`) identifica la clase de objeto.
5. **Capacidades neutrales (`caps.rs`).** Números `0..=40` sin prefijo `CAP_`
   (`CHOWN=0`..`CHECKPOINT_RESTORE=40`), `LAST_CAP=40`, `ALL=(1 << 41) - 1`,
   `has(mask, cap)` y `attenuate(parent, requested)`. Son autoridad explícita y
   atenuable del modelo de credenciales; la correspondencia con nombres de
   otra ABI pertenece a la personalidad externa.
6. **Montaje neutral (`mount.rs`).** Bits internos de atributos VFS:
   `RDONLY=0x1`, `NOSUID=0x2`, `NODEV=0x4`, `NOEXEC=0x8`, `ATIME_MASK=0x70`,
   `RELATIME=0`, `NOATIME=0x10`, `STRICTATIME=0x20`, `NODIRATIME=0x80`,
   `IDMAP=0x100000` y `NOSYMFOLLOW=0x200000`. `SUPPORTED` incluye los atributos
   entendidos por el VFS neutral y excluye `IDMAP` (reservado hasta que existan
   user namespaces).
7. **Identidad del producto (`identity.rs`).** Constantes generadas desde la
   versión del paquete: `PRODUCT="Kavrion"`, `PRODUCT_VERSION="0.1.0"`,
   `RELEASE="0.1.0-kavrion"`, `VERSION="#1 Kavrion 0.1.0"`,
   `MACHINE="x86_64"`, `VERSION_LINE` para el informe de versión,
   `OS_RELEASE=RELEASE` y `VERSION_SYSCTL=VERSION`. No hay `SYSNAME`: la
   personalidad Linux añade `Linux` para su userland y conserva estas
   constantes de producto.
8. **Personalidades ABI (`abi.rs`).** `AbiId(u16)` con `UNKNOWN=0`,
   `NATIVE=1` y `LINUX=2`, `new`/`get`/`is_known`. Los bits de capacidad
   `ABI_CAP_*` son `NONE=0`, `NATIVE=1<<0`, `LINUX_COMPAT=1<<1`,
   `HANDLE_TRANSFER=1<<2`, `COEXISTENT=1<<3`, agrupados en `ABI_CAPABILITIES`.
   `AbiDescriptor` (`repr(C)`) declara `id`, versión del contrato
   (`abi_major`/`abi_minor`), versión de la personalidad
   (`runtime_major`/`runtime_minor`), `capabilities` y `name`.
   `AbiDescriptor::NATIVE` usa `id=NATIVE`, contrato 1.0, runtime 1.0,
   capacidades `NATIVE|HANDLE_TRANSFER|COEXISTENT` y nombre `kna-1`. El trait
   `AbiPersonality: Send + Sync` expone `descriptor()`, `matches(id)` por
   defecto, `dispatch(number, args) -> i64` y `error_value(KvError) -> i64`.
   Varias personalidades pueden coexistir; cada tarea lleva su `AbiId` y las
   personalidades no se llaman entre sí.
9. **Tabla de syscalls KNA-1 (`syscall.rs`).** `KNA_VERSION_MAJOR=1` y
   `KNA_VERSION_MINOR=0`. Números `nr`: `VERSION=0`, `EXIT=1`, `YIELD=2`,
   `TASK_SELF=3`, `TASK_SPAWN=4`, `HANDLE_CLOSE=5`, `HANDLE_DUP=6`,
   `HANDLE_INFO=7`, `VM_CREATE=8`, `VM_MAP=9`, `VM_UNMAP=10`,
   `VM_PROTECT=11`, `TIME_MONOTONIC=12`, `TIME_REALTIME=13`,
   `CONSOLE_WRITE=14`, `CHANNEL_CREATE=15`, `CHANNEL_SEND=16`,
   `CHANNEL_RECV=17`, `EVENT_WAIT=18`, `FS_OPEN=19`, `FS_READ=20`,
   `FS_WRITE=21`, `FS_STAT=22`, `FS_READDIR=23`, `TIMER_CREATE=24`,
   `TIMER_SET=25` y `NEXT=26`. Entrada x86_64: `syscall` con número en `rax`,
   argumentos en `rdi, rsi, rdx, r10, r8, r9` y resultado en `rax`; aarch64 se
   reserva para más adelante con `svc #0`, número en `x8`, argumentos en
   `x0..x5` y resultado en `x0`. El retorno es `i64`: no negativo es éxito y
   negativo es un estado `KvError::as_status()`. `feature` define `HANDLES`,
   `IPC`, `EVENT_QUEUE`, `HANDLE_FS`, `TIMERS`, el bit reservado
   `ASYNC_SOCKETS` y `KNA1` (los cinco primeros). `KnaVersion` (`repr(C)`,
   16 bytes) coloca `features` en el offset 8; `CURRENT` declara 1.0, kernel
   0.1 y `KNA1`. `SyscallRequest` (`repr(C)`, 56 bytes: `number` en 0, `args`
   en 8) y `name(number)` completan el contrato.
10. **Memoria (`memory.rs`).** `VmProtection(u32)` con `NONE`, `READ`,
    `WRITE`, `EXEC`; `validate()` rechaza bits desconocidos y la combinación
    `WRITE|EXEC` para imponer W^X. `VmMapFlags(u32)` con `FIXED`, `SHARED`,
    `RESERVE`, `GUARD`, `LAZY` y `ALL=0x1f`; `validate()` rechaza bits fuera de
    `ALL`.
11. **IPC (`ipc.rs`).** `MessageKind` (`Data=1`, `Request=2`, `Reply=3`,
    `Control=4`); `MessageHeader` (`repr(C)`, 16 bytes) con `payload_len`,
    `version=1`, `kind`, `flags=0`, `handle_count` y `reserved=0`; límites
    `MAX_PAYLOAD=64 KiB` y `MAX_HANDLES=16` validados por `MessageHeader::data`.
    `ChannelLimits` (`DEFAULT`: 64 mensajes, 256 KiB) y `ChannelFlags`
    (`NONBLOCK`, `HANDLES`, `CLOSE`, `ALL=0x7`). `Message` agrupa cabecera,
    `Vec<u8>` de payload y `Vec<Handle>`. `EventMask(u64)` define `READABLE`,
    `WRITABLE`, `CLOSED`, `TIMER`, `CHILD_EXIT`, `NOTIFY` y `ALL=0x3f`;
    `Deadline(u64)` usa nanosegundos monotónicos con `NONE=0` e
    `IMMEDIATE=1`; `EventRecord` (`repr(C)`, 24 bytes) devuelve handle, eventos
    y reservado.
12. **Regla add-only y versionado.** Los números de syscall, códigos de error,
    bits y layouts `repr(C)`/`repr(transparent)` son contrato versionado. Un
    cambio incompatible no reutiliza un valor existente: se añade una llamada
    en `nr::NEXT`, una variante al final de `KvError`, un bit nuevo o un tipo
    nuevo, y se incrementa la versión KNA que corresponda. Los tests fijan
    códigos, tamaños y offsets.

## 4. Interfaz pública

La raíz reexporta los tipos principales; los módulos siguen siendo públicos:

```rust
pub use abi::{
    ABI_CAPABILITIES, ABI_CAP_COEXISTENT, ABI_CAP_HANDLE_TRANSFER,
    ABI_CAP_LINUX_COMPAT, ABI_CAP_NATIVE, AbiDescriptor, AbiId, AbiPersonality,
};
pub use error::{KvError, KvResult};
pub use flags::{AccessMode, OpenFlags};
pub use handle::{Handle, ObjectKind, Rights};
pub use types::{
    ClockId, Dev, Gid, Ino, Itimerspec, Itimerval, Mode, Off, PeerCredentials, Pid,
    Rlimit, Size, Termios, Timespec, Uid, WinSize,
};

pub enum KvError { NotPermitted = 1, PermissionDenied = 2, /* ... */ }
impl KvError {
    pub const STATUS_ERROR_BASE: i64 = 0x1000_0000;
    pub const fn as_status(self) -> i64;
    pub const fn from_status(status: i64) -> Option<Self>;
}

pub struct Handle(pub u64);
impl Handle {
    pub const NULL: Self;
    pub const fn new(index: u32, generation: u32) -> Self;
    pub const fn index(self) -> u32;
    pub const fn generation(self) -> u32;
}

pub trait AbiPersonality: Send + Sync {
    fn descriptor(&self) -> AbiDescriptor;
    fn matches(&self, id: AbiId) -> bool;
    fn dispatch(&self, number: u64, args: [u64; 6]) -> i64;
    fn error_value(&self, error: KvError) -> i64;
}

pub mod syscall {
    pub mod nr { pub const VERSION: u64 = 0; /* ... */ pub const NEXT: u64 = 26; }
}
```

## 5. Cobertura del contrato

| Área | Estado en KNA-1.0 |
|---|---|
| Errores, tipos, flags, handles, derechos, capacidades, montaje e identidad | Definidos y testeados en host, incluidos los layouts neutrales compartidos (`Rlimit`, `Termios`, `WinSize`, `Timeval`, `Itimerval`, `Itimerspec`) y `CLOCK_*`/`time`; los layouts Linux (`SigEvent`, `SignalfdSiginfo`, `SockaddrIn`, `UtsName`) viven en `abi-linux/src/structs.rs`. |
| Personalidades y registro | `AbiId`, `AbiDescriptor`, `AbiPersonality` y descriptor `NATIVE` definidos; registro en la composición del kernel. |
| Syscalls | Tabla 0..=25 y nombres estables definidos; el dispatcher nativo del kernel implementa de momento `VERSION`, `TASK_SELF`, `YIELD` y `EXIT`. |
| Memoria e IPC | Contratos `VmProtection`, `VmMapFlags`, `MessageHeader`, `ChannelLimits`, `ChannelFlags`, `EventMask`, `Deadline` y `EventRecord` definidos. |
| ABI Linux | Fuera de este crate: capa opcional `abi-linux`. |

## 6. Testing

- `cargo test -p kavrion-abi --offline` en host: 22 tests.
- Reparto: `abi` 2, `caps` 1, `error` 2, `flags` 2, `handle` 3, `identity` 1,
  `ipc` 2, `memory` 2, `mount` 1, `syscall` 3, `types` 3 (incluye
  `neutral_struct_layouts_and_clock_constants`), `time` 0. `lib.rs` no tiene
  tests propios.
- Se comprueban unicidad y ida/vuelta de códigos de error, rango de estado
  propio, transparencia de newtypes, layouts `Timespec`/`PeerCredentials`,
  layouts neutrales (`Rlimit`/`Termios`/`WinSize`/`Timeval`/`Itimerval`/
  `Itimerspec`) y constantes de reloj, `MessageHeader`/`EventRecord`/
  `KnaVersion`/`SyscallRequest`, atenuación de derechos y capacidades, cerradura
  de flags de mapa, W^X, contigüidad de números de syscall y descriptor nativo.
- Compilación bare-metal:
  `cargo check -p kavrion-abi --target x86_64-unknown-none --offline`.

## 7. Fases y próximos pasos

1. **Fase 1 (completada)**: contrato neutral KNA-1, errores propios, tipos,
   flags, handles, capacidades, identidad, personalidades y registro en el
   kernel.
2. **Fase 2 (completada)**: servicios neutrales movidos a `repos/services`
   (`kernel-services`, 779 tests) sobre `KvError`/`KvResult`, tipos neutrales y
   hooks ABI neutrales; el dispatcher nativo KNA-1 cubre `VERSION`,
   `TASK_SELF`, `YIELD` y `EXIT`, y el default native-only de `kernel` ejecuta
   `src/native.rs` (consola de línea en contexto kernel). Las llamadas KNA-1 de
   handles, VM, tiempo, consola, canales, eventos, FS y temporizadores se
   conectan en fases posteriores; `ASYNC_SOCKETS` queda reservado hasta que
   exista su servicio.
3. **Fase 3 (en curso)**: completar la traducción de la capa Linux a las
   primitivas neutrales en la frontera de syscall; el dispatcher Linux ya vive
   en `repos/abi-linux/src/dispatch/` (62 archivos, feature `kernel-adapter`,
   404 tests con adaptador; 49 standalone), con `src/seccomp/` y
   `src/signal_frame.rs`. La deuda restante está en superficies de
   servicio/protocolo (`/proc`, `/sys`, cgroup2, netlink, DRM/input/console,
   loader ELF/auxv) y en los codecs wire 9P2002.L/netlink.
4. **Fase 4 (paquete base presente)**: `repos/abi-linux` incluye manifiesto
   `abi-linux.toml` (schema 1, `default=false`) y `PKGBUILD` de
   `kavrion-abi-linux`; el perfil Arch-compat activa la feature `abi-linux` y el
   default native-only no la enlaza.

Límites actuales: el dispatcher nativo del kernel es mínimo; no hay aún
conformidad binaria externa de KNA-1 ni versión expuesta en `/proc`; la tabla
de syscalls describe el contrato aunque varios servicios sigan devolviendo
`KvError::NotSupported`.
