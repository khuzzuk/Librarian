# UC-013 — Plan wyboru kolumn

[ADR-0018 — ustawienia kolumn](../../../../adr/0018-ustawienia-kolumn.md)

- [x] KA-05 — W oknie Windows z 3019 opisami przewinięto tabelę, otwarto kartę publikacji i kliknięto „Rok”. Nagłówki pozostały widoczne, tabela zmieniła kolejność, a otwarcie karty zwęziło kolumny. Test `headings_stay_in_place_as_visible_rows_change` renderuje widok dla szerokości 340, 730 i 1100 punktów, przewija 200 pozycji i porównuje współrzędne każdego nagłówka przy zmienionym zestawie widocznych wierszy.

[Specyfikacja](spec.md) · [Tabela biblioteki](../UC-002-przegladanie/plan.md)

- [x] KA-06 — Test `every_schema_field_has_a_column_and_record_values_follow_the_editor` sprawdził komplet pól, wartość rozpoznaną w „Dodatkowych”, tłumacza, numer katalogowy i pusty ISBN. Test `header_menus_toggle_one_library_setting_across_restarts` przefiltrował menu po `bookTitle`, włączył tytuł książki i odczytał „Porządek zbiorów”. Po otwarciu bazy wybrana kolumna pozostała włączona. Dotychczasowe klucze SQLite zachowują znaczenie.

- [x] Zapisywać ustawienia w bazie biblioteki i sortować domyślnie według źródłowej daty dodania.
- [x] Przygotować domyślny układ i menu w nagłówkach tabeli.
- [x] KA-01 — W oknie Windows po otwarciu kopii biblioteki z 3019 pozycjami widoczne były cztery domyślne nagłówki w wymaganej kolejności.
- [x] KA-02 — Test interfejsu `header_menus_toggle_one_library_setting_across_restarts` otwiera menu „Tytuł”, włącza „Autor”, odczytuje „Ewa Maj” i wyłącza kolumnę z menu „Typ”.
- [x] KA-03 — W oknie Windows włączono „Autor” i otwarto kolekcję „Historia”. Przy przewijaniu nadal widoczne były nagłówek i nazwiska. Po restarcie sprawdzono zapis ustawienia w SQLite. Test interfejsu ponownie otwiera bazę i renderuje tabelę z nowym kontekstem egui. Potwierdza kolumnę i jej wartość.
- [x] KA-04 — Porównano daty w 3019 opisach z zapisanymi odpowiedziami Zotero (298 różnych dni, zero rozbieżności). W oknie sprawdzono kolejność malejącą i widoczny trójkąt przy dacie.

## Weryfikacja implementacji

Test `catalog::tests::headings_stay_in_place_as_visible_rows_change` mierzy położenie nagłówków podczas przewijania w egui. Uruchomienie z katalogu projektu Cargo: `cargo test catalog::tests::headings_stay_in_place_as_visible_rows_change`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

KA-07 — Zasymulować przeciągnięcie nagłówka, sprawdzić położenie po ponownym otwarciu biblioteki i uruchomić testy tabeli. [ADR-0049](../../../../adr/0049-kolejnosc-kolumn.md).
Test header_menus_toggle_one_library_setting_across_restarts przeciągnął Rok przed Tytuł i potwierdził kolejność nagłówków po otwarciu bazy. cargo fmt --check poprawne. Pełny przebieg: 159 zaliczonych, 10 pominiętych.
