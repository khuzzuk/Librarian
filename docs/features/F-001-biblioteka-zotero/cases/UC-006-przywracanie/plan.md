# UC-006 — Plan przywracania

[Specyfikacja](spec.md) · [Synchronizacja](../../../../adr/0003-synchronizacja.md) · [Wersje opisu](../../../../adr/0004-nowsza-wersja-opisu.md)

- [ ] Udostępnić przywrócenie wybranej wersji z historii publikacji jako lokalnej edycji uruchamiającej eksport.
- [ ] KA-01 — Mając bieżącą v6, przywrócić v2. Porównać pola i tagi v7 z v2 oraz sprawdzić tożsamość publikacji.
- [ ] KA-02 — Sprawdzić, że po operacji historia zawiera v2–v6.
- [ ] KA-03 — Na koncie testowym odczytać tę samą pozycję i porównać jej treść z v7 po eksporcie.

Wyniki prób zapisano poniżej.

## Weryfikacja implementacji

Test `changes::tests::offline_edit_restores_full_history_and_queues_once` przywraca wcześniejsze pola i tagi, ponownie otwiera bibliotekę i sprawdza kolejkę eksportu. Uruchomienie z katalogu projektu Cargo: `cargo test changes::tests::offline_edit_restores_full_history_and_queues_once`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
