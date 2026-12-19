# UC-005 — Plan historii

[Specyfikacja](spec.md) · [ADR-0004](../../../../adr/0004-nowsza-wersja-opisu.md)

- [x] Uzgodniono limit pięciu poprzednich wersji oprócz bieżącej.
- [ ] Zachowywać wersje przy edycji i synchronizacji oraz ograniczać historię osobno dla każdej pozycji.
- [ ] KA-01 — Wprowadzić siedem kolejnych wersji jednej publikacji i jedną innej. Sprawdzić, że pierwsza ma bieżącą v7 i historię v2–v6, a druga ma bieżącą v1 i pustą historię.
- [ ] KA-02 — Po zastąpieniu lokalnego opisu nowszym z konta sprawdzić poprzedni tytuł i tagi w historii.

## Weryfikacja implementacji

Test `changes::tests::offline_edit_restores_full_history_and_queues_once` sprawdza limit pięciu poprzednich wersji po siedmiu zapisach. Uruchomienie z katalogu projektu Cargo: `cargo test changes::tests::offline_edit_restores_full_history_and_queues_once`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
