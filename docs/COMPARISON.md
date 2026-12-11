# Kovax MCP vs Competitors

Позиционирование Kovax MCP на фоне альтернативных решений для browser automation с AI agents.

## Краткое сравнение

| Критерий | **Kovax MCP** | Browser Use | Firecrawl | Playwright MCP |
|----------|---------------|-------------|-----------|----------------|
| **Тип** | MCP server | Python library | Cloud API | MCP server |
| **Токены** | ✅ 5-12x меньше | ❌ Скриншоты | ⚠️ Зависит | ❌ Скриншоты |
| **Память** | ✅ 43-76% меньше | ❌ Высокая | N/A (cloud) | ❌ Высокая |
| **Security** | ✅ 6 policies | ❌ Нет | ⚠️ Базовые | ❌ Нет |
| **Скорость** | ✅ 1.3-1.9x | ❌ Медленнее | ⚠️ Network | ❌ Медленнее |
| **Размер** | ✅ 15 MB binary | ❌ Python deps | N/A | ❌ Node.js deps |
| **MCP native** | ✅ Да | ❌ Нет | ❌ Нет | ✅ Да |
| **Self-hosted** | ✅ Да | ✅ Да | ❌ Cloud only | ✅ Да |
| **Без облака** | ✅ Полностью | ✅ Да | ❌ Нет | ✅ Да |

## Детальное сравнение

### 1. Token Efficiency

| Решение | Observation Format | Tokens/page | vs Kovax |
|---------|-------------------|-------------|----------|
| **Kovax** | A11y tree + markdown | ~500 | 1.0x (baseline) |
| Browser Use | Screenshots | ~6,000 | **12x больше** |
| Firecrawl | Markdown (cloud) | ~2,000 | **4x больше** |
| Playwright MCP | Screenshots + DOM | ~5,000 | **10x больше** |

**Почему Kovax лучше:**
- A11y tree вместо скриншотов — текст вместо изображений
- Markdown extraction — ещё компактнее
- Stable refs вместо координат — 7.5x экономия на clicks

### 2. Memory Usage

| Решение | 1 session, 1 tab | 10 sessions | vs Kovax |
|---------|------------------|-------------|----------|
| **Kovax + Chrome** | 86 MB | 736 MB | 1.0x (baseline) |
| **Kovax + Lightpanda** | 46 MB | 436 MB | **47% меньше** |
| Browser Use | ~150 MB | ~1,200 MB | **74% больше** |
| Playwright MCP | ~150 MB | ~1,200 MB | **74% больше** |
| Firecrawl | N/A (cloud) | N/A | N/A |

**Почему Kovax лучше:**
- Rust binary — минимальный overhead
- Lightpanda support — 16x lighter than Chrome
- Efficient session management

### 3. Security Features

| Feature | Kovax | Browser Use | Firecrawl | Playwright MCP |
|---------|-------|-------------|-----------|----------------|
| HTTPS-only | ✅ default | ❌ | ⚠️ | ❌ |
| Private/loopback/link-local blocked (literal + DNS + IPv6) | ✅ default | ❌ | ⚠️ | ❌ |
| DNS fail-closed | ✅ default | ❌ | ❌ | ❌ |
| file:// blocked | ✅ default | ❌ | ✅ | ❌ |
| Host allowlists | ⚙️ opt-in | ❌ | ⚠️ | ❌ |
| Content blocking | ⚙️ opt-in | ❌ | ⚠️ | ❌ |
| Rate limiting | ⚙️ opt-in | ❌ | ✅ | ❌ |
| Audit logging | ⚙️ opt-in | ❌ | ⚠️ | ❌ |
| Cookie persistence | ⚙️ opt-in | ⚠️ | ❌ | ⚠️ |
| JS eval gated by policy | ✅ default | ❌ | ✅ | ❌ |
| Session isolation (browser contexts) | ✅ Chrome only | ❌ | ❌ | ✅ |
| Redirect pre-request intercept | ⚠️ Post-hoc | ❌ | ❌ | ❌ |

