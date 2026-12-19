# UC-002 — Odnalezienie materiałów publikacji

[ADR-0019 — katalog materiałów](../../../../adr/0019-katalog-materialow.md)

[Specyfikacja](spec.md) · [ADR-0007](../../../../adr/0007-numer-katalogowy.md)

- [x] Odczytać pola z lokalnego opisu i dopasować pliki we wskazanym katalogu.
- [x] KA-01 — Użyć różnych numerów w obu polach. Sprawdzić pierwszeństwo numeru z archiwum, następnie opróżnić to pole i sprawdzić numer 0042 na początku abstraktu.
- [ ] KA-02 — Otworzyć po kolei trzy różne PDF-y o wspólnym numerze i porównać treść oraz ścieżki z oryginałami.

- [x] KA-01 — Przy pustym polu archiwum porównać abstrakty „0001 Opis” i „Nr 0001”. Tylko pierwszy wskazuje numer 0001.
- [x] KA-03 — Przygotować w katalogu głównym katalog 0001 oraz pliki 0001.pdf i 0001a.docx. Sprawdzić dopasowanie wszystkich trzech. Pliki 1.pdf, 0001 aneks.docx i plik 0001b.pdf w podkatalogu powinny pozostać poza listą.

- [ ] KA-04 — Wpisać 12 do pola archiwum przy abstrakcie zaczynającym się od 0042. Sprawdzić komunikat i brak dopasowania na podstawie 0042. Poprawić wartość na 0012 i ponownie sprawdzić wynik.
- [ ] KA-05 — Nadać dwóm publikacjom numer 0012, w tym jednej przez abstrakt. Sprawdzić oznaczenie obu. Po nadaniu unikalnego numeru sprawdzić ustąpienie konfliktu.

- [x] KA-06 — Po odświeżeniu dodać plik 0004.pdf bez opisu. Porównać listę zgłoszeń przed ponownym kliknięciem „Odśwież” i po nim.

## Wynik sprawdzenia

KA-01, KA-03 i KA-06 — `archive_takes_precedence_and_zero_is_reserved` i `flat_folder_and_manual_refresh` sprawdziły format numeru, dopasowanie plików i katalogów oraz wykrycie nowego pliku po odświeżeniu. KA-04 — test potwierdził błędny numer i pierwszeństwo archiwum. KA-02, KA-04 i KA-05 — otwarcie trzech plików i zmianę widocznych zgłoszeń po poprawkach sprawdzimy w scenariuszach powyżej.
