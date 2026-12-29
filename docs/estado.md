# abi — estado y pendientes

## Estado actual

Fase 2/3 del refactor ABI: el crate neutral `kavrion-abi` está separado y
congelado como base del resto de capas.

- Paquete `kavrion-abi` (import `kavrion_abi`), `no_std` fuera de tests,
  `#![forbid(unsafe_code)]`, sin dependencias y con `alloc` solo para `Message`
  y tests.
- Módulos reales en `src/`: `abi`, `caps`, `error`, `flags`, `handle`,
  `identity`, `ipc`, `memory`, `mount`, `syscall`, `time` y `types`.
- Tipos y constantes neutrales compartidos con servicios y personalidades:
  `Timespec`, `PeerCredentials`, `FileKind`, `FileMetadata`, `FsDirEntry`,
  `CLOCK_*`, módulo `time`, `USEC_PER_SEC` y `NSEC_PER_SEC_U64`, además de
  flags, escalares, handles/ipc/syscall y `seek` (`SET`/`CUR`/`END`). Todos los
  layouts POSIX/Linux (`Timeval`, `Rlimit`, `Termios`, `WinSize`, `Itimerval`,
  `Itimerspec`, `UtsName`, `SockaddrIn`, `SigEvent`, `SignalfdSiginfo`) están
  en `repos/abi-linux/src/structs.rs`.
- `KvError` tiene 60 variantes con códigos estables 1..=60 y estado crudo
  `-0x1000_0000 - code`; `KvResult` es el resultado neutral del kernel.
- `KnaVersion::CURRENT` declara KNA-1.0, kernel 0.1 y los bits de
  característica `HANDLES`, `IPC`, `EVENT_QUEUE`, `HANDLE_FS`, `TIMERS`, `VM`
  (bit 8), `CONSOLE` y `TIME`; `ASYNC_SOCKETS` y `TASK_SPAWN` quedan
  reservados y fuera de `KNA1`. `HandleInfo` se añadió para `HANDLE_INFO`;
  `ipc_hub.rs` implementa la tabla acotada de handles (`VmObject`, `Mapping`,
  `File`, `Directory`, `Timer`, `Channel`), canales, timers y mappings VM usada
  por el dispatcher nativo (sin locks/allocs). `SEEK_DATA`/`SEEK_HOLE` se
  movieron a `abi_linux::types::seek`; todos los layouts POSIX/Linux
  (`Timeval`, `Rlimit`, `Termios`, `WinSize`, `Itimerval`, `Itimerspec`,
  `UtsName`, `SockaddrIn`, `SigEvent`, `SignalfdSiginfo`) viven en
  `repos/abi-linux/src/structs.rs`, no en `kavrion-abi`.
- La tabla `syscall::nr` enumera 26 llamadas (`VERSION=0`..`TIMER_SET=25`,
  `NEXT=26`) con nombre estable en `syscall::name`.
- `AbiDescriptor::NATIVE` declara `id=NATIVE`, `abi 1.0`, `runtime 1.0`,
  capacidades `ABI_CAP_NATIVE | ABI_CAP_HANDLE_TRANSFER | ABI_CAP_COEXISTENT`
  y nombre `kna-1`.
- `identity` publica `PRODUCT="Kavrion"`, `PRODUCT_VERSION="0.1.0"`,
  `RELEASE="0.1.0-kavrion"`, `VERSION="#1 Kavrion 0.1.0"`, `MACHINE="x86_64"`,
  `VERSION_LINE`, `OS_RELEASE=RELEASE` y `VERSION_SYSCTL=VERSION`. `SYSNAME`
  no vive aquí: lo aporta `abi-linux` como `Linux` para su capa de
  compatibilidad.
- Suite de host: **33 tests**, todos en `#[cfg(test)] mod tests` dentro de `src/`
  (incluye layouts de `Timespec`/`PeerCredentials`/`FileMetadata`/`FsDirEntry` y
  `TimerSpec`, máquinas de estados VM/timers/handles FS y validación de flags).

## Relación con el kernel y las personalidades

- `repos/abi-native` implementa `AbiPersonality` para `AbiId::NATIVE` y
  depende solo de `kavrion-abi`.
