# Plan — UC-009 Przeniesienie kolekcji

[Specyfikacja](spec.md) · [Synchronizacja z kontem](../../../../adr/0003-synchronizacja.md)

- [ ] Udostępnić operację w drzewie biblioteki.
- [ ] Powiązać zapis zmiany z eksportem na konto.
- [ ] KA-01 — Przenieść gałąź z publikacją i podkolekcją pod innego rodzica. Porównać ścieżki i zawartość w obu bibliotekach. Spróbować przenieść gałąź do własnej podkolekcji i sprawdzić zachowanie drzewa.

Wyniki prób zapisano poniżej.

## Weryfikacja implementacji

Test `collections::tests::move_preserves_membership_and_rejects_cycles` przenosi kolekcję z przypisaniami i odrzuca cykl. Uruchomienie z katalogu projektu Cargo: `cargo test collections::tests::move_preserves_membership_and_rejects_cycles`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
