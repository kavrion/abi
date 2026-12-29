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
  `Timespec`, `Timeval`, `Rlimit`, `Termios`, `WinSize`, `Itimerval`,
  `Itimerspec`, `PeerCredentials`, `CLOCK_*`, módulo `time`, `USEC_PER_SEC` y
  `NSEC_PER_SEC_U64`, además de flags y escalares existentes. `UtsName`,
  `SockaddrIn`, `SigEvent` y `SignalfdSiginfo` ya no están en `kavrion-abi`:
  se movieron a `repos/abi-linux/src/structs.rs`.
- `KvError` tiene 60 variantes con códigos estables 1..=60 y estado crudo
  `-0x1000_0000 - code`; `KvResult` es el resultado neutral del kernel.
- `KnaVersion::CURRENT` declara KNA-1.0, kernel 0.1 y los bits de
  característica `HANDLES`, `IPC`, `EVENT_QUEUE`, `HANDLE_FS` y `TIMERS`
  (`ASYNC_SOCKETS` reservado, aún fuera de `KNA1`).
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
- Suite de host: 22 tests, todos en `#[cfg(test)] mod tests` dentro de `src/`
  (incluye `neutral_struct_layouts_and_clock_constants` en `types.rs`).

## Relación con el kernel y las personalidades

- `repos/abi-native` implementa `AbiPersonality` para `AbiId::NATIVE` y
  depende solo de `kavrion-abi`.
- `repos/services` (`kernel-services`, 779 tests) concentra los servicios
  neutrales (procesos, fd, VFS, consola, red, DRM, input, almacenamiento,
  drivers, `user_mem`, `console_io`, `timer`, `poll_support`, `select`,
  `sysvipc`, `init`, hooks ABI neutrales y cache `CURRENT_ABI`) sobre
  `KvError`/`KvResult` y los tipos neutrales de este crate; no depende de
  `abi-linux` ni `abi-native`, y su feature `test-support` expone helpers de
  prueba.
- `repos/abi-linux` (`abi-linux`, 404 tests con adaptador y 49 standalone) es
  la capa Linux opcional: depende de `kavrion-abi`, aporta `AbiId::LINUX`, el
  contrato Linux movido (incluidos `UtsName`, `SockaddrIn`, `SigEvent` y
  `SignalfdSiginfo` en `structs.rs`), la traducción de errores, el motor
  seccomp (`src/seccomp/`), el codec de frame de señal (`signal_frame.rs`) y el
  dispatcher `dispatch/` (62 archivos, feature `kernel-adapter`).
  `kernel-user` usa `default-features = false` (solo contrato, sin
  `kernel-services`). El repo incluye manifiesto `abi-linux.toml` (schema 1,
  `default=false`) y `PKGBUILD` de `kavrion-abi-linux`.
- `repos/kernel/src/abi.rs` registra `NativePersonality` siempre y
  `LinuxPersonality` solo con `#[cfg(feature = "abi-linux")]` y despacha por el
  `AbiId` de la tarea. El dispatcher nativo real del kernel cubre por ahora
  `VERSION` (copia validada de `KnaVersion`), `TASK_SELF`, `YIELD` y `EXIT`, y
  devuelve `KvError::NotSupported` para el resto.
- El build por defecto de `kernel` es native-only (`default = ["abi-native"]`,
  `cargo tree -p kernel` no incluye `abi-linux`) y sin la feature ejecuta
  `src/native.rs` (init nativo de línea en contexto kernel). El perfil
  Arch-compat activa la feature `abi-linux` y fija PID 1 a `AbiId::LINUX`; el
  default de tareas en `kernel-services` es `AbiId::NATIVE`.

## Fases y quehacer futuro

1. **Fase 1 (completada)**: contrato neutral KNA-1, errores propios, tipos,
   flags, handles, capacidades, identidad, personalidades y registro del kernel.
   Cerrada en contrato y tests de host.
