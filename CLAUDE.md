# CLAUDE.md — Vigil

## Qué es Vigil

Vigil es una aplicación de escritorio open source para Windows que actúa como firewall de aplicaciones. Permite monitorizar todas las conexiones de red activas del sistema, identificar qué proceso genera cada conexión, y crear reglas para bloquear o permitir tráfico por proceso, IP o puerto.

Es similar a Portmaster pero construido desde cero con Rust + Tauri + React.

Repositorio público en GitHub bajo licencia GPL-3.0.

---

## Stack

| Capa            | Tecnología                            |
| --------------- | ------------------------------------- |
| Desktop runtime | Tauri v2                              |
| Backend         | Rust (stable, x86_64-pc-windows-msvc) |
| Frontend        | React + TypeScript + Vite             |
| Estilos         | Tailwind CSS                          |
| Estado global   | Zustand                               |
| Base de datos   | SQLite via `rusqlite`                 |
| Comunicación    | Tauri commands (invoke)               |

**No se usa Next.js.** El frontend son archivos estáticos servidos por Tauri. No hay servidor Node corriendo en producción.

---

## Arquitectura

### Backend — Hexagonal (Ports & Adapters)

El backend sigue arquitectura hexagonal estricta. El dominio no tiene dependencias externas. Los traits definen los puertos. La infraestructura implementa los puertos para Windows.

```
src-tauri/src/
├── main.rs                  # Entry point, arranca Tauri
├── lib.rs                   # Registra los Tauri commands
├── commands.rs              # Tauri commands — solo delegan a application/, nunca tienen lógica
│
├── domain/
│   ├── mod.rs
│   ├── models.rs            # Structs puros: Connection, Process, Rule
│   └── ports.rs             # Traits: ConnectionPort, FirewallPort, RuleRepository
│
├── application/
│   ├── mod.rs
│   ├── monitor.rs           # Caso de uso: obtener conexiones activas
│   └── block.rs             # Caso de uso: bloquear/permitir proceso
│
└── infrastructure/
    ├── mod.rs
    ├── windows/
    │   ├── mod.rs
    │   ├── connections.rs   # Implementa ConnectionPort — lee conexiones via IP Helper API
    │   └── firewall.rs      # Implementa FirewallPort — gestiona reglas via Windows Firewall API
    └── sqlite/
        ├── mod.rs
        └── rules.rs         # Implementa RuleRepository — persiste reglas en SQLite
```

#### Reglas de arquitectura backend

- `commands.rs` **nunca tiene lógica de negocio**. Solo recibe la llamada de Tauri, llama al caso de uso correspondiente en `application/` y devuelve el resultado.
- `domain/` **no importa nada de Tauri, Windows ni SQLite**. Es Rust puro.
- `application/` **no importa nada de infraestructura**. Solo trabaja con los traits de `domain/ports.rs`.
- `infrastructure/` implementa los traits. Es el único lugar donde se usan crates de Windows o SQLite.
- Los structs de `domain/models.rs` deben implementar `serde::Serialize` y `serde::Deserialize` para poder ser enviados al frontend via Tauri.

#### Flujo de una llamada

```
Frontend (React)
  → invoke('get_connections')
  → commands.rs::get_connections()
  → application::monitor::MonitorService::get_connections()
  → infrastructure::windows::connections::WindowsConnectionAdapter (implementa ConnectionPort)
  → devuelve Vec<Connection> serializado como JSON al frontend
```

---

### Frontend — Feature-based

```
src/
├── features/
│   ├── connections/         # Todo lo relacionado con la tabla de conexiones
│   │   ├── components/
│   │   ├── hooks/
│   │   └── index.ts
│   ├── firewall/            # Todo lo relacionado con reglas
│   │   ├── components/
│   │   ├── hooks/
│   │   └── index.ts
│   └── dashboard/           # Vista principal
│       ├── components/
│       └── index.ts
├── components/              # Componentes UI genéricos y reutilizables
├── hooks/                   # Hooks globales (no ligados a una feature)
├── store/                   # Estado global con Zustand
│   └── vigil.ts
├── types/                   # Tipos TypeScript compartidos (deben coincidir con domain/models.rs)
│   └── index.ts
├── App.tsx
├── main.tsx
└── index.css
```

