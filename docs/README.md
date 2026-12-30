# abi — documentación

`docs/` es el portal de navegación de `abi` (`repos/abi`), el repositorio del
crate neutral `kavrion-abi` (import `kavrion_abi`) que define **Kavrion Native
ABI 1 (KNA-1)**. El contrato separa las primitivas neutrales del núcleo
(errores, tipos, flags, handles, capacidades, identidad, memoria e IPC) de las
personalidades ABI externas: `abi-native` para la ruta nativa por defecto y
`abi-linux` para la capa opcional de compatibilidad Linux.

Esta carpeta no sustituye al código ni a los tests: sirve para localizar rápido
qué documento explica cada decisión, qué archivo implementa cada pieza y qué
test fija el comportamiento. El directorio del repositorio es `repos/abi` y el
package es `kavrion-abi`.

## Cómo usar esta carpeta

| Necesitas | Empieza por | Después |
|---|---|---|
| Entender el contrato y sus reglas | `contrato.md` | `tecnica.md` §3 y §4 |
| Saber qué está implementado y qué falta | `estado.md` | `tecnica.md` §7 |
| Ver un layout, un código o un bit | `tecnica.md` §3 | `../src/error.rs`, `../src/handle.rs`, `../src/syscall.rs` |
| Añadir un error, flag, tipo, derecho o syscall KNA-1 | `estructura.md` §4 | Tests del módulo afectado |
| Revisar formato de personalidades y versionado | `tecnica.md` §3 y §5 | `../src/abi.rs`, `../src/syscall.rs` |
| Saber qué falta o qué es deuda | `estado.md` | `tecnica.md` §7 |

Regla de lectura: este índice orienta; `contrato.md` resume la frontera pública
y sus reglas; `tecnica.md` define el contrato en detalle; `estructura.md`
explica el mapa físico. No dupliques aquí layouts completos ni el árbol de
archivos.

## Inventario de documentos

| Documento | Qué contiene | Cuándo usarlo | A quién sirve | Secciones clave |
|---|---|---|---|---|
| [`../README.md`](../README.md) | Índice del repositorio | Enlaces a las páginas de `docs/` | Primera lectura | Enlaces |
| [`contrato.md`](contrato.md) | Propósito, tabla de módulos, reglas y relación con las capas externas. | Para entender qué cubre KNA-1 y qué no se puede cambiar. | Implementador, reviewer, integrador. | Propósito, Contenido, Reglas |
| [`estado.md`](estado.md) | Estado actual, relación con kernel/servicios/personalidades, fases y pendientes. | Para saber qué está hecho y qué falta. | Implementador y reviewer. | Estado actual, Fases, Límites |
| [`uso.md`](uso.md) | Build, verificación y dependencia del workspace. | Para compilar y ejecutar la suite de host. | Implementador e integrador. | Build y tests, Workspace |
| [`licencia.md`](licencia.md) | Licencia doble y referencias del repo. | Antes de redistribuir o citar el crate. | Integrador y release. | Licencia, Referencias |
| [`tecnica.md`](tecnica.md) | Decisiones de diseño, API pública, cobertura, testing y fases. | Para entender por qué un tipo o un error es así. | Implementador y reviewer. | §3 Decisiones, §4 Interfaz, §5 Cobertura, §6 Testing, §7 Fases |
| [`estructura.md`](estructura.md) | Árbol de `src/`, responsabilidad por archivo, mapa de módulos, tests, dónde añadir código y límites. | Antes de crear un tipo, mover un módulo o revisar límites de dependencia. | Implementador e integrador. | §2 Responsabilidad, §4 Dónde añadir, §6 Qué no entra, §7 Límites |

No hay carpeta `tests/`, `benches/` ni `examples/` en este repo. Los 37 tests
de host viven en `#[cfg(test)] mod tests` dentro de cada módulo de `src/`.

## Mapa orientado a tareas