2. **Fase 2 (completada)**: servicios neutrales movidos a `repos/services`
   (`kernel-services`, 779 tests) sobre `KvError`/`KvResult`, tipos neutrales y
   hooks ABI neutrales; `abi-linux` contiene el dispatcher `dispatch/` con
   feature `kernel-adapter`, `seccomp/` y `signal_frame.rs`, y `kernel` tiene
   perfil default native-only con init nativo. Queda conectar las syscalls KNA-1
   de handles, VM, tiempo, consola, canales, eventos, FS y temporizadores en el
   dispatcher nativo (cada llamada conserva número y layout `repr(C)`).
3. **Fase 3 — traducción Linux completa (en curso)**: `abi-linux` traduce flags,
   estructuras, capacidades, errores, seccomp y frames de señal a las primitivas
   neutrales; la deuda restante está en superficies de servicio/protocolo
   (`/proc`, `/sys`, cgroup2, netlink, DRM/input/console, loader ELF/auxv) y en
   los codecs wire 9P2002.L/netlink, no en `kavrion-abi`.
4. **Fase 4 — empaquetado modular y cierre**: el manifiesto
   `abi-linux.toml` (schema 1, `default=false`) y `PKGBUILD` de
   `kavrion-abi-linux` ya existen; el perfil Arch-compat activa la feature
   `abi-linux` y el default native-only no la enlaza. Quedan firma del
   adaptador, sincronizar el bloque de conformidad del manifiesto y activación
   modular completa. El repositorio es `repos/abi` y el package `kavrion-abi`.

## Límites y deuda

- El dispatcher KNA-1 del kernel solo implementa el subconjunto mínimo de
  Fase 1/2 (`VERSION`, `TASK_SELF`, `YIELD`, `EXIT`); el resto de llamadas
  listadas en `syscall::nr` son contrato futuro y devuelven `NotSupported`
  hasta que existan sus servicios neutrales.
- `KnaVersion::CURRENT` declara los bits de característica de KNA-1.0, pero la
  disponibilidad efectiva de cada servicio depende del dispatcher; el bit
  `ASYNC_SOCKETS` está reservado y no forma parte de `feature::KNA1`.
- La capa Linux es opcional en `kernel` (default native-only sin enlazarla); el
  perfil Arch-compat la activa explícitamente con la feature `abi-linux`. El
  paquete base (manifiesto + `PKGBUILD`) existe; firma y activación modular
  completa quedan pendientes.
- `kernel-services` ya no conserva codificación Linux de frames/eventos,
  constantes de señales/inotify/seccomp/waitid, `ostype` fijo ni el adaptador
  de tests antiguo. La deuda restante está en superficies de servicio/protocolo:
  `/proc`, `/sys`, cgroup2 y sus backends; netlink y `net/netlink_socket`;
  DRM/input/console termios e ioctls UAPI; structs POSIX/Linux compartidos
  (`Termios`, `WinSize`, `Timeval`, `Itimerval`, `Itimerspec`, `Rlimit`) en
  `kavrion-abi`; codecs wire 9P2002.L/netlink (`wire_error`, `linux_errno`); y
  loader ELF/auxv/platform Linux en servicios. Los servidores/servicios KNA-1
  nativos completos, el userland ring3 nativo y ARM/microkernel son trabajo
  posterior.
- La identidad visible sale de `identity` y de la capa que la consuma; el
  `ostype` de `/proc/sys/kernel/ostype` es configurable
  (`set_proc_ostype`/`proc_ostype`, default producto Kavrion y `Linux` en el
  perfil compat).
- La conformidad cruzada entre KNA-1 y las personalidades se verifica con tests
  de host en cada crate y con los smokes del workspace; no existe aún un helper
  de conformidad binaria externo.

Véase [`tecnica.md`](tecnica.md) §7 para el detalle de diseño y
[`docs/README.md`](README.md) § Límites, deuda y próximos pasos.