#### Reglas de arquitectura frontend

- Toda comunicación con el backend se hace via `invoke` de `@tauri-apps/api/core`, nunca fetch ni axios.
- Los tipos TypeScript en `src/types/` deben ser el espejo exacto de los structs de `domain/models.rs`.
- El polling de conexiones activas se hace cada 2 segundos desde un hook personalizado, no desde componentes.
- No hay lógica de sistema en el frontend. Si necesitas algo del SO, es un Tauri command.
- El diseño es oscuro y minimalista. Sin colores llamativos innecesarios.

---

## Modelos principales

```rust
// domain/models.rs

pub struct Connection {
    pub pid: u32,
    pub process_name: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub protocol: Protocol,   // TCP | UDP
    pub state: ConnectionState,
}

pub struct Rule {
    pub id: u32,
    pub process_name: String,
    pub action: RuleAction,   // Allow | Block
    pub target: RuleTarget,   // Process | Ip | Port
}
```

Los tipos TypeScript correspondientes en `src/types/index.ts` deben coincidir exactamente con estos structs.

---

## Tauri commands disponibles

| Command           | Descripción                                                 |
| ----------------- | ----------------------------------------------------------- |
| `get_connections` | Devuelve `Vec<Connection>` con todas las conexiones activas |
| `get_rules`       | Devuelve `Vec<Rule>` con todas las reglas persistidas       |
| `create_rule`     | Crea una regla nueva y la aplica en el firewall de Windows  |
| `delete_rule`     | Elimina una regla por ID                                    |

Todos los commands se registran en `lib.rs` dentro de `tauri::Builder::default().invoke_handler(...)`.

---

## Crates de Rust relevantes

| Crate                  | Uso                                                 |
| ---------------------- | --------------------------------------------------- |
| `tauri`                | Runtime desktop                                     |
| `serde` + `serde_json` | Serialización de structs para enviar al frontend    |
| `rusqlite`             | Base de datos SQLite para persistir reglas          |
| `windows`              | Acceso a Windows APIs (IP Helper, Windows Firewall) |
| `tokio`                | Async runtime si se necesita concurrencia           |

---

## Convenciones de código

### Rust
- Nombres de archivos y módulos en `snake_case`.
- Structs y traits en `PascalCase`.
- Los traits de puerto siguen el patrón `NombrePort` (ej: `ConnectionPort`, `FirewallPort`).
- Las implementaciones de infraestructura siguen el patrón `WindowsNombreAdapter` (ej: `WindowsConnectionAdapter`).
- Usar `thiserror` para definir errores propios en cada capa.
- Propagar errores con `?`, nunca usar `unwrap()` en producción.

### TypeScript / React
- Componentes en `PascalCase`.
- Hooks con prefijo `use` en `camelCase`.
- Tipos e interfaces en `PascalCase`.
- No usar `any`. Tipar siempre correctamente.
- Preferir componentes funcionales con hooks.

---

## Lo que NO hacer

- **No poner lógica en `commands.rs`** — solo delegación.
- **No importar crates de Windows en `domain/`** — el dominio es puro.
- **No usar `fetch` o `axios` en el frontend** — toda comunicación es via `invoke`.
- **No usar `unwrap()`** en código que llegue a producción.
- **No duplicar tipos** — los tipos TypeScript deben derivarse de los structs Rust, no inventarse independientemente.

---

## Estado actual del proyecto

- [x] Proyecto Tauri scaffoldeado con React + TypeScript
- [ ] Estructura de carpetas hexagonal creada en `src-tauri/src/`
- [ ] Modelos de dominio definidos en `domain/models.rs`
- [ ] Traits de puerto definidos en `domain/ports.rs`
- [ ] Implementación Windows de lectura de conexiones
- [ ] Implementación Windows de gestión de firewall
- [ ] Persistencia de reglas en SQLite
- [ ] Frontend: tabla de conexiones en tiempo real
- [ ] Frontend: panel de gestión de reglas
- [ ] Frontend: gráfica de tráfico
- [ ] Build de producción (.exe instalable)

---

## Próximo paso

Crear la estructura de carpetas hexagonal en `src-tauri/src/` y definir los modelos y traits en `domain/`.