| Pregunta real | Documento y sección | Código | Test |
|---|---|---|---|
| ¿Qué error devuelvo y cómo se codifica en crudo? | `tecnica.md` §3.1 | [`../src/error.rs`](../src/error.rs) (`KvError`) | `codes_are_unique_and_roundtrip`, `status_range_is_not_linux_errno` |
| ¿Cómo represento flags de open/acceso/xattr? | `tecnica.md` §3.3 | [`../src/flags.rs`](../src/flags.rs) (`OpenFlags`, `AccessMode`) | `flags_union_and_contains`, `xattr_limits_are_bounded` |
| ¿Cómo se empaqueta un handle y qué derechos tiene? | `tecnica.md` §3.4 | [`../src/handle.rs`](../src/handle.rs) (`Handle`, `Rights`, `ObjectKind`) | `handle_packs_index_and_generation`, `rights_only_attenuate`, `object_kinds_are_unique` |
| ¿Qué capacidades neutrales existen y cómo se atenúan? | `tecnica.md` §3.5 | [`../src/caps.rs`](../src/caps.rs) | `masks_and_attenuation` |
| ¿Qué atributos de montaje entiende el VFS? | `tecnica.md` §3.6 | [`../src/mount.rs`](../src/mount.rs) | `atime_bits_are_bounded` |
| ¿Qué dice la identidad del producto? | `tecnica.md` §3.7 | [`../src/identity.rs`](../src/identity.rs) | `identity_names_kavrion` |
| ¿Cómo declaro una personalidad ABI? | `tecnica.md` §3.8 | [`../src/abi.rs`](../src/abi.rs) (`AbiPersonality`) | `native_descriptor_is_coexistent`, `personality_ids_are_distinct` |
| ¿Dónde añado una syscall KNA-1 y actualizo `NEXT`? | `estructura.md` §4 "Nueva syscall KNA-1" | [`../src/syscall.rs`](../src/syscall.rs) | `syscall_numbers_are_contiguous_and_named` |
| ¿Qué versión y bits de característica declara KNA-1.0? | `tecnica.md` §3.9 | [`../src/syscall.rs`](../src/syscall.rs) (`KnaVersion`) | `version_contract_is_stable` |
| ¿Cómo se impone W^X en protección de memoria? | `tecnica.md` §3.10 | [`../src/memory.rs`](../src/memory.rs) | `wx_is_rejected`, `map_flags_are_closed` |
| ¿Qué layouts tienen mensaje de canal y evento? | `tecnica.md` §3.11 | [`../src/ipc.rs`](../src/ipc.rs) | `message_header_is_bounded`, `event_and_deadline_contract` |
| ¿Qué hago si cambio un layout existente? | `estructura.md` §6 | `../src/*.rs` | Tests de tamaño/offset/código del módulo |
| ¿Por qué el crate no puede tener dependencias? | `estructura.md` §7 | [`../Cargo.toml`](../Cargo.toml) | `cargo check` del crate |

## Mapa de módulos y entry points

