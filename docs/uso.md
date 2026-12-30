# abi — uso y verificación

## Build y tests

Desde la raíz del workspace del kernel Kavrion:

```bash
source scripts/env.sh
cargo test -p kavrion-abi --offline
```

La suite de host suma **33 tests**. El paquete se llama `kavrion-abi` y se
importa como `kavrion_abi`; el directorio del repositorio es `repos/abi`.

Comprobaciones adicionales:

```bash
cargo check -p kavrion-abi --target x86_64-unknown-none --offline
cargo clippy -p kavrion-abi --all-targets --offline -- -D warnings
```

## Verificación

La matriz completa (tests de host por módulo, compilación bare-metal, lint y
smokes de integración) está en [`docs/README.md`](README.md) § Tests y
verificación. El crate no tiene binario bare-metal propio: los smokes ejercitan
la ABI a través de `kernel`, `kernel-core` y las personalidades.

El contrato de `KNA-1` se valida en host con tests de códigos de error,
tamaños/offsets `repr(C)`, máscaras de flags/capacidades/derechos, números de
syscall y descriptor de personalidad.

## Workspace

Este repositorio (`kavrion-abi` en `repos/abi`) forma parte del workspace del
kernel Kavrion y se edita junto al resto de repos de componentes bajo `repos/`.
Los crates entre repos usan dependencias de path hermanas; `abi-linux` y
`abi-native` lo declaran como `kavrion-abi = { path = "../abi" }`, y
`kernel-services` depende de él para sus errores/tipos neutrales. Tras el corte
de extracción/neutralización de 2026-12-29, `kernel-services` suma 703 tests y
expone hooks/APIs neutrales, `abi-linux` suma 811 tests default (50 contrato +
761 adaptador) y el workspace valida 3067 tests passed / 0 failed / 1 ignored;
el contrato neutral y sus 33 tests no cambian. Clona el workspace completo para
compilar.
