# cfdi-rust — Monorepo Rust para facturación electrónica SAT

Réplica en Rust de los **34 paquetes** de [cfdi-node](../cfdi-node). Es un **Cargo workspace**: cada crate vive en `packages/<grupo>/<nombre>/` y se puede compilar y versionar de forma independiente.

## Requisitos

- **Rust** con edición **2021** (recomendado **rustc 1.71** o superior).

Instalación con [rustup](https://rustup.rs/):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Comprueba la instalación:

```bash
rustc --version && cargo --version
```

## Inicio rápido

```bash
cd cfdi-rust
cargo build --workspace
cargo test --workspace
```

## Estructura del proyecto

El workspace raíz declara los miembros con globs sobre `packages/`:

```
cfdi-rust/
├── Cargo.toml                 ← [workspace] y [workspace.dependencies]
└── packages/
    ├── cfdi/                  ← @cfdi/* (Node)
    ├── sat/                   ← @sat/*
    ├── clir/                  ← @clir/* y Saxon HE
    └── renapo/                ← @renapo/*
```

Cada carpeta bajo `packages/<grupo>/<nombre>/` es un crate con su propio `Cargo.toml`, `src/` y `tests/`.

## Paquetes (34 crates)

### CFDI (`packages/cfdi/`)

| Crate | Ruta |
| --- | --- |
| `cfdi-cancelacion` | `cfdi/cancelacion/` |
| `cfdi-catalogos` | `cfdi/catalogos/` |
| `cfdi-cleaner` | `cfdi/cleaner/` |
| `cfdi-complementos` | `cfdi/complementos/` |
| `cfdi-csd` | `cfdi/csd/` |
| `cfdi-csf` | `cfdi/csf/` |
| `cfdi-descarga` | `cfdi/descarga/` |
| `cfdi-designs` | `cfdi/designs/` |
| `cfdi-elements` | `cfdi/elements/` |
| `cfdi-estado` | `cfdi/estado/` |
| `cfdi-expresiones` | `cfdi/expresiones/` |
| `cfdi-pdf` | `cfdi/pdf/` |
| `cfdi-retenciones` | `cfdi/retenciones/` |
| `cfdi-rfc` | `cfdi/rfc/` |
| `cfdi-schema` | `cfdi/schema/` |
| `cfdi-transform` | `cfdi/transform/` |
| `cfdi-types` | `cfdi/types/` |
| `cfdi-utils` | `cfdi/utils/` |
| `cfdi-validador` | `cfdi/validador/` |
| `cfdi-xml` | `cfdi/xml/` |
| `cfdi-xml2json` | `cfdi/xml2json/` |
| `cfdi-xsd` | `cfdi/xsd/` |

### SAT (`packages/sat/`)

| Crate | Ruta |
| --- | --- |
| `sat-auth` | `sat/auth/` |
| `sat-banxico` | `sat/banxico/` |
| `sat-captcha` | `sat/captcha/` |
| `sat-contabilidad` | `sat/contabilidad/` |
| `sat-diot` | `sat/diot/` |
| `sat-opinion` | `sat/opinion/` |
| `sat-pacs` | `sat/pacs/` |
| `sat-recursos` | `sat/recursos/` |
| `sat-scraper` | `sat/scraper/` |

### CLIR (`packages/clir/`)

| Crate | Ruta |
| --- | --- |
| `clir-openssl` | `clir/openssl/` |
| `clir-saxonhe` | `clir/saxonhe/` |

### RENAPO (`packages/renapo/`)

| Crate | Ruta |
| --- | --- |
| `renapo-curp` | `renapo/curp/` |

## Cómo usar un crate

Desde otro proyecto en el monorepo SAT, añade la dependencia con `path`:

```toml
[dependencies]
cfdi-rfc = { path = "../cfdi-rust/packages/cfdi/rfc" }
```

Cuando los crates se publiquen en [crates.io](https://crates.io), podrás usar la versión semántica:

```toml
cfdi-rfc = "0.1"
```

Ejemplo mínimo con validación de RFC:

```rust
use cfdi_rfc::Rfc;

fn main() {
    // RFC genérico “público en general” (caso especial válido en CFDI)
    match Rfc::of("XAXX010101000") {
        Ok(rfc) => println!("RFC válido: {}", rfc.as_str()),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

## Dependencias compartidas

En el `Cargo.toml` del workspace, la sección **`[workspace.dependencies]`** centraliza versiones de crates comunes (`serde`, `thiserror`, `regex`, `sha2`, `base64`, `uuid`, `chrono`, `rand`, etc.). Cada miembro referencia con `dependency = { workspace = true }`, de modo que las versiones se alinean sin duplicar números en 34 `Cargo.toml`.

## Tests

Todo el workspace:

```bash
cargo test --workspace
```

Un solo crate (por el **nombre del paquete** en `Cargo.toml`):

```bash
cargo test -p cfdi-rfc
```

## Versionamiento

Cada crate tiene su **`version`** en su propio `Cargo.toml`. No hay aún una herramienta integrada tipo `mix bump` del proyecto Elixir; para releases coordinados puedes usar [cargo-release](https://github.com/crate-ci/cargo-release) u otra estrategia manual.

## Diferencias con Node.js

| Aspecto | En Rust (este repo) |
| --- | --- |
| Contratos extensibles | **Traits** en lugar de interfaces/clases |
| Errores | **`Result<T, E>`** en lugar de excepciones |
| Variantes cerradas | **Enums fuertes** y *pattern matching* |
| JSON/XML, etc. | **Serde** para serialización |
| Abstracciones | **Abstracciones de coste cero** donde aplica |

---

Réplica paralela en otros lenguajes: [cfdi-elixir](../cfdi-elixir).