| Módulo | Archivo | Responsabilidad | API pública | Tests |
|---|---|---|---|---:|
| Raíz | [`../src/lib.rs`](../src/lib.rs) | Declara módulos y reexporta los tipos base. | Reexporta `KvError`, `KvResult`, `AbiId`, `AbiDescriptor`, `AbiPersonality`, `ABI_CAP_*`, `Handle`, `HandleInfo`, `Rights`, `ObjectKind`, `OpenFlags`, `AccessMode`, escalares, `Timespec`, `PeerCredentials`, `FileKind`, `FileMetadata`, `FsDirEntry`. | 0 |
| `abi` | [`../src/abi.rs`](../src/abi.rs) | Personalidades, capacidad declarada, descriptor y trait adaptador. | `AbiId`, `ABI_CAP_*`, `AbiDescriptor::NATIVE`, `AbiPersonality`. | 2 |
| `caps` | [`../src/caps.rs`](../src/caps.rs) | Capacidades neutrales y atenuación. | `LAST_CAP`, `CHOWN`..`CHECKPOINT_RESTORE`, `ALL`, `has`, `attenuate`. | 1 |
| `error` | [`../src/error.rs`](../src/error.rs) | Errores propios y codificación de estado KNA-1. | `KvError` (60 variantes), `KvResult`, `as_status`, `from_status`, `is_success`. | 2 |
| `flags` | [`../src/flags.rs`](../src/flags.rs) | Flags neutrales como newtypes. | `OpenFlags`, `AccessMode`, `xattr`, `XATTR_*`. | 2 |
| `handle` | [`../src/handle.rs`](../src/handle.rs) | Handles opacos, derechos, clases de objeto y `HandleInfo`. | `Handle`, `HandleInfo`, `Rights`, `ObjectKind`, `INDEX_BITS`, `INDEX_MASK`. | 4 |
| `identity` | [`../src/identity.rs`](../src/identity.rs) | Identidad del producto y release. | `PRODUCT`, `PRODUCT_VERSION`, `RELEASE`, `VERSION`, `MACHINE`, `VERSION_LINE`, `OS_RELEASE`, `VERSION_SYSCTL`. | 1 |
| `ipc` | [`../src/ipc.rs`](../src/ipc.rs) | Canales IPC, mensajes, handles transferidos, eventos con plazo y contrato neutral de timers. | `MessageKind`, `MessageHeader`, `ChannelLimits`, `ChannelFlags`, `Message`, `EventMask`, `Deadline`, `EventRecord`, `TimerSpec`, `TimerFlags`, `TIMER_SPEC_VERSION`, `ClosedTarget`. | 4 |
| `ipc_hub` | [`../src/ipc_hub.rs`](../src/ipc_hub.rs) | Máquina de estados acotada de handles (`Channel`, `VmObject`, `Mapping`, `File`, `Directory`, `Timer`), canales, timers y mappings VM KNA-1 (sin locks ni allocs) usada por el dispatcher nativo. | `IpcHub`, `FsHandle`, `ClosedTarget`, `HubMessage`, `MAX_HANDLES`, `MAX_CHANNELS`, `MAX_TIMERS`, `MAX_MAPPINGS`, `MAX_MESSAGES_PER_QUEUE`, `MAX_MESSAGE_BYTES`, `MAX_QUEUE_BYTES`. | 0 |
| `memory` | [`../src/memory.rs`](../src/memory.rs) | Protección W^X, flags de mapeo, límites/validación VM y tabla acotada de mappings. | `VmProtection`, `VmMapFlags`, `VmMapRequest`, `validate_vm_range`, `VM_PAGE_SIZE`, `MAX_VM_OBJECT_SIZE`, `MAX_VM_MAPPINGS`. | 3 |
| `mount` | [`../src/mount.rs`](../src/mount.rs) | Atributos neutrales de montaje. | `RDONLY`..`NOSYMFOLLOW`, `SUPPORTED`. | 1 |
| `syscall` | [`../src/syscall.rs`](../src/syscall.rs) | Tabla, versión y validación de flags de apertura KNA-1. | `KNA_VERSION_*`, `nr` (`0..=25`, `NEXT=26`), `feature`, `KnaVersion`, `SyscallRequest`, `name`, `FS_PATH_MAX`, `FS_IO_MAX`, `validate_open_flags`. | 9 |
| `time` | [`../src/time.rs`](../src/time.rs) | Reexport de constantes y tipos de reloj neutrales. | `CLOCK_*`, `USEC_PER_SEC`, `NSEC_PER_SEC`, `NSEC_PER_SEC_U64`, `Timespec`. | 0 |
| `types` | [`../src/types.rs`](../src/types.rs) | Escalares, tiempo, credenciales, `seek` y metadata/dirents FS. | `Pid`, `Uid`, `Gid`, `Mode`, `Dev`, `Ino`, `Off`, `Size`, `ClockId`, `Timespec`, `PeerCredentials`, `FileKind`, `FileMetadata`, `FsDirEntry`, `CLOCK_*`, `seek::{SET,CUR,END}`. | 4 |

Total: 37 tests de host. La tabla no repite el detalle de cada campo; para eso
está `tecnica.md` §3 y el propio código.

## Superficie pública y contratos estables

