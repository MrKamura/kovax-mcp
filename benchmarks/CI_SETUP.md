# CI Benchmark Automation

Автоматическое обновление benchmark-результатов в README после каждого CI-прогона.

## Как это работает

1. **CI job `benchmark`** запускается после успешного прохождения основных тестов (`needs: check`)
2. Запускает `python benchmarks/update_readme.py`, который:
   - Выполняет `benchmarks/token_benchmark.py`
   - Генерирует таблицу с результатами
   - Обновляет секции `## Results`, `### Key ratios`, `### Ref system efficiency` в `benchmarks/README.md`
   - Экспортирует данные в `benchmarks/results.json`
3. Если файлы изменились и это push (не PR), коммитит изменения обратно в репозиторий

## Структура файлов

```
benchmarks/
├── README.md           # Обновляется автоматически с результатами
├── results.json        # Структурированные данные (обновляется автоматически)
├── token_benchmark.py  # Основной benchmark (запускаетсяupdate_readme.py)
└── update_readme.py    # Скрипт обновления README
```

## Ручной запуск

```bash
# Запустить benchmark и обновить README локально
python benchmarks/update_readme.py

# Только запустить benchmark (без обновления README)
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
    - run: git diff --quiet ... # проверка изменений
    - run: git commit && git push # коммит если есть изменения
```

**Особенности:**
- Запускается только на push (не на PR), чтобы не создаать лишние коммиты в PR
- Использует `[skip ci]` в commit message, чтобы не запускать CI повторно
- Требует `permissions: contents: write` для push

## Что обновляется в README

Автоматически обновляются три секции:

1. **## Results** — таблица с токенами и символами для каждого формата
2. **### Key ratios** — ключевые соотношения (5x vs HTML, 12x vs screenshots)
3. **### Ref system efficiency** — экономия на ref-системе

Остальная часть README (методология, объяснения) не меняется.

## Проверка

После первого CI-прогона на push:
1. Зайди в Actions → вкладка "Token Efficiency Benchmark"
2. Убедись, что job прошёл успешно
3. Проверь, что был создан коммит с сообщением "chore: update benchmark results [skip ci]"
4. Открой `benchmarks/README.md` — должна быть свежая дата в секции Results

## Troubleshooting

**Benchmark не запускается:**
- Проверь, что job `check` прошёл успешно (benchmark зависит от него)
- Убедись, что Python 3.11 доступен на runner

**README не обновляется:**
- Проверь логи job — может быть ошибка в `update_readme.py`
- Убедись, что есть `permissions: contents: write` в workflow
- Проверь, что это push event (не PR)

**Коммит не создаётся:**
- Убедись, что файлы действительно изменились (`git diff`)
- Проверь, что workflow запускается на push, а не на PR