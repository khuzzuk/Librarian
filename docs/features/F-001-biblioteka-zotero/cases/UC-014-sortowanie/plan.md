# Plan — UC-014 Sortowanie tabeli

[Specyfikacja](spec.md) · [Tabela biblioteki](../UC-002-przegladanie/plan.md)

- [ ] Powiązać cykl kliknięć z kolejnością wierszy, zachowując menu prawego przycisku.
- [ ] KA-01 — Przygotować trzy tytuły, których kolejność według dat różni się od obu porządków alfabetycznych. Kliknąć nagłówek tytułu trzy razy i porównać każdy wynik z oczekiwanym.

## Weryfikacja implementacji

Test `catalog::tests::headings_stay_in_place_as_visible_rows_change` sprawdza stałe nagłówki tabeli. Sekwencja trzech kliknięć jest osobną próbą w interfejsie. Uruchomienie z katalogu projektu Cargo: `cargo test catalog::tests::headings_stay_in_place_as_visible_rows_change`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
