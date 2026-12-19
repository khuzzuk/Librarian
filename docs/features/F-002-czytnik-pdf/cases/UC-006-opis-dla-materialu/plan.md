# UC-006 — Plan tworzenia opisu ze zgłoszenia

[Specyfikacja](spec.md) · [Przydział numerów](../../../../adr/0009-przydzial-numerow.md)

- [x] Powiązać zgłoszenie z formularzem nowej publikacji i przekazać numer materiału.
- [ ] KA-01 — Mając już opis 0005, otworzyć zgłoszenie 0004.pdf. Sprawdzić numer 0004 przed zapisem i po eksporcie oraz wymagane pola typu i tytułu.
- [ ] KA-02 — Anulować pierwszą próbę, następnie zapisać opis dla 0004.pdf i 0004a.pdf. Sprawdzić oba zasoby przy jednej publikacji i usunięcie zgłoszenia.

- [ ] KA-03 — Utworzyć opis ze zgłoszenia, podając tylko typ i tytuł. Sprawdzić pustą listę przypisań i obecność publikacji w „bez kolekcji”.

## Wynik sprawdzenia

KA-01–KA-03 — formularz `Editor::begin_create` przyjmuje numer zgłoszenia, a `changes::create` sprawdza aktualny stan katalogu i zapisuje publikację. Odbiór całej ścieżki obejmuje anulowanie, wysyłkę, widok bez kolekcji i ponowne otwarcie obu materiałów według kroków powyżej.
