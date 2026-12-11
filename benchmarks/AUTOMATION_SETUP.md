# Benchmark Automation — Final Setup

Полная настройка автоматического обновления benchmark-результатов во всех файлах проекта.

## Что обновляется автоматически

После каждого CI-прогона на push обновляются **4 файла**:

1. **`benchmarks/README.md`** — полная таблица результатов + методология
2. **`benchmarks/results.json`** — структурированные данные
3. **`README.md`** — секция "Token Efficiency" (краткая таблица)
4. **`docs-site/index.html`** — секция "⚡ Token Efficiency" на лендинге

## Как это работает

```
Push → CI check → CI benchmark job
                      ↓
              python benchmarks/update_readme.py
                      ↓
              Обновляет 4 файла
                      ↓
              git diff → есть изменения?
                      ↓
              git commit + push
```

## Структура файлов

```
.github/workflows/
└── ci.yml                 # CI job "benchmark" запускает update_readme.py

benchmarks/
├── README.md              # Полные результаты (обновляется CI)
├── results.json           # Данные (обновляется CI)
├── token_benchmark.py     # Основной benchmark
├── update_readme.py       # Скрипт обновления всех файлов
└── CI_SETUP.md            # Документация

README.md                  # Секция "Token Efficiency" (обновляется CI)
docs-site/index.html       # Секция на лендинге (обновляется CI)
```

## Маркеры для автообновления

### README.md
```markdown
<!-- BENCHMARK_RESULTS_START -->
*Auto-updated by CI*

| Format | Tokens | vs Kovax a11y |
|--------|-------:|--------------:|
| ...    | ...    | ...           |
<!-- BENCHMARK_RESULTS_END -->
```

### docs-site/index.html
```html
<!-- BENCHMARK_RESULTS_START -->
<div class="benchmark-table">
  <table>
    ...
  </table>
</div>
<p class="benchmark-note">Auto-updated by CI · ...</p>
<!-- BENCHMARK_RESULTS_END -->
```

### benchmarks/README.md
Обновляются три секции:
- `## Results` — таблица с токенами
- `### Key ratios` — соотношения
- `### Ref system efficiency` — экономия на refs

## Ручной запуск

```bash
# Обновить все файлы локально
python benchmarks/update_readme.py

# Только запустить benchmark (без обновления файлов)
python benchmarks/token_benchmark.py
```

## CI Workflow

Файл: `.github/workflows/ci.yml`

```yaml
benchmark:
  name: Token Efficiency Benchmark
  runs-on: ubuntu-latest
  needs: check
  permissions:
    contents: write
  steps:
    - uses: actions/checkout@v5
    - uses: actions/setup-python@v5
    - run: python benchmarks/update_readme.py
    - run: git diff --quiet ... # проверка изменений в 4 файлах
    - run: git commit && git push # коммит если есть изменения
```

**Особенности:**
- Запускается после успешных тестов (`needs: check`)
- Только на push (не на PR), чтобы не создаать коммиты в PR
- Использует `[skip ci]` в commit message
- Требует `permissions: contents: write`

## Проверка после первого запуска

1. Зайди в **Actions** → вкладка **"Token Efficiency Benchmark"**
2. Убедись, что job прошёл успешно
3. Проверь коммит: `chore: update benchmark results [skip ci]`
4. Открой файлы и убедись, что данные обновились:
   - `benchmarks/README.md` — свежая дата в секции Results
   - `README.md` — таблица в секции Token Efficiency
   - `docs-site/index.html` — таблица на лендинге
   - `benchmarks/results.json` — свежие данные

## Что показывается

### Краткая таблица (README + лендинг)
| Format | Tokens | vs Kovax a11y |
|--------|-------:|--------------:|
| Kovax a11y tree | 495 | 1.0x (baseline) |
| Kovax markdown | 138 | 0.3x |
| Raw HTML | 2,496 | 5.0x |
| Screenshot × 3 (workflow) | 6,000 | **12.1x** |

### Полная таблица (benchmarks/README.md)
Включает chars, tokens, все форматы, key ratios, ref system efficiency.

## Troubleshooting

**Файлы не обновляются:**
- Проверь логи CI job — может быть ошибка в `update_readme.py`
- Убедись, что маркеры `<!-- BENCHMARK_RESULTS_START -->` и `<!-- BENCHMARK_RESULTS_END -->` на месте
- Проверь, что это push event (не PR)

**Лендинг не обновляется:**
- Проверь, что в `docs-site/index.html` есть секция с маркерами
- Убедись, что CSS классы `.benchmark-table`, `.benchmark-section` определены

**Коммит не создаётся:**
- Проверь `git diff` локально — могут быть изменения
- Убедись, что workflow запускается на push в main/master
- Проверь permissions: `contents: write` в workflow