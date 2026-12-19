# UC-022 — Plan trwałego usunięcia

[Specyfikacja](spec.md) · [Reguły kosza](../../../../adr/0011-reguly-kosza.md)

- [ ] Powiązać trwałe usunięcie z eksportem, przeniesieniem plików i trwałą rezerwacją numeru. [ADR-0012](../../../../adr/0012-trwale-usuniecie.md)
- [ ] Udostępnić operację dla wybranego opisu w koszu.
- [ ] KA-01 — Na danych testowych usunąć jeden z dwóch opisów w koszu, ponownie otworzyć bibliotekę i sprawdzić, że tylko drugi opis jest dostępny do przywrócenia.

- [ ] KA-02 — Na koncie testowym usunąć opis z kosza w programie offline. Po przywróceniu sieci sprawdzić oba kosze. Powtórzyć po przerwaniu operacji między przeniesieniem plików a potwierdzeniem z Zotero.
- [ ] KA-03 — Zacząć z plikami 0042.pdf, 0042a.docx i 0043.pdf. Po usunięciu 0042 sprawdzić nazwy i zawartość obu plików w bin oraz 0043.pdf w katalogu głównym. Ponowić operację po częściowym przeniesieniu i sprawdzić kompletność plików.
- [ ] KA-04 — W bibliotece testowej usunąć trwale najwyższy numer 0042, przenieść jego pliki poza katalog testowy i uruchomić program ponownie. Sprawdzić, że przy wolnym 0043 program przydziela 0043.

- [ ] KA-05 — Usunąć opis z katalogiem 0042 zawierającym plik i zagnieżdżony folder z drugim plikiem. Porównać całe drzewo w bin/0042 z pierwotnym.
- [ ] KA-06 — Przygotować w bin pliki 0042.pdf i 0042 (2).pdf o różnej treści. Po przeniesieniu sprawdzić zawartość obu oraz 0042 (3).pdf. Powtórzenie przerwanej operacji zachowuje pojedynczy egzemplarz przenoszonego pliku.

- [ ] KA-07 — Przygotować źródłowy katalog 0042 i docelowe 0042 oraz 0042 (2) z różną zawartością. Sprawdzić całe przeniesione drzewo w 0042 (3) oraz zawartość dwóch wcześniejszych katalogów.

- [ ] KA-08 — Dla pojedynczej pozycji sprawdzić liczby w potwierdzeniu, anulować i porównać zawartość obu koszy oraz katalogów.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test file_view::tests::group_purge` sprawdza usuwanie z kosza, podsumowanie przed zmianą, zachowanie istniejącego pliku i wznowienie pojedynczej operacji po konflikcie ścieżek (część KA-01–KA-03, KA-06 i KA-08).

Pozostałe scenariusze obejmują rezerwację najwyższego numeru, drzewa katalogów, kolejne wolne nazwy, potwierdzenie pojedynczej pozycji na pulpicie i kontrolę obu koszy po synchronizacji.