- `KvError` es `repr(u16)`; los códigos `1..=60` no se renumeran. `as_status()`
  devuelve `-(0x1000_0000 + code)` y `from_status()` solo acepta ese rango
  negativo propio. `KvResult<T>` es `core::result::Result<T, KvError>`.
- Los escalares de [`types.rs`](../src/types.rs) son `repr(transparent)` y los
  structs neutrales son `repr(C)` con tamaño y offsets fijados por tests
  (`Timespec` 16, `PeerCredentials` 12, `FileMetadata` 112, `FsDirEntry` 24).
  Todos los layouts Linux de tiempo, terminal, límites y señales (`Timeval`,
  `Itimerval`, `Itimerspec`, `Termios`, `WinSize`, `Rlimit`, `SigEvent`,
  `SignalfdSiginfo`, `SockaddrIn`, `UtsName`) viven en
  `repos/abi-linux/src/structs.rs`.
- Las constantes de reloj neutrales (`CLOCK_REALTIME=0`..`CLOCK_BOOTTIME=7`,
  `USEC_PER_SEC`, `NSEC_PER_SEC`, `NSEC_PER_SEC_U64`) viven en
  [`types.rs`](../src/types.rs) y se reexportan desde [`time.rs`](../src/time.rs);
  `abi-linux` las reexporta sin duplicarlas.
- Los flags de [`flags.rs`](../src/flags.rs) y [`handle.rs`](../src/handle.rs)
  son newtypes con operaciones de bits; cada dominio tiene su tipo.
- `Handle` es `generation << 32 | index`; `Rights::ALL` cubre los nueve
  derechos definidos y `attenuate` nunca concede bits fuera de `parent` ni de
  `ALL`.
- `AbiDescriptor` y `AbiPersonality` son la interfaz de las personalidades;
  `AbiDescriptor::NATIVE` fija `kna-1`, KNA-1.0 y las capacidades nativas.
- `syscall::nr` es add-only: las llamadas nuevas empiezan en `nr::NEXT` y nunca
  se reutiliza un número.
- El crate es `no_std` fuera de tests, `#![forbid(unsafe_code)]` y no tiene
  dependencias. Un cambio incompatible se hace con un tipo, valor o número
  nuevo.

Ejemplo de uso del contrato desde un consumidor neutral:

```rust
use kavrion_abi::{
    AbiDescriptor, Handle, KvError, OpenFlags, Rights, syscall::KnaVersion,
};

let flags = OpenFlags::CREAT | OpenFlags::WRONLY;
assert!(flags.contains(OpenFlags::CREAT));

let handle = Handle::new(7, 1);
assert_eq!(handle.index(), 7);
assert_eq!(handle.generation(), 1);

let child = Rights::attenuate(Rights::READ | Rights::WRITE, Rights::READ);
assert_eq!(child, Rights::READ);

assert_eq!(KvError::NotFound.as_status(), -0x1000_0003);
assert_eq!(KvError::from_status(-0x1000_0003), Some(KvError::NotFound));

let version = KnaVersion::CURRENT;
assert_eq!(version.abi_major, 1);
assert_eq!(AbiDescriptor::NATIVE.name, "kna-1");
```

## Tests y verificación

| Tipo | Qué cubre | Comando |
|---|---|---|
| Host (33) | Códigos y rango de estado, newtypes y layouts `Timespec`/`PeerCredentials`/`FileMetadata`/`FsDirEntry`, constantes `CLOCK_*`/`USEC_PER_SEC`, flags/xattr, handles/derechos/clases, capacidades, identidad, montaje, descriptor de personalidad, memoria W^X, IPC/timers y tabla/versión de syscalls. Los layouts Linux (`Timeval`, `Rlimit`, `Termios`, `WinSize`, `Itimerval`/`Itimerspec`, `SigEvent`, `SignalfdSiginfo`, `SockaddrIn`, `UtsName`) se testean en `abi-linux`. | `cargo test -p kavrion-abi --offline` |
| Compilación bare-metal | Que el crate compila para el target del kernel sin `std`. | `cargo check -p kavrion-abi --target x86_64-unknown-none --offline` |
| Lint | Ausencia de avisos en el crate y sus tests. | `cargo clippy -p kavrion-abi --all-targets --offline -- -D warnings` |
| Integración externa | Registro de personalidades y despacho a través del kernel y los adaptadores. | Tests de `abi-native`, `abi-linux`, `kernel` y smokes de `repos/tests`. |