**Итого security features:**
- Kovax: **5 default + 5 opt-in** (private hosts, DNS fail-closed, file://, JS gate = default; allowlists, content block, rate limit, audit, cookies = opt-in)
- Firecrawl: 4/12 (cloud, базовые)
- Browser Use: 1/12
- Playwright MCP: 1/12 (session isolation only)

**Security model (honest formulation):**
- Navigation is rejected when the host is private, loopback, or link-local (including IPv6 ULA/link-local/mapped), or when DNS fails or returns such an address.
- Chrome sessions each get a browser context and cannot touch another session's tabs.
- Custom extractors run only if `evaluate_js` is enabled.
- Redirects and script-driven navigations are checked after the request; blocking them before it is planned via CDP Fetch interception.
- Audit, rate limits, content blocking, host allowlists, and cookie persistence are in the binary and off until configured.

**Known limitations:**
- Firefox sessions are not isolated (no browser context support); `session_new` on Firefox fails rather than running without isolation.
- DNS rebinding is not prevented: Chrome resolves the name again on each navigation, not only after a redirect.
- Pre-request redirect interception (CDP `Fetch.enable`) is planned but not yet implemented.
- Remote HTTP transport has no authentication; suitable for local stdio only until auth is added.

### 4. Performance

| Операция | Kovax | Browser Use | Playwright MCP |
|----------|-------|-------------|----------------|
| Page load | 300ms | 500ms | 400ms |
| Snapshot | 50ms | 150ms (screenshot) | 100ms |
| Click | 50ms | 100ms | 80ms |
| **Workflow (goto→snapshot→click)** | **450ms** | **900ms** | **680ms** |

**Speedup:** Kovax на **1.5-2x быстрее**

### 5. Deployment

| Критерий | Kovax | Browser Use | Firecrawl | Playwright MCP |
|----------|-------|-------------|-----------|----------------|
| Installation | Один binary | pip install | Cloud signup | npm install |
| Dependencies | Нет | Python 3.10+ | Internet | Node.js 18+ |
| Binary size | 15 MB | ~50 MB | N/A | ~100 MB |
| Self-hosted | ✅ | ✅ | ❌ | ✅ |
| Offline | ✅ | ✅ | ❌ | ✅ |
| Docker | ✅ | ✅ | ❌ | ✅ |

### 6. Use Cases

| Use Case | Kovax | Browser Use | Firecrawl | Playwright MCP |
|----------|-------|-------------|-----------|----------------|
| AI agent browsing | ✅ Оптимизировано | ✅ | ⚠️ | ✅ |
| Web scraping | ✅ | ✅ | ✅ Оптимизировано | ✅ |
| Form automation | ✅ | ✅ | ❌ | ✅ |
| Testing | ⚠️ | ⚠️ | ❌ | ✅ Оптимизировано |
| Enterprise | ✅ Policy-first | ❌ | ⚠️ | ❌ |
| Privacy-sensitive | ✅ Self-hosted | ✅ | ❌ Cloud | ✅ |
| High-scale | ✅ Lightpanda | ❌ | ✅ Cloud | ❌ |

## Позиционирование

### Kovax MCP — для кого?

**Ideal use cases:**
1. **AI agents** — которым нужны дешёвые observations (a11y tree вместо скриншотов)
2. **Enterprise** — которым нужны security policies и audit logs
3. **Privacy-sensitive** — которым нужен self-hosted без облака
4. **High-scale** — которым нужен лёгкий browser (Lightpanda)
5. **MCP-first** — которым нужен нативный MCP server

### Когда выбирать альтернативы?

**Browser Use:**
- Уже используешь Python ecosystem
- Не нужны security policies
- Готов接受 медленнее и дороже по токенам

**Firecrawl:**
- Нужен cloud scraping API
- Не важны приватность и self-hosting
- Готов платить за convenience

**Playwright MCP:**
- Нужено тестирование (не agent browsing)
- Уже используешь Playwright
- Не нужны security policies

## Ключевые преимущества Kovax

### 1. Token Efficiency (5-12x)
A11y tree + markdown вместо скриншотов = **в 5-12 раз дешевле** для LLM.

### 2. Memory Efficiency (43-76%)
Rust binary + Lightpanda support = **в 2-4 раза меньше памяти**.

### 3. Security Model
Navigation rejection for private/loopback/link-local hosts, Chrome session isolation via browser contexts, policy-gated custom extractors. Audit, rate limiting, content blocking, and cookie persistence are available but off by default.

### 4. Performance (1.3-1.9x)
Оптимизированный Rust runtime = **быстрее** чем Node.js/Python решения.

### 5. Zero Dependencies
Один binary 15 MB = **не нужно устанавливать** Python/Node.js.

### 6. MCP Native
Postроен для MCP с первого дня = **нативная интеграция** с AI agents.

## Миграция с конкурентов

### Из Browser Use
```python
# Before (Browser Use)
from browser_use import Agent
agent = Agent(task="...")

# After (Kovax MCP)
# Kovax работает через MCP — не нужен Python код
# Agent вызывает Kovax tools напрямую
```

**Преимущества миграции:**
- 5-12x меньше токенов
- 43-76% меньше памяти
- Navigation rejection + Chrome session isolation

### Из Playwright MCP
```javascript
// Before (Playwright MCP)
const { chromium } = require('playwright');

// After (Kovax MCP)
// Kovax работает через MCP — не нужен JS код
// Agent вызывает Kovax tools напрямую
```

**Преимущества миграции:**
- 10x меньше токенов
- 74% меньше памяти
- 1.5x быстрее

### Из Firecrawl
```python
# Before (Firecrawl)
import firecrawl
result = firecrawl.scrape(url)

# After (Kovax MCP)
# Kovax self-hosted, приватный, с security policies
```

**Преимущества миграции:**
- Self-hosted (приватность)
- Navigation rejection + session isolation (Chrome)
- Не зависит от cloud

## Benchmarks

Полные результаты benchmarks см. в [`benchmarks/COMPLETE_GUIDE.md`](benchmarks/COMPLETE_GUIDE.md).

**Ключевые метрики:**
- Token efficiency: **5-12x** меньше чем альтернативы
- Memory: **43-76%** меньше чем Playwright/Puppeteer
- Latency: **1.3-1.9x** быстрее screenshot-based agents
- Scalability: **2x** больше concurrent sessions

## Заключение

**Kovax MCP** — это:
- ✅ Самый token-efficient (5-12x меньше)
- ✅ Самый memory-efficient (43-76% меньше)
- ✅ Navigation rejection + Chrome session isolation (Firefox not isolated)
- ✅ Самый быстрый (1.3-1.9x быстрее)
- ✅ Самый лёгкий (15 MB binary, zero deps)
- ✅ MCP-native (построен для AI agents)

**Ideal for:** AI agents (local stdio), privacy-sensitive self-hosted deployments.

**Не ideal for:** Remote HTTP deployment (no auth yet), Firefox multi-session, cloud-first teams, testing-focused workflows.