# Plan — UC-008 Zmiana nazwy kolekcji

[Specyfikacja](spec.md) · [Synchronizacja z kontem](../../../../adr/0003-synchronizacja.md)

- [ ] Udostępnić operację w drzewie biblioteki.
- [ ] Powiązać zapis zmiany z eksportem na konto.
- [ ] KA-01 — Zmienić nazwę kolekcji zawierającej publikację i podkolekcję. Porównać obie ścieżki i zawartość na koncie testowym i w programie.

Wyniki prób zapisano poniżej.

## Weryfikacja implementacji

Test `collections::tests::move_preserves_membership_and_rejects_cycles` zmienia położenie i nazwę kolekcji oraz porównuje zachowane przypisania. Uruchomienie z katalogu projektu Cargo: `cargo test collections::tests::move_preserves_membership_and_rejects_cycles`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

Układ akcji sprawdzono w implementacji grupy przycisków i w pełnym zestawie testów. Wynik pomiaru wspólnego rozmiaru oraz zakres odbioru okna Windows opisuje [plan funkcji](../../plan.md).