No hay un binario bare-metal propio en este crate: los smokes ejercitan la ABI
a través de `kernel` y de las personalidades.

## Límites, deuda y próximos pasos

- Fase 1/2 cerradas en contrato y servicios: los servicios neutrales viven en
  `repos/services` (`kernel-services`, 773 tests) y usan `KvError`/`KvResult`,
  los tipos neutrales de este crate y hooks ABI neutrales (`process::result`,
  `process::policy`, señales, `waitid`/`wait4`, signalfd/inotify, red, DRM/
  input, terminal, poll/select, SysV IPC, klog, exec y cache `CURRENT_ABI`).
  Tras el corte de extracción/neutralización de 2026-12-30 no conservan
  semántica/uAPI/tablas Linux de red, DRM/input, proceso/exec/señales,
  montajes, vistas, consola, poll/select, SysV IPC ni klog; esa traducción vive
  en `abi-linux`. El dispatcher nativo KNA-1 del kernel implementa `VERSION`,
  `TASK_SELF`, `YIELD`, `EXIT`, `CONSOLE_WRITE`, `TIME_*`, handles, canales,
  `EVENT_WAIT`, VM con W^X, FS por handles sobre FDs internos y timers; solo
  `TASK_SPAWN` queda reservado con `KvError::NotSupported` (falta loader nativo
  validado y bootstrap de handles). El init nativo actual es una consola de
  línea en contexto kernel.
- `KnaVersion::CURRENT` declara KNA-1.0, kernel 0.1 y los bits `HANDLES`,
  `IPC`, `EVENT_QUEUE`, `HANDLE_FS`, `TIMERS`, `VM`, `CONSOLE` y `TIME`;
  `ASYNC_SOCKETS` y `TASK_SPAWN` quedan reservados y fuera de `feature::KNA1`.
- La capa Linux no pertenece a este crate: `abi-linux` modela su contrato, la
  traducción de errores, el motor seccomp
  (`repos/abi-linux/src/seccomp/`), el codec de frame de
  señal (`signal_frame.rs`), `security_uapi/`, `linux_entry.rs`, las vistas
  Linux (`linux_views/`), el runtime Linux (`user_runtime/`) y el dispatcher
  `dispatch/` (activado con el default: 880 tests = 60 de contrato + 820 de
  adaptador, y 60 standalone). Todos los layouts POSIX/Linux (`Timeval`,
  `Itimerval`, `Itimerspec`, `Termios`, `WinSize`, `Rlimit`, `UtsName`,
  `SockaddrIn`, `SigEvent`, `SignalfdSiginfo`) viven en
  `repos/abi-linux/src/structs.rs`. El build por defecto de `kernel` es
  native-only (`default = ["abi-native"]`, sin `abi-linux`); el perfil
  Arch-compat activa la feature `abi-linux` y fija PID 1 a `AbiId::LINUX`. El
  repo `repos/abi-linux` incluye manifiesto `abi-linux.toml`
  (`contract_tests=60`, `adapter_tests=820`) y `PKGBUILD` de
  `kavrion-abi-linux`; `kernel-user` es nativo KNA-1 sobre `kavrion-abi` y el
  runtime Linux está en `abi_linux::user_runtime`.
