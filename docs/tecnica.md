# abi — documentación técnica

**Versión:** 0.1 · **Estado:** contrato neutral KNA-1 de Fase 2/3; 37 tests de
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
  es ahora userland nativo KNA-1 sobre `kavrion-abi`; el runtime Linux vive en
  `abi_linux::user_runtime` (feature `user-runtime`).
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
   es `repr(C)` de 12 bytes (`pid` en 0, `uid` en 4, `gid` en 8). Las
   constantes `CLOCK_REALTIME=0`..`CLOCK_BOOTTIME=7`, `USEC_PER_SEC`,
   `NSEC_PER_SEC` y `NSEC_PER_SEC_U64` viven en `types` y se reexportan desde
   `time`. `seek` define `SET=0`, `CUR=1`, `END=2`; `SEEK_DATA`/`SEEK_HOLE`
   están en `abi_linux::types::seek`. Todos los layouts POSIX/Linux de tiempo,
   terminal, límites y señales (`Timeval`, `Itimerval`, `Itimerspec`,
   `Termios`, `WinSize`, `Rlimit`, `SigEvent`, `SignalfdSiginfo`, `SockaddrIn`
   y `UtsName`) viven en `repos/abi-linux/src/structs.rs`, no en este crate.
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
   `KNA_VERSION_MINOR=0`. Números `nr`: `VERSION=0`..`TIMER_SET=25`,
   `NEXT=26` (sin renumerar los grupos reservados originales). Entrada x86_64:
   `syscall` con número en `rax`, argumentos en `rdi, rsi, rdx, r10, r8, r9` y
   resultado en `rax`; aarch64 se reserva para más adelante. El retorno es
   `i64`: no negativo es éxito y negativo es `KvError::as_status()`.
   `feature` define `HANDLES`, `IPC`, `EVENT_QUEUE`, `HANDLE_FS`, `TIMERS`,
   `ASYNC_SOCKETS` (reservado), `CONSOLE`, `TIME` y `VM` (bit 8); `KNA1`
   agrupa todos menos `ASYNC_SOCKETS`. `FS_PATH_MAX=4096`, `FS_IO_MAX=64 KiB`
   y `validate_open_flags` acotan el subconjunto neutral de `OpenFlags` para
   `FS_OPEN`. `KnaVersion` (`repr(C)`, 16 bytes, `features` en offset 8)
   declara 1.0, kernel 0.1 y `KNA1`; `SyscallRequest` (56 bytes) y `name`
   completan el contrato. `TASK_SPAWN` queda reservado con `NotSupported`
   documentado.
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
12. **FS neutral (`types.rs`, `syscall.rs`).** `FileKind` (`Unknown=0`..
   `Socket=7`), `FileMetadata` (`repr(C)`, 112 bytes con `mode` de permisos,
   `kind`, `version=1`, `reserved` y timestamps), `FsDirEntry` (`repr(C)`, 24
   bytes: `ino`, `cookie`, `kind`, `name_len`, `reserved`) y `encode` LE; los
   nombres UTF-8 siguen al header (máx. 255 bytes). `FS_OPEN` usa
   `OpenFlags` neutrales validados; solo ficheros regulares y directorios.
13. **Regla add-only y versionado.** Los números de syscall, códigos de error,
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
    ClockId, Dev, FileKind, FileMetadata, FsDirEntry, Gid, Ino, Mode, Off,
    PeerCredentials, Pid, Size, Timespec, Uid,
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
| Errores, tipos, flags, handles, derechos, capacidades, montaje e identidad | Definidos y testeados en host, incluidos `Timespec`/`PeerCredentials`, `FileMetadata`/`FsDirEntry`, `CLOCK_*`/`time` y `seek`; todos los layouts Linux (`Timeval`, `Rlimit`, `Termios`, `WinSize`, `Itimerval`, `Itimerspec`, `SigEvent`, `SignalfdSiginfo`, `SockaddrIn`, `UtsName`) viven en `abi-linux/src/structs.rs`. |
| Personalidades y registro | `AbiId`, `AbiDescriptor`, `AbiPersonality` y descriptor `NATIVE` definidos; registro en la composición del kernel. |
| Syscalls | Tabla 0..=25 y nombres estables definidos; el dispatcher nativo implementa `VERSION`, `TASK_SELF`, `YIELD`, `EXIT`, consola, tiempo, handles, canales, `EVENT_WAIT`, VM con W^X, FS por handles y timers; solo `TASK_SPAWN` queda reservado con `NotSupported`. |
| Memoria e IPC | Contratos `VmProtection`, `VmMapFlags`, `MessageHeader`, `ChannelLimits`, `ChannelFlags`, `EventMask`, `Deadline` y `EventRecord` definidos. |
| ABI Linux | Fuera de este crate: capa opcional `abi-linux`. |

## 6. Testing