- `repos/services` (`kernel-services`, 705 tests) concentra los servicios
  neutrales (procesos, fd, VFS, consola, red, DRM, input, almacenamiento,
  drivers, `user_mem`, `console_io`, `timer`, `poll_support`, `select`,
  `sysvipc`, `init`, hooks ABI neutrales, APIs neutrales de red/terminal/
  poll/exec y cache `CURRENT_ABI`) sobre `KvError`/`KvResult` y los tipos
  neutrales de este crate; no depende de `abi-linux` ni `abi-native`, y su
  feature `test-support` expone helpers de prueba.
- `repos/abi-linux` (`abi-linux`, 773 tests default = 50 contrato + 723
  adaptador y 50 standalone) es la capa Linux opcional: depende de
  `kavrion-abi`, aporta `AbiId::LINUX`, el contrato Linux movido (todos los
  layouts POSIX/Linux en `structs.rs`), `convert`, el motor seccomp
  (`repos/abi-linux/src/seccomp/`), el codec de frame de señal
  (`repos/abi-linux/src/signal_frame.rs`), `security_uapi/`, `linux_entry.rs`,
  `linux_views/`, `user_runtime/` (feature
  `user-runtime`) y el dispatcher `dispatch/` (uAPI de red/netlink, DRM/input,
  proceso/exec, montajes, consola, poll/select, SysV IPC y klog, feature
  `kernel-adapter`). El repo incluye manifiesto `abi-linux.toml`
  (`contract_tests=50`, `adapter_tests=723`) y `PKGBUILD` de
  `kavrion-abi-linux`. `repos/user` (`kernel-user`, 22 tests) es userland nativo
  KNA-1 sobre `kavrion-abi`; el runtime Linux se movió a
  `abi_linux::user_runtime`.
- `repos/kernel/src/abi.rs` registra `NativePersonality` siempre y
  `LinuxPersonality` solo con `#[cfg(feature = "abi-linux")]` y despacha por el
  `AbiId` de la tarea. El dispatcher nativo cubre `VERSION`, `TASK_SELF`,
  `YIELD`, `EXIT`, `CONSOLE_WRITE`, `TIME_*`, handles (`HANDLE_CLOSE/DUP/INFO`),
  canales (`CHANNEL_CREATE/SEND/RECV`), `EVENT_WAIT`, VM (`VM_CREATE/MAP/UNMAP/
  PROTECT` con W^X/FIXED/LAZY), FS (`FS_OPEN/READ/WRITE/STAT/READDIR`) y timers
  (`TIMER_CREATE/SET`); solo `TASK_SPAWN` devuelve `KvError::NotSupported` por
  falta de loader nativo validado y bootstrap de handles.
- El build por defecto de `kernel` es native-only (`default = ["abi-native"]`,
  `cargo tree -p kernel` no incluye `abi-linux`) y sin la feature ejecuta
  `repos/kernel/src/native.rs` (init nativo de línea en contexto kernel). El
  perfil
  Arch-compat activa la feature `abi-linux` y fija PID 1 a `AbiId::LINUX`; el
  default de tareas en `kernel-services` es `AbiId::NATIVE`.

## Fases y quehacer futuro

1. **Fase 1 (completada)**: contrato neutral KNA-1, errores propios, tipos,
   flags, handles, capacidades, identidad, personalidades y registro del kernel.
   Cerrada en contrato y tests de host.
2. **Fase 2 (completada)**: servicios neutrales movidos a `repos/services`
   (`kernel-services`, 705 tests) sobre `KvError`/`KvResult`, tipos neutrales y
   hooks ABI neutrales; `abi-linux` contiene el dispatcher `dispatch/` con
   feature `kernel-adapter`, `seccomp/`, `signal_frame.rs`, `security_uapi/`,
   `linux_views/` y `user_runtime/`, y `kernel` tiene perfil default
   native-only con init nativo. El dispatcher nativo ya conecta las syscalls
   KNA-1 de handles, VM, tiempo, consola, canales, eventos, FS y timers; queda
   `TASK_SPAWN` y los servicios nativos completos (transferencia de handles IPC,
   VM shared/reserve/guard/parcial, wait queues).
