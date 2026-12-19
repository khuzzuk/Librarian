# UC-020 — Przywrócenie z lokalnego kosza

[Specyfikacja](spec.md) · [Reguły kosza](../../../../adr/0011-reguly-kosza.md)

- [ ] Powiązać operację w koszu ze stanem eksportu tej publikacji.
- [ ] KA-01 — Przywrócić offline opis 0042. Po odzyskaniu połączenia sprawdzić w obu bibliotekach jedną aktywną pozycję z numerem 0042 i brak wpisu w obu koszach.

## Weryfikacja implementacji

Test `sync::tests::remote_removal_and_restore_preserve_history_and_respect_file_operations` sprawdza przywrócenie opisu także po usunięciu na serwerze. Uruchomienie z katalogu projektu Cargo: `cargo test sync::tests::remote_removal_and_restore_preserve_history_and_respect_file_operations`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