- `cargo test -p kavrion-abi --offline` en host: 37 tests.
- Reparto: `abi` 2, `caps` 1, `error` 2, `flags` 2, `handle` 4, `identity` 1,
  `ipc` 4, `memory` 3, `mount` 1, `syscall` 9, `types` 4, `time` 0,
  `ipc_hub` 0 (sus pruebas viven en `ipc.rs`/`memory.rs`/`syscall.rs`).
- Se comprueban unicidad y ida/vuelta de códigos de error, rango de estado
  propio, transparencia de newtypes, layouts `Timespec`/`PeerCredentials`/
  `FileMetadata`/`FsDirEntry`, constantes de reloj, `MessageHeader`/
  `EventRecord`/`KnaVersion`/`SyscallRequest`, atenuación de derechos y
  capacidades, cerradura de flags de mapa, W^X, contigüidad de números de
  syscall y descriptor nativo.
- Compilación bare-metal:
  `cargo check -p kavrion-abi --target x86_64-unknown-none --offline`.

## 7. Fases y próximos pasos

1. **Fase 1 (completada)**: contrato neutral KNA-1, errores propios, tipos,
   flags, handles, capacidades, identidad, personalidades y registro en el
   kernel.
2. **Fase 2 (completada)**: servicios neutrales movidos a `repos/services`
   (`kernel-services`, 773 tests) sobre `KvError`/`KvResult`, tipos neutrales y
   hooks ABI neutrales; el dispatcher nativo KNA-1 cubre `VERSION`,
   `TASK_SELF`, `YIELD`, `EXIT`, handles, canales, `EVENT_WAIT`, VM con W^X,
   FS por handles y timers, y el default native-only de `kernel` ejecuta
   `repos/kernel/src/native.rs` (consola de línea en contexto kernel); solo
   `TASK_SPAWN` queda reservado (`NotSupported`). `ASYNC_SOCKETS` queda
   reservado hasta que exista su servicio.
3. **Fase 3 (en curso)**: el dispatcher Linux vive en
   `repos/abi-linux/src/dispatch/`, con `repos/abi-linux/src/seccomp/`,
   `repos/abi-linux/src/signal_frame.rs`, `security_uapi/`, `linux_views/`,
   `user_runtime/` y feature
   `kernel-adapter` (880 tests default = 60 contrato + 820 adaptador; 60 standalone). La uAPI/política Linux de red/rtnetlink, DRM/input, proceso/exec/
   prioridad CFS/credenciales, montajes/VFS/`F_SEAL_*`/device numbers/tmpfs
   `mode=1777`, consola, poll/select, SysV IPC, eventfd, namespaces, `BLK*`,
   `uevent` y klog ya está movida; `kernel-core` usa `Strict` por defecto y
   `AllowUser` solo lo instala `abi-linux/src/linux_entry.rs`. No quedan
   `plan_main` de producción ni catálogos Linux en `repos/fs` (fallbacks
   neutrales vacíos en `sysfs/fallback.rs` y `devfs/catalog.rs` con las vistas
   Linux en `abi-linux/src/linux_views/`) ni tablas rtnetlink en `repos/net`
   (modelo neutral en `network`/`netlink::route`; mapeos en
   `repos/abi-linux/src/dispatch/net/netlink/route/linux.rs` y codecs en
   `route/{wire,route_wire}.rs`; `services/src/net/route.rs` convierte
   semánticamente). La deuda restante honesta está en servicios (sesión/tty/fork
   POSIX, DAC chmod/chown en `services/src/vfs/permissions.rs:197-245`, nombres
   de opciones tmpfs en `services/src/fd/mount.rs:291-333`, rutas/sysfs DRM,
   `ping_group_range` movido a `abi-linux/src/dispatch/net/ping_group_range.rs`, comentarios UTS
   y catálogo devfs de test-support), en `kernel-fs` (`ninep/wire.rs:5` y
   comentarios de vistas) y en `TASK_SPAWN`/servicios KNA nativos completos,
   timers KNA con polling/yield, userland ring3, ARM/microkernel y release
   firmado/hardware.
4. **Fase 4 (paquete base presente)**: `repos/abi-linux` incluye manifiesto
   `abi-linux.toml` (schema 1, `default=false`, `contract_tests=60`,
   `adapter_tests=820`) y `PKGBUILD` de `kavrion-abi-linux`; el perfil
   Arch-compat activa la feature `abi-linux` y el default native-only no la
   enlaza.

Límites actuales: el dispatcher nativo cubre handles/canales/eventos/VM/FS
básico/timers; `TASK_SPAWN` (loader nativo validado y bootstrap de handles) y
`ASYNC_SOCKETS` quedan reservados con `NotSupported`; `VM_MAP` acepta solo
mappings anónimos privados con `FIXED`/`LAZY` (rechaza `SHARED`/`RESERVE`/
`GUARD` con `NotSupported`), `FS_*` solo ficheros regulares y directorios, y
no hay conformidad binaria externa ni versión expuesta en `/proc`.
