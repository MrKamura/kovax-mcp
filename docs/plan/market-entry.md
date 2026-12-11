# Kovax MCP — План выхода на рынок

**Версия**: 1.0  
**Дата**: 2026-12-11  
**Статус**: Черновик

---

## 1. Видение и позиционирование

### Миссия

Дать AI-агентам **безопасный, дешёвый и нативный** доступ к вебу через MCP — без облака, без утечек данных, без хрупких CSS-селекторов.

### Позиционирование

> **Kovax** — это browser runtime для AI-агентов. Не Chrome для людей, не Python-обёртка, а нативный MCP-сервер на Rust с жёсткой политикой безопасности из коробки.

### Целевая ниша

**Enterprise / Security-sensitive AI-агентные системы**, которым нужен:
- On-premise browser access (без облака)
- Policy enforcement (блокировка приватных сетей, file://, JS eval)
- Аудит действий агента
- Один бинарник для деплоя
- MCP-native интеграция (Cursor, Claude Desktop, Zed, кастомные агенты)

### Отличия от конкурентов

| | Kovax | Browser Use | OpenAI Operator | Firecrawl |
|---|---|---|---|---|
| **Ядро** | Rust, один .exe | Python, pip | Облако | Облако, API |
| **MCP** | Нативный | Через обёртку | Нет | Нет |
| **Policy** | Богатая (allow_hosts, private net, JS eval gate) | Минимальная | Базовая | URL filters |
| **Деплой** | Копировал .exe | pip + зависимости | SaaS | SaaS |
| **Безопасность** | On-premise, audit | On-premise | Cloud | Cloud |
| **Наблюдения** | a11y + markdown (дёшево) | Скриншоты + a11y | Скриншоты | HTML → markdown |

---

## 2. Текущее состояние проекта

### Готово ✅

| Компонент | Статус | Файлы |
|-----------|--------|-------|
| MCP stdio server (rmcp 3.13) | ✅ | `src/mcp/server.rs` |
| PolicyGuard (URL, private net, scheme) | ✅ | `src/policy/mod.rs` |
| SessionStore (мульти-сессии) | ✅ | `src/session/mod.rs` |
| StubBackend (dev / tests) | ✅ | `src/browser/stub.rs` |
| CdpBackend (real Chromium) | ✅ | `src/browser/cdp.rs` |
| MCP tools (goto, snapshot, markdown, click, fill, tabs, status) | ✅ | `src/mcp/server.rs` |
| Конфигурация (default.toml) | ✅ | `config/default.toml` |
| Документация (README, architecture) | ✅ | `README.md`, `docs/` |
| Unit tests (policy) | ✅ | 4 теста в `src/policy/mod.rs` |

### Не сделано ❌

| Компонент | Приоритет | Оценка |
|-----------|-----------|--------|
| Скриншоты | P0 | 2 дня |
| HTTP transport (Streamable HTTP) | P0 | 3 дня |
| Интеграционные тесты с Chrome | P0 | 3 дня |
| Docker образ | P0 | 1 день |
| Загрузка конфига из TOML | P1 | 2 дня |
| Lightpanda backend | P1 | 5 дней |
| Python SDK | P1 | 5 дней |
| Content blocking | P2 | 3 дня |
| Cookie / session persistence | P2 | 3 дня |
| Proxy support | P2 | 2 дня |
| Web UI для отладки | P3 | 10 дней |
| Servo embed | P4 | 15+ дней |

### Реализовано в v0.5.0 ✅

| Компонент | Статус |
|-----------|--------|
| Firefox backend (WebDriver BiDi) | ✅ |

---

## 3. Фазы выхода на рынок

### Фаза 0: Стабилизация (Недели 1–2)

**Цель**: Привести проект к состоянию "можно показать".

#### Задачи

| # | Задача | Файлы | Оценка |
|---|--------|-------|--------|
| 0.1 | Интеграционные тесты CDP backend | `tests/cdp_integration.rs` | 3 дня |
| 0.2 | Скриншоты (`page.screenshot()`) | `src/browser/cdp.rs`, `src/mcp/server.rs` | 2 дня |
| 0.3 | Загрузка `config/default.toml` при старте | `src/main.rs`, новый `src/config.rs` | 2 дня |
| 0.4 | Обработка ошибок Chrome (crash, timeout) | `src/browser/cdp.rs` | 1 день |
| 0.5 | CI: GitHub Actions (build + test + lint) | `.github/workflows/ci.yml` | 1 день |
| 0.6 | CHANGELOG.md | `CHANGELOG.md` | 0.5 дня |

#### Критерии выхода

- [ ] `cargo test` проходит все тесты (unit + integration)
- [ ] `KOVAX_BACKEND=cdp` работает с реальным Chrome на Windows/Linux/macOS
- [ ] `snapshot` возвращает корректный a11y tree с реальными страницами
- [ ] `click` / `fill` работают на реальных формах
- [ ] CI зелёный на всех платформах

#### Детали задач

**0.1 Интеграционные тесты CDP**

```rust
// tests/cdp_integration.rs
#[tokio::test]
async fn test_navigate_and_snapshot() {
    let backend = CdpBackend::new(CdpConfig::default()).await.unwrap();
    let tab = backend.create_tab(None).await.unwrap();
    let result = backend.navigate(&tab.id, "https://example.com").await.unwrap();
    assert_eq!(result.status, 200);
    
    let snap = backend.snapshot(&tab.id).await.unwrap();
    assert!(!snap.tree.children.is_empty());
}

#[tokio::test]
async fn test_fill_and_click() {
    // ... тест на реальной форме
}
```

**0.2 Скриншоты**

Добавить в `BrowserBackend` trait:
```rust
async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>>;
```

В CDP backend:
```rust
async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>> {
    let page = self.get_page(tab_id).await?;
    page.screenshot(ScreenshotParams::builder().build()).await
        .map_err(|e| KovaxError::Backend(e.to_string()))
}
```

Новая MCP tool: `screenshot` → возвращает base64 PNG.

**0.3 Загрузка конфига**

```rust
// src/config.rs
#[derive(Deserialize)]
pub struct AppConfig {
    pub policy: PolicyConfig,
    pub backend: BackendSection,
    pub observation: ObservationConfig,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        // 1. Try config/default.toml
        // 2. Try KOVAX_CONFIG env var
        // 3. Fall back to defaults
    }
}
```

**0.5 CI**

```yaml
# .github/workflows/ci.yml
name: CI
on: [push, pull_request]
jobs:
  check:
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo check
      - run: cargo test
      - run: cargo clippy -- -D warnings
```

---

### Фаза 1: MVP для ранние пользователей (Недели 3–6)

**Цель**: Запустить v0.2.0, привлечь первых пользователей.

#### Задачи

| # | Задача | Оценка |
|---|--------|--------|
| 1.1 | Streamable HTTP transport | 3 дня |
| 1.2 | Docker образ (multi-stage, Alpine) | 1 день |
| 1.3 | Lightpanda backend (альфа) | 5 дней |
| 1.4 | Python SDK (обёртка над MCP) | 5 дней |
| 1.5 | Документация: Quick Start, Deployment Guide | 2 дня |
| 1.6 | Landing page (GitHub Pages) | 2 дня |
| 1.7 | Publish на crates.io | 1 день |
| 1.8 | Pre-built binaries (GitHub Releases) | 1 день |

#### Критерии выхода

- [ ] Kovax работает как Docker контейнер
- [ ] HTTP transport позволяет подключаться удалённо
- [ ] Python SDK позволяет писать агентов на Python
- [ ] `cargo install kovax-mcp` работает
- [ ] Пресеты для Cursor, Claude Desktop, Zed
- [ ] 10+ звёзд на GitHub (ранние users)

#### Детали задач

**1.1 Streamable HTTP transport**

rmcp поддерживает Streamable HTTP. Нужно:

```rust
// src/main.rs
let transport = match std::env::var("KOVAX_TRANSPORT") {
    Ok(t) if t == "http" => {
        let port: u16 = std::env::var("KOVAX_PORT")
            .ok().and_then(|p| p.parse().ok()).unwrap_or(3000);
        Box::new(StreamableHttpServerConfig::new(port))
    }
    _ => Box::new(StdioServerTransport::new()),
};
```

**1.2 Docker образ**

```dockerfile
# Dockerfile
FROM rust:1.85-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y chromium && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/kovax-mcp /usr/local/bin/
ENV KOVAX_BACKEND=cdp
ENTRYPOINT ["kovax-mcp"]
```

**1.3 Lightpanda backend**

Lightpanda — лёгкий headless браузер (~10MB vs ~300MB Chrome). Поддержка через тот же CDP protocol:

```rust
// src/browser/lightpanda.rs
pub struct LightpandaBackend {
    // Тот же CDP, но к лёгкому браузеру
    config: LightpandaConfig,
}
```

**1.4 Python SDK**

```python
# kovax_sdk/client.py
class KovaxClient:
    def __init__(self, binary_path: str = "kovax-mcp"):
        self._process = subprocess.Popen(
            [binary_path],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
    
    async def goto(self, url: str, session_id: str = None):
        return await self._call("goto", {"url": url, "session_id": session_id})
    
    async def snapshot(self, session_id: str = None):
        return await self._call("snapshot", {"session_id": session_id})
```

Использовать `mcp` Python SDK для transport.

**1.8 Pre-built binaries**

GitHub Actions matrix build:
- `kovax-mcp-linux-x86_64` 
- `kovax-mcp-windows-x86_64.exe`
- `kovax-mcp-macos-aarch64`
- `kovax-mcp-macos-x86_64`

---

### Фаза 2: Enterprise-ready (Недели 7–12)

**Цель**: Привлечь enterprise пользователей, определить монетизацию.

#### Задачи

| # | Задача | Оценка |
|---|--------|--------|
| 2.1 | Audit log (каждое действие → JSON lines) | 3 дня |
| 2.2 | Content blocking (реклама, трекеры) | 3 дня |
| 2.3 | Cookie / session persistence | 3 дня |
| 2.4 | Proxy support (HTTP, SOCKS5) | 2 дня |
| 2.5 | Rate limiting per session | 2 дня |
| 2.6 | RBAC (role-based access control) | 5 дней |
| 2.7 | Kubernetes Helm chart | 3 дня |
| 2.8 | Security audit (внешний) | 5 дней |
| 2.9 | Benchmark suite (latency, memory, throughput) | 3 дня |

#### Критерии выхода

- [ ] Audit log покрывает все действия
- [ ] Content blocking работает (AdBlock list)
- [ ] Proxy + cookie persistence работают вместе
- [ ] Kubernetes chart деплоится в GKE/EKS
- [ ] Benchmark: <100ms snapshot, <50MB RAM на сессию
- [ ] 3+ enterprise pilota

#### Детали задач

**2.1 Audit log**

```rust
// src/audit.rs
pub struct AuditLog {
    writer: Mutex<std::fs::File>,
}

impl AuditLog {
    pub fn log(&self, event: AuditEvent) {
        let line = serde_json::to_string(&event).unwrap();
        // write to file
    }
}

#[derive(Serialize)]
pub struct AuditEvent {
    pub timestamp: String,
    pub session_id: String,
    pub action: String,  // "navigate", "click", "fill", "snapshot"
    pub target: String,  // URL, ref_id
    pub policy_decision: String,  // "allow", "deny"
    pub duration_ms: u64,
}
```

**2.2 Content blocking**

Использовать CDP `Fetch` domain для блокировки:
- Рекламных доменов
- Трекеров
- Скриптов (по policy)

```rust
// В PolicyGuard добавить:
pub fn should_block_request(&self, url: &str) -> bool {
    // Check against blocklist
    // Check content-type rules
}
```

**2.5 Rate limiting**

```rust
pub struct RateLimiter {
    limits: HashMap<String, TokenBucket>,
}

impl RateLimiter {
    pub fn check(&mut self, session_id: &str) -> Result<()> {
        // Token bucket per session
        // Max N navigations per minute
        // Max M snapshots per minute
    }
}
```

---

### Фаза 3: Масштабирование (Недели 13–24)

**Цель**: Стать стандартным browser runtime для MCP экосистемы.

#### Задачи

| # | Задача | Оценка |
|---|--------|--------|
| 3.1 | Firefox backend (WebDriver BiDi) | 7 дней |
| 3.2 | Form detection / auto-fill | 5 дней |
| 3.3 | Network summary tool | 3 дня |
| 3.4 | JavaScript SDK (npm) | 5 дней |
| 3.5 | TypeScript type definitions | 2 дня |
| 3.6 | Plugin system (кастомные extractors) | 10 дней |
| 3.7 | Servo embed (эксперимент) | 15 дней |
| 3.8 | Community: Discord, examples repo | 3 дня |
| 3.9 | Conference talk / blog posts | 5 дней |

#### Критерии выхода

- [ ] 100+ звёзд на GitHub
- [ ] 3+ backend options (stub, CDP, Lightpanda)
- [ ] SDK на Rust, Python, TypeScript
- [ ] Plugin API стабилен
- [ ] 10+ community contributors

---

## 4. Монетизация

### Модель: Open-core + Enterprise

| Tier | Цена | Что включено |
|------|------|-------------|
| **Community** | Free (MIT) | Core: MCP server, stub + CDP backend, policy, sessions |
| **Pro** | $29/mo per seat | Audit log, content blocking, rate limiting, priority support |
| **Enterprise** | Custom | RBAC, SSO, Kubernetes chart, SLA, security audit report |

### Что в open-source (всегда бесплатно)

- MCP server (stdio + HTTP)
- Stub + CDP backend
- PolicyGuard (basic)
- Session management
- Все MCP tools (goto, snapshot, markdown, click, fill, tabs, status)
- Docker образ
- Документация

### Что в платном tier

- Audit log (structured JSON)
- Content blocking (AdBlock lists)
- Rate limiting
- Cookie persistence
- Proxy support
- RBAC / SSO
- Kubernetes Helm chart
- Priority support
- Security audit

### Альтернативные модели (отклонены)

| Модель | Почему нет |
|--------|-----------|
| SaaS | Конкуренция с Browserbase, дорого, противоречит on-premise ценностям |
| Usage-based | Сложно мерить, unpredictable для пользователей |
| Dual license (AGPL) | Отпугивает enterprise, сложно управлять |

---

## 5. Маркетинг

### Каналы

| Канал | Аудитория | Действие |
|-------|-----------|----------|
| **GitHub** | Developers | Open-source, good first issues, Discussions |
| **MCP ecosystem** | AI agent builders | Listing на mcp.so, Smithery, PulseMCP |
| **Hacker News** | Tech-savvy | Launch post (Show HN) |
| **Reddit** | r/MachineLearning, r/LocalLLaMA | Demo + discussion |
| **Twitter/X** | AI community | Thread с демо |
| **Discord** | Community | Сервер для поддержки |
| **Conferences** | Enterprise | MCP / AI agent meetup talks |

### Контент-план

| Неделя | Контент |
|--------|---------|
| 1-2 | Blog: "Почему Rust + MCP для browser automation" |
| 3-4 | Demo video: Kovax в Cursor |
| 5-6 | Blog: "Policy-first browser access для AI агентов" |
| 7-8 | Show HN launch |
| 9-10 | Tutorial: "Стройте browser агентов за 10 минут" |
| 11-12 | Case study: enterprise piloto |

### Позиционные сообщения

**Для developers:**
> "Один бинарник. Ноль зависимостей. MCP из коробки. Ваш агент получает доступ к вебу за 30 секунд."

**Для enterprise:**
> "AI-агенты не должны иметь доступ к вашей приватной сети. Kovax блокирует это по умолчанию."

**Для MCP экосистемы:**
> "Нативный MCP browser server. Не обёртка над Python. Не облако. Rust."

---

## 6. Метрики успеха

### Фаза 0 (Недели 1–2)

| Метрика | Цель |
|---------|------|
| Unit tests | 15+ |
| Integration tests | 5+ |
| CI platforms | 3 (Linux, Windows, macOS) |
| `cargo test` pass rate | 100% |

### Фаза 1 (Недели 3–6)

| Метрика | Цель |
|---------|------|
| GitHub stars | 50+ |
| GitHub forks | 10+ |
| Downloads (crates.io) | 200+ |
| Docker pulls | 100+ |
| Активные users (issues/discussions) | 5+ |

### Фаза 2 (Недели 7–12)

| Метрика | Цель |
|---------|------|
| GitHub stars | 200+ |
| Enterprise pilota | 3+ |
| Revenue | $1,000+ MRR |
| Contributors | 5+ |
| SDK languages | 2 (Rust, Python) |

### Фаза 3 (Недели 13–24)

| Метрика | Цель |
|---------|------|
| GitHub stars | 500+ |
| Monthly active users | 100+ |
| Revenue | $5,000+ MRR |
| Contributors | 15+ |
| Backends | 3+ (CDP, Lightpanda, Firefox) |
| SDK languages | 3 (Rust, Python, TypeScript) |

---

## 7. Риски и митигция

| # | Риск | Вероятность | Влияние | Митигция |
|---|------|-------------|---------|----------|
| R1 | MCP не станет мейнстримом | 30% | Критическое | Добавить HTTP transport, SDK для прямых вызовов |
| R2 | Browser Use добавит MCP + policy | 40% | Высокое | Ускориться, сделать policy layer лучшим на рынке |
| R3 | Chrome-only ограничение | 60% | Среднее | Lightpanda (Фаза 1), Firefox (Фаза 3) |
| R4 | Rust barrier от комьюнити | 70% | Среднее | Python SDK, TypeScript SDK, документация |
| R5 | chromiumoxide unmaintained | 20% | Высокое | Fallback на прямой CDP WebSocket |
| R6 | Конкуренция ценой (бесплатные альтернативы) | 50% | Среднее | Enterprise features (audit, RBAC, SLA) |
| R7 | Безопасность (уязвимость в Kovax) | 15% | Критическое | Security audit, fuzzing, minimal deps |

### Стратегия митигция R2 (Browser Use добавит MCP)

1. **Скорость**: Выйти на рынок за 6 недель, не за 6 месяцев
2. **Focus**: Policy layer как ключевое отличие — Browser Use не приоритизирует это
3. **Rust advantage**: Один бинарник vs Python + зависимости — реальное преимущество для enterprise
4. **Не гнаться**: Лучше сделать 5 фич отлично, чем 20 посредственно

---

## 8. Технический долг и ограничения

### Текущий технический долг

| Проблема | Файл | Критичность | Когда чинить |
|----------|------|-------------|-------------|
| CDP click/fill через JS injection (не через CDP Input domain) | `src/browser/cdp.rs` | Средняя | Фаза 1 |
| Нет graceful shutdown Chrome | `src/browser/cdp.rs` | Средняя | Фаза 0 |
| `list_tabs()` не возвращает реальный active tab | `src/browser/cdp.rs` | Низкая | Фаза 1 |
| Нет timeout на navigation | `src/browser/cdp.rs` | Средняя | Фаза 0 |
| Stub backend не потокобезопасен для concurrent access | `src/browser/stub.rs` | Низкая | Фаза 1 |
| Конфиг не загружается из TOML | `src/main.rs` | Высокая | Фаза 0 |

### Ограничения v0.2

- Только Chromium (нет Firefox/Safari)
- Нет vision/screenshot analysis (только capture)
- Нет form auto-detection
- Ref система упрощена (index-based, не DOM-based)
- Один Chrome process на сервер (нет pool)

---

## 9. Roadmap (сводка)

```
Фаза 0: Стабилизация          ██░░░░░░░░░░░░░░░░░░░░  Недели 1–2
  ├── Интеграционные тесты
  ├── Скриншоты
  ├── Конфиг из TOML
  └── CI

Фаза 1: MVP                   ░░████░░░░░░░░░░░░░░░░  Недели 3–6
  ├── HTTP transport
  ├── Docker
  ├── Lightpanda
  ├── Python SDK
  └── Публикация (crates.io, releases)

Фаза 2: Enterprise            ░░░░░░░░████░░░░░░░░░░  Недели 7–12
  ├── Audit log
  ├── Content blocking
  ├── Proxy + cookies
  ├── RBAC
  ├── Kubernetes
  └── Монетизация

Фаза 3: Масштабирование       ░░░░░░░░░░░░░░████░░░░  Недели 13–24
  ├── Firefox backend
  ├── Plugin system
  ├── JS/TS SDK
  ├── Community
  └── Servo experiment
```

---

## 10. Ближайшие шаги (на эта неделю)

### Неделя 1

- [ ] **Пн–Вт**: Интеграционные тесты CDP backend (`tests/cdp_integration.rs`)
- [ ] **Ср–Ч**: Скриншоты (add to `BrowserBackend` trait + CDP impl + MCP tool)
- [ ] **Пт**: Загрузка конфига из `config/default.toml`

### Неделя 2

- [ ] **Пн–Вт**: GitHub Actions CI (build + test + clippy на 3 OS)
- [ ] **Ср**: Обработка ошибок Chrome (timeout, crash recovery)
- [ ] **Чт**: CHANGELOG.md, обновить README
- [ ] **Пт**: Code review, cleanup, tag v0.2.0-alpha.1

---

## Приложение A: Конкурентный ландшафт

### Прямые конкуренты

| Продукт | Сильные стороны | Слабые стороны | Наша реакция |
|---------|----------------|----------------|-------------|
| Browser Use | Экосистема, звёзды, Python | Python deps, нет policy, нет MCP native | Policy + Rust + MCP native |
| Vercel agent-browser | Rust, CLI | Нет MCP, нет policy, нет sessions | MCP + policy + sessions |
| Playwright MCP | Официальный от Microsoft | Heavy, нет policy, Python/Node | Lightweight + policy |

### Косвенные конкуренты

| Продукт | Угроза | Наша реакция |
|---------|--------|-------------|
| Anthropic Computer Use | Встроен в Claude | Мы — для кастомных агентов, не только Claude |
| OpenAI Operator | Облачный, vision | Мы — on-premise, security |
| Firecrawl | API, простой | Мы — interactive (click/fill), не только scraping |

### Наш ров (moat)

1. **Policy layer** — никто в MCP browser space не делает так глубоко
2. **Rust binary** — один .exe, нет зависимостей
3. **MCP native** — не обёртка, а нативная реализация
4. **On-premise first** — enterprise-ready с первого дня

---

## Приложение B: Технические зависимости

| Crate | Версия | Назначение | Риск |
|-------|--------|-----------|------|
| `rmcp` | 3.13 | MCP server framework | Низкий — активный проект |
| `chromiumoxide` | 0.9 | CDP client | Средний — проверить maintenance |
| `tokio` | 1 | Async runtime | Низкий — стандарт де-факто |
| `serde` | 1 | Serialization | Низкий |
| `uuid` | 1 | ID generation | Низкий |
| `url` | 2 | URL parsing | Низкий |
| `tracing` | 0.1 | Logging | Низкий |

### Митигция для chromiumoxide

Если `chromiumoxide` перестанет поддерживаться:
1. Fork и maintain internally
2. Переход на прямой CDP WebSocket (tungstenite + serde)
3. Альтернатива: `headless_chrome` crate

---

## Приложение C: Структура репозитория (целевая)

```
kovax-mcp/
├── src/
│   ├── main.rs              # Entry point
│   ├── lib.rs               # Public API
│   ├── config.rs            # Config loading (NEW)
│   ├── error.rs             # Error types
│   ├── audit.rs             # Audit logging (Phase 2)
│   ├── browser/
│   │   ├── mod.rs           # BrowserBackend trait
│   │   ├── stub.rs          # Stub backend
│   │   ├── cdp.rs           # CDP backend
│   │   └── lightpanda.rs    # Lightpanda backend (Phase 1)
│   ├── mcp/
│   │   ├── mod.rs
│   │   └── server.rs        # MCP tools
│   ├── policy/
│   │   ├── mod.rs           # PolicyGuard
│   │   └── content_block.rs # Content blocking (Phase 2)
│   └── session/
│       └── mod.rs           # SessionStore
├── tests/
│   ├── policy_test.rs       # Policy unit tests
│   ├── cdp_integration.rs   # CDP integration tests (NEW)
│   └── session_test.rs      # Session tests (NEW)
├── sdk/
│   ├── python/              # Python SDK (Phase 1)
│   └── typescript/          # TS SDK (Phase 3)
├── deploy/
│   ├── Dockerfile           # Docker image (Phase 1)
│   ├── docker-compose.yml   # Compose (Phase 1)
│   └── helm/                # Helm chart (Phase 2)
├── config/
│   └── default.toml
├── docs/
│   ├── architecture.md
│   ├── cdp-implementation.md
│   ├── deployment.md        # (NEW)
│   ├── security.md          # (NEW)
│   └── plan/
│       └── market-entry.md  # Этот документ
├── .github/
│   └── workflows/
│       ├── ci.yml           # (NEW)
│       └── release.yml      # (NEW)
├── Cargo.toml
├── rust-toolchain.toml
├── CHANGELOG.md             # (NEW)
├── LICENSE
└── README.md
```

---

*Документ обновлять по мере продвижения по фазам.*