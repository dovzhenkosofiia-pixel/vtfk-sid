# Звіт ЛР4 — Рівні 2 і 3

## Рівень 2 — залежність sha2
У `core/sidkit/Cargo.toml` додано залежність `sha2 = "0.11.3"`.

Функція `generate_key` використовує SHA-256:

```rust
fn generate_key(seed: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(seed.as_bytes());
    let result = hasher.finalize();
    result.iter().map(|b| format!("{:02x}", b)).collect()
}
```

SHA-256 детермінований (однаковий вхід → однаковий вихід) і односторонній (неможливо відновити вхід з хешу).

## Рівень 3 — trait DataSource і мок
Визначено трейт `DataSource` з методом `fetch(&self) -> String`. Реалізовано `FileSource` (читає файл) і `MockSource` у тестах.

### Мок-реалізація для тестів
Структура `MockSource` реалізує трейт `DataSource` і повертає фіксоване значення без звернення до мережі чи диска:

```rust
struct MockSource {
    value: String,
}

impl DataSource for MockSource {
    fn fetch(&self) -> String {
        self.value.clone()
    }
}
```

Тести покривають:
- успішний сценарій (`mock_source_success`) — мок повертає `"valid_seed"`;
- помилковий сценарій (`mock_source_empty`) — мок повертає порожній рядок, `generate_key` не панікує.

## Перевірки
`cargo test` — 6 passed; 0 failed.