3. **Fase 3 — traducción Linux completa (en curso)**: `abi-linux` traduce flags,
   estructuras, capacidades, errores, seccomp, frames de señal, file caps,
   vistas `/proc`/`/sys`/cgroup2/`/dev`/`/dev/pts`/`kmsg` y uAPI de red/DRM/
   input/montajes/consola/poll/SysV/klog a las primitivas neutrales; la deuda
   restante está en el inventario neutral de `repos/net/src/netlink/route.rs`,
   el codec rtnetlink en `repos/abi-linux/src/dispatch/net/`, fallbacks mínimos
   en `repos/fs` y wrappers/comentarios neutros.
4. **Fase 4 — empaquetado modular y cierre**: el manifiesto
   `abi-linux.toml` (schema 1, `default=false`) y `PKGBUILD` de
   `kavrion-abi-linux` ya existen; el perfil Arch-compat activa la feature
   `abi-linux` y el default native-only no la enlaza. Quedan firma del
   adaptador, sincronizar el bloque de conformidad del manifiesto y activación
   modular completa. El repositorio es `repos/abi` y el package `kavrion-abi`.

## Límites y deuda

- El dispatcher KNA-1 del kernel cubre `VERSION`, `TASK_SELF`, `YIELD`,
  `EXIT`, consola/tiempo, handles (`HANDLE_CLOSE/DUP/INFO`), canales
  (`CHANNEL_CREATE/SEND/RECV`, sin transferencia de handles: flags HANDLES/CLOSE
  -> `NotSupported`), `EVENT_WAIT` (con timer/deadline y polling con
  `yield_current`), VM (`VM_CREATE/MAP/UNMAP/PROTECT`, anónimo privado con W^X
  estricto/`FIXED`/`LAZY`, sin SHARED/RESERVE/GUARD ni unmap/protect
  parciales), FS (`FS_OPEN/READ/WRITE/STAT/READDIR`, solo ficheros regulares/
  directorios, buffers 64 KiB, path 4096, FDs internos ocultos) y timers
  (`TIMER_CREATE/SET`). Tabla global: 32 handles/4 canales/8 timers/16
  mappings. `TASK_SPAWN` queda reservado con `NotSupported` (loader nativo
  validado y bootstrap de handles pendientes).
- `KnaVersion::CURRENT` declara los bits de característica de KNA-1.0, pero la
  disponibilidad efectiva de cada servicio depende del dispatcher; el bit
  `ASYNC_SOCKETS` está reservado y no forma parte de `feature::KNA1`.
- La capa Linux es opcional en `kernel` (default native-only sin enlazarla); el
  perfil Arch-compat la activa explícitamente con la feature `abi-linux`. El
  paquete base (manifiesto + `PKGBUILD`) existe; firma (`signed=false`) y
  activación modular completa quedan pendientes.
- `kernel-services` ya no conserva semántica Linux de red, DRM/input, proceso/
  exec/señales/file caps, montajes, vistas, consola, poll/select, SysV IPC ni
  klog; la uAPI y sus tablas están en `abi-linux`. Deuda residual honesta:
  inventario neutral en `repos/net/src/netlink/route.rs` y codec rtnetlink en
  `repos/abi-linux/src/dispatch/net/`; fallbacks mínimos en
  `repos/fs/src/sysfs/fallback.rs` y `repos/fs/src/devfs/catalog.rs`;
  comentarios en `repos/services/src/fd/mount.rs`; wrapper
  `dynamic::plan_main(&Elf64Header)`/`ElfError` en
  `repos/services/src/dynamic/mod.rs`; default `AllowUser` en
  `repos/core/src/policy.rs`; reloj/timers KNA con polling/yield;
  `kavrion-abi` aún conserva `Timespec`, escalares y
  `CLOCK_*`. Los servidores/servicios KNA-1 nativos completos, el userland
  ring3 nativo y ARM/microkernel son trabajo posterior.
- La identidad visible sale de `identity` y de la capa que la consuma; la
  identidad de la vista `/proc` (incluido `ostype`) la instala
  `abi-linux/src/linux_views/` con `ProcIdentity`/`set_proc_identity`
  (`Kavrion` en nativo y `Linux` en compat).
- La conformidad cruzada entre KNA-1 y las personalidades se verifica con tests
  de host en cada crate y con los smokes del workspace; no existe aún un helper
  de conformidad binaria externo.

Véase [`tecnica.md`](tecnica.md) §7 para el detalle de diseño y
[`docs/README.md`](README.md) § Límites, deuda y próximos pasos.