- No hay aún conformidad binaria externa de KNA-1 ni versión de contrato
  expuesta en `/proc`; la identidad visible sale de `identity.rs` y de la capa
  que la consuma. La deuda restante de neutralidad está acotada y documentada,
  no en este contrato: servicios conserva el modelo neutral/POSIX de sesión/
  tty/fork (`repos/services/src/process/{session,tty,fork,limits}.rs`), DAC
  chmod/chown (`repos/services/src/vfs/permissions.rs:197-245`), nombres de
  opciones tmpfs (`repos/services/src/fd/mount.rs:291-333`), rutas de nodo y
  sysfs DRM (`repos/services/src/drm/mod.rs:47-49,170-178` y
  `drm/sysfs_hooks.rs`), `ping_group_range` (movido a `abi-linux`),
  (`repos/services/src/net/icmp_socket.rs:10-75`), comentarios `CLONE_NEWUTS`
  (`repos/services/src/process/uts.rs`) y catálogo devfs de test-support
  (`repos/services/src/vfs/state/test_support.rs`). No hay `AllowUser` por
  defecto en `kernel-core` (`Strict`; `AllowUser` solo lo instala
  `abi-linux/src/linux_entry.rs`), ni wrapper `dynamic::plan_main`, ni
  catálogos Linux en `repos/fs` (los fallbacks `sysfs/fallback.rs` y
  `devfs/catalog.rs` son neutrales vacíos; las vistas/catálogos Linux están en
  `abi-linux/src/linux_views/`), ni tablas rtnetlink en `repos/net`
  (el modelo neutral vive en `repos/net/src/network` y
  `repos/net/src/netlink/route.rs`; los mapeos/wire rtnetlink en
  `repos/abi-linux/src/dispatch/net/netlink/route/linux.rs` y
  `route/{wire,route_wire}.rs`; `repos/services/src/net/route.rs` convierte
  semánticamente). Los codecs de protocolo son 9P2000.L
  (`wire_error`/`map_wire_error` en `repos/fs/src/ninep/wire.rs`) y
  rtnetlink; `Rusage`, `SigAction` y `SigSet` siguen sin modelar en
  `abi-linux/src/structs.rs`.
- Cualquier tipo nuevo que cruce la frontera necesita test de tamaño,
  alineación y offsets; no se acepta un layout sin comprobación.

## Documentos relacionados y reglas de dependencia

Dentro del workspace, por nombre:

- `repos/abi-native/docs/README.md`: personalidad nativa por defecto que
  implementa `AbiPersonality` sobre este contrato.
- `repos/abi-linux/docs/README.md`: capa Linux opcional, traducción de errores
  y contrato Linux movido.
- `repos/kernel/src/abi.rs`: composición y registro de personalidades del
  kernel.
- `repos/tests/`: smokes que validan el comportamiento observable.
- [`docs/estado-y-roadmap.md`](../../../docs/estado-y-roadmap.md),
  [`docs/estructura.md`](../../../docs/estructura.md) y
  [`docs/build-y-pruebas.md`](../../../docs/build-y-pruebas.md): estado,
  organización y validación del workspace.

Reglas de dependencia:

```text
kavrion-abi -> (nada)
abi-native, abi-linux, kernel, kernel-core, kernel-fs, kernel-net,
kernel-services
    -> kavrion-abi
```

`abi-native` no depende de `abi-linux`; `abi-linux` es la única capa que
modela el contrato Linux y depende de `kavrion-abi` (con `kernel-adapter`
añade `kernel-core`/`kernel-services`); `kernel-services` depende de
`kavrion-abi` y nunca de capas ABI. No debe haber dependencias circulares ni
crates externos dentro de `kavrion-abi`.

## Cómo mantener este índice

1. Si añades, renombras o eliminas un documento en `docs/`, actualiza el
   inventario y el mapa de tareas en el mismo cambio. El README del repo es el
   índice y debe enlazar la página nueva.
2. Si añades un módulo, un tipo público o un test relevante, actualiza la tabla
   de módulos (`contrato.md` y este documento) y el total de tests (`estado.md`).
3. Si cambias un contrato estable, actualiza `tecnica.md` §3-§5, el test de
   layout y la sección de límites.
4. Si cambia el estado de fases, actualiza `estado.md` y “Límites, deuda y
   próximos pasos” sin prometer funcionalidad que el código no tenga.
5. Verifica que todos los enlaces relativos (`../src/...`, `../README.md`,
   `contrato.md`, `estado.md`, `uso.md`, `licencia.md`, `tecnica.md`,
   `estructura.md`) resuelven. No uses rutas absolutas locales ni enlaces a
   documentos internos que no estén publicados en el repo.
