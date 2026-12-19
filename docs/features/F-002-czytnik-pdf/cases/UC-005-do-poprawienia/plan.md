# UC-005 — Plan widoku „Do poprawienia”

[Specyfikacja](spec.md) · [Numer katalogowy](../../../../adr/0007-numer-katalogowy.md)

- [x] Udostępnić zbiorczą listę na podstawie wyników sprawdzania numerów w bibliotece.
- [ ] KA-01 — W różnych kolekcjach przygotować jeden błędny numer, parę z jednakowym numerem i jeden poprawny unikalny numer. Sprawdzić trzy wpisy oraz przyczyny.
- [ ] KA-02 — Poprawić błędny numer i rozwiązać konflikt, a następnie sprawdzić, że lista jest pusta.

- [ ] KA-03 — Zacząć z poprawnymi numerami, wprowadzić dwa błędy i poprawić je po kolei. Sprawdzić widoczność elementu przy zerze, jednym i dwóch problemach, a następnie jego zniknięcie po ostatniej poprawce.

- [ ] KA-04 — W bibliotece bez problemów dodać do katalogu głównego 0004.pdf, 0004a.pdf i katalog 0004. Po sprawdzeniu numerów odszukać wszystkie nazwy oraz akcję utworzenia opisu w „Do poprawienia”.

- [ ] KA-05 — Ze zgłoszenia otworzyć kolejno PDF, plik innego typu i katalog. Sprawdzić właściwy zasób i aplikację oraz obecność zgłoszenia po powrocie bez utworzenia opisu.

- [ ] KA-06 — Otworzyć odłożony konflikt z listy i sprawdzić obie wartości zmienionego pola przed podjęciem decyzji.

- [ ] KA-07 — Po pierwszym połączeniu biblioteki z kolizją numeru porównać obie pozycje w zgłoszeniu z przygotowanymi danymi lokalnymi i zdalnymi.

## Wynik sprawdzenia

KA-01–KA-04 — przeszły testy reguł numeracji i odświeżenia osieroconych materiałów w `materials::tests`. KA-06–KA-07 — testy modułów `sync` i `collision` przeszły dla lokalnej bazy z wersjami konfliktu. Sprawdzenie liczników i komunikatów w oknie oraz otwierania zewnętrznych aplikacji (KA-05) pozostaje do wspólnego odbioru.

Test `delete_trashes_only_the_card_and_restore_reopens_the_number_issue` przechodzi od dwóch zgłoszeń przez Delete na aktywnej karcie do pustej listy. Sprawdza zachowanie drugiej publikacji i pliku PDF, a po przywróceniu sprawdza ponowne zgłoszenie obu opisów. Test `delete_shortcut_leaves_text_fields_and_dialogs_alone` sprawdza zachowanie skrótu przy edycji tekstu i w otwartym oknie.

Test `delete_trashes_only_the_card_and_restore_reopens_the_number_issue` mierzy także położenie dwóch tytułów w tym samym wierszu widoku „Do poprawienia”.

- [x] KA-08 potwierdzono w cargo test (shared_number_is_pairwise_and_reversible). [Decyzja o wspólnym materiale](../../../../adr/0026-wspolny-material.md).

- [x] KA-09 — Test `shared_isbn_file_filters_only_matching_pairs` sprawdził oba widoki, trzy opisy, warianty ISBN-10 i ISBN-13, brak ISBN, zmianę numeru oraz odświeżenie po usunięciu pliku.

- [x] Test shared_isbn_file_filters_only_matching_pairs potwierdził odczyt z Dodatkowych, pierwszeństwo pola ISBN oraz pominięcie numeru z luźnej uwagi.

- [x] KA-10 — Test issue_row_shows_files_before_title_and_pages_last potwierdził kolejność w egui dla dwóch plików, stron z obu źródeł i pustych danych.

- KA-11 — Sprawdzić tę samą parę w obu widokach po dodaniu pliku i zmianie metadanych.
Odbiór: journal_volume_shares_a_file_in_both_reviews obejmuje oba widoki, różne zeszyty, brak pliku oraz zmianę tomu, czasopisma i typu. 78 testów przeszło, cargo fmt --check poprawny.

KA-12 — Sprawdzić istniejące powiązanie przy wczytaniu biblioteki, oba rodzaje tekstów, trzeci opis oraz odłączenie.
Odbiór KA-12 — linked_book_and_text_resolve_only_their_common_number sprawdził oba rodzaje powiązania, trzeciego właściciela numeru i odłączenie. 97 testów offline przeszło, formatowanie poprawne.

KA-13 — Sprawdzić zmianę listy zgłoszeń po przypisaniu drugiego tekstu i po usunięciu powiązania.

KA-14 — Przenieść wyszukiwanie z rozciąganych kolumn do wspólnego paska akcji.
Odbiór KA-13 — test linked_book_and_text_resolve_only_their_common_number objął rozdziały tej samej książki oraz odłączenie. KA-14 — sprawdzono kod paska. Formatowanie poprawne, 98 testów offline przeszło.

KA-15 — Sprawdzić nową książkę, powiązania i ponowną ocenę numeru.
Odbiór KA-15 — groups_documents_without_isbn_and_keeps_unchecked_records sprawdził wybór części grupy, nową książkę, późniejsze przypisanie do istniejącej książki i zniknięcie zgłoszeń. 102 testy offline przeszły.
