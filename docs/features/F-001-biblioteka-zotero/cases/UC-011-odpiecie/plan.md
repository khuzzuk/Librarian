# Plan — UC-011 Usunięcie przypisania do kolekcji

[Specyfikacja](spec.md) · [Synchronizacja](../../../../adr/0003-synchronizacja.md)

- [ ] Użytkownik wybiera dokument w kolekcji i usuwa jego przypisanie do tej kolekcji. Zapis uruchamia eksport.
- [ ] KA-01 — Dla pozycji należącej do A i B usunąć przypisanie do A i sprawdzić obecność w B. Usunąć przypisanie do B i odnaleźć tę samą pozycję w bibliotece. Porównać oba wyniki z kontem testowym.

Wyniki prób zapisano poniżej.

## Weryfikacja implementacji

Test `changes::tests::membership_is_idempotent_and_last_unlink_restores_unfiled` usuwa ostatnie przypisanie, zachowując publikację w bibliotece. Uruchomienie z katalogu projektu Cargo: `cargo test changes::tests::membership_is_idempotent_and_last_unlink_restores_unfiled`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
