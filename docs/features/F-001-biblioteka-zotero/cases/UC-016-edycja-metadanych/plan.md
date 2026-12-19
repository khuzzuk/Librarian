# UC-016 — Plan edycji metadanych

[Specyfikacja](spec.md) · [Synchronizacja](../../../../adr/0003-synchronizacja.md)

- [ ] Odwzorować sposób rozpoczęcia, zatwierdzenia i anulowania edycji właściwy dla danego rodzaju pola w Zotero.
- [ ] KA-01 — Kliknąć tytuł i poprawić go w panelu. Następnie uzupełnić puste pole tej samej publikacji. Porównać przebieg obu edycji z Zotero.
- [ ] KA-02 — Po zapisie porównać opis bieżący, poprzedni opis w historii i dane na koncie testowym po eksporcie.

## Weryfikacja implementacji

Test `editor::tests::inspector_click_save_and_reload_updates_one_field` symuluje kliknięcie pola w egui, zapis i ponowne otwarcie SQLite. Uruchomienie z katalogu projektu Cargo: `cargo test editor::tests::inspector_click_save_and_reload_updates_one_field`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

- [x] KA-03, KA-04 — Test `inspector_click_save_and_reload_updates_one_field` przeszedł na tymczasowej bazie. Sprawdzono wpisywanie po kliknięciu, Tab, Enter, ostatnie pole, pusty tytuł oraz Shift+Enter i Esc w abstrakcie.

- [x] KA-05 sprawdzone przez `change_type_keeps_material_fields_and_creators` oraz `all_bibliographic_types_round_trip` w editor.rs.

- [x] KA-06 — Test editing_preserves_tag_type_and_distinct_creator_roles sprawdził rozdzielenie nazwy, zmianę roli i odczyt dwóch osób w pierwotnej kolejności po zapisie do SQLite.
KA-07 — Sprawdzić dokument z ISBN, zmianę typu, edycję i usunięcie pola, pozostawienie notatek oraz zapis i ponowne pobranie z symulatora. Decyzja w [ADR-0031](../../../../adr/0031-pola-dodatkowe.md).
KA-07 — all_bibliographic_types_round_trip_all_field_names sprawdził wszystkie pary typu i pola; edit_extra_as_fields_and_preserve_unmapped_lines edycję, usunięcie, zmianę typu i zachowanie notatek. unsupported_document_fields_round_trip_via_zotero_extra sprawdził rzeczywisty zapis HTTP i odczyt na symulatorze Zotero. 87 testów przeszło, cargo fmt --check i clippy poprawne.

KA-08 — Zaznaczyć dwa opisy o różnych wartościach pola, ustawić wartość pierwszego, sprawdzić liczbę 1, anulować i powtórzyć z zatwierdzeniem. Sprawdzić historię i wycofanie całej operacji po konflikcie.
Test batch_review_counts_changes_and_rolls_back_stale_edits sprawdził liczbę zmian, brak zapisu przed zatwierdzeniem, zapis pola oraz wycofanie po zmianie drugiego opisu. cargo fmt --check poprawne, 107 testów zaliczonych, 6 pominiętych. Scenariusz klikania w oknie pozostaje do odbioru.

- [x] KA-09 — Test series_suggestions_navigate_without_saving_until_confirmed wpisuje fragment w edytorze, wybiera obiema strzałkami, przyjmuje Enterem i zapisuje drugim Enterem. Formularz AI korzysta z tego samego pola w field_suggestions.rs. Osobny przebieg klawiaturowy w formularzu AI pozostaje niesprawdzony.

- [x] KA-10 — Test `batch_field_waits_for_a_second_enter` otwiera podsumowanie Enterem, sprawdza brak zapisu przy przytrzymaniu klawisza i odczytuje nowe wartości obu opisów po osobnym naciśnięciu Enter.

Układ akcji sprawdzono w implementacji grupy przycisków i w pełnym zestawie testów. Wynik pomiaru wspólnego rozmiaru oraz zakres odbioru okna Windows opisuje [plan funkcji](../../plan.md).

KA-11 — Sprawdzić wpisanie kolejnych liter w otwartym menu, brak dopasowań, wybór pola i ponowne otwarcie.

KA-11 potwierdzono testem interfejsu `inspector_click_save_and_reload_updates_one_field`. Po kliknięciu „Dodaj pole…” test wpisuje T, sprawdza początek każdej widocznej opcji, dopisuje xxx i sprawdza komunikat o braku wyników. Po zamknięciu i ponownym otwarciu sprawdza pusty wpis i wybiera pole do edycji. Pełny przebieg Cargo zakończył się wynikiem 156 zaliczonych i 9 pominiętych testów.

KA-12 — Sprawdzić adres dla podanego ISBN oraz pełny zestaw testów.
Test formatted_isbn_opens_the_worldcat_isbn_index potwierdził adres dla 9788382321005. cargo fmt --check zaliczono. Pełny zestaw testów Cargo: 157 zaliczonych, 9 pominiętych.

KA-13 — Sprawdzić mapowanie odpowiedzi WorldCat, zgodność ISBN i regresję importu. Zob. [ADR-0046](../../../../adr/0046-worldcat.md).
Test import_only_the_requested_book potwierdził mapowanie przykładowej odpowiedzi i odrzucenie innego ISBN oraz filmu. cargo fmt --check poprawne. 158 testów przeszło, 9 pominięto. Próba z produkcyjnym API wymaga WSKey instytucji.

KA-14 — Sprawdzić trafienie i brak trafienia przez publiczne API BN oraz regresję pobierania opisów. [ADR-0047](../../../../adr/0047-katalog-bn.md).
Test sieciowy bn_imports_control_edition zaliczony dla 9788365646156. BN zwróciła pustą listę dla 9788382321005. cargo fmt --check poprawne, 158 testów przeszło, 10 pominiętych w przebiegu domyślnym.

Sprawdzić wpisanie fragmentu miejsca i wybór miejscowości z klawiatury we wspólnym mechanizmie podpowiedzi.
Test place_suggestions_navigate_without_saving_until_confirmed potwierdził wybór Warszawy po wpisaniu wars i osobne zatwierdzenie. Edytor i formularz szkicu używają field_suggestions::edit. cargo fmt --check poprawne, 160 testów zaliczonych, 10 pominiętych.

Sprawdzić wybór wcześniej zapisanego wydawcy po wpisaniu fragmentu nazwy oraz osobne zatwierdzenie zmiany.
Test publisher_suggestions_navigate_without_saving_until_confirmed potwierdził dopasowanie fragmentu nazwy wydawcy, wybór i osobny zapis. Szkic korzysta z tego samego edytora podpowiedzi. cargo fmt --check poprawne, 161 testów zaliczonych, 10 pominiętych.

Sprawdzić wybór języka z biblioteki po wpisaniu fragmentu nazwy oraz osobne zatwierdzenie zmiany.
Test language_suggestions_navigate_without_saving_until_confirmed potwierdził dopasowanie fragmentu SKI, wybór języka strzałkami i osobny zapis. Formularz szkicu korzysta ze wspólnego pola podpowiedzi. cargo fmt --check poprawne, 162 testy zaliczone, 10 pominiętych.

Sprawdzić kolejność źródeł i wyszukiwanie WorldCat przez odsyłacz po usunięciu integracji OCLC. [ADR-0050](../../../../adr/0050-usuniecie-api-worldcat.md).

KA-15 — Sprawdzić położenie obu przycisków i URL po kliknięciu.
Test isbn_catalogues_start_with_bn potwierdził cztery źródła importu. Test isbn_buttons_open_worldcat_to_the_right_of_bn sprawdził wspólny wiersz, kolejność i adres wyszukiwania po kliknięciu. cargo fmt --check poprawne, 162 testy zaliczone, 10 pominiętych.

- [x] KA-16 — Zaimplementowano w `editor.rs` automatyczny podział jednopólkowego twórcy na ostatni człon (`lastName`) i pozostałe człony (`firstName`) oraz przycisk z ikonką zamiany między polami `Imiona` i `Nazwisko` (układ szeroki i wąski, nazwa dostępności `Zamień podział imion i nazwiska`, polska podpowiedź) odwracający podział (pierwszy człon jako `lastName`, reszta jako `firstName`, z powrotem przy kolejnym kliknięciu). Testy `editor::tests::split_and_swap_creator_name_handles_all_token_counts` oraz `editor::tests::creator_editor_split_and_swap_button_works_in_wide_and_narrow_layouts` potwierdziły podział dla 0, 1, 2, 3 i 4 członów, wyrównanie w układzie szerokim i wąskim, etykietę dostępności oraz wielokrotne odwracanie podziału. Zweryfikowano `cargo fmt --check`, pełny zestaw `cargo test --locked -- --test-threads=3` z `ExifTool` w `PATH` (186 zaliczonych, 0 błędów, 10 pominiętych) oraz `cargo build --release --locked` (SHA-256 wydania `target/release/librarian-szkic.exe`: `7B5D93232C734574E6CDEBFA3482954EAB404EB50C45508BBCC430531ADAC3EA`). Wdrożono wspólnie w końcowym wydaniu `release` (`KA-18`) do `A:\2\Librarian\Librarian.exe` ze zgodną sumą SHA-256 `D71DAF2F23E50D32C0E88B712FFEC0E26D22A97B05671B42BDCC26B69B8483D3`.

- [x] KA-17 — Dodano w `editor.rs` obsługę strzałek góra/dół (z przewijaniem podświetlonego wiersza i resetowaniem podświetlenia po zmianie prefiksu) oraz zatwierdzania Enterem w menu „Dodaj pole…” z zamknięciem listy i natychmiastowym przejściem do edycji wybranego pola z fokusem gotowym do wpisywania. Test `editor::tests::add_field_menu_navigates_with_arrows_and_starts_editing_on_enter` sprawdził filtrowanie, nawigację strzałkami góra/dół, brak reakcji dla pustej listy, zatwierdzenie Enterem (zarówno po nawigacji strzałkami, jak i od razu po wpisaniu prefiksu), natychmiastowe wpisanie tekstu bez klikania pola i zapis do SQLite. Zweryfikowano `cargo fmt --check`, pełny zestaw `cargo test --locked -- --test-threads=3` z `ExifTool` w `PATH` (187 zaliczonych, 0 błędów, 10 pominiętych) oraz `cargo build --release --locked` (SHA-256 wydania `target/release/librarian-szkic.exe`: `B9B19E1A184AB535FD5B91C3AC9D81833E7FD7496AA13EE43FB150571F0725C0`). Wdrożono wspólnie w końcowym wydaniu `release` (`KA-18`) do `A:\2\Librarian\Librarian.exe` ze zgodną sumą SHA-256 `D71DAF2F23E50D32C0E88B712FFEC0E26D22A97B05671B42BDCC26B69B8483D3`.

- [x] KA-18 — Dodano `visible_fields` dla każdego typu dokumentu w `settings.rs` ([ADR-0062](../../../../adr/0062-widoczne-pola-typu.md)) oraz przycisk kłódki po lewej stronie każdego pola w `editor.rs` i przekazywanie ustawień w `publication_card.rs`. Test `settings::tests::visible_fields_default_customize_and_survive_restart` sprawdził domyślny zestaw pól wszystkich typów, zapis i odczyt z `settings.json`, zachowanie pustego zestawu i czyszczenie niepoprawnych kluczy. Test `editor::tests::field_padlock_pins_added_fields_and_hides_unlocked_fields_per_type` sprawdził położenie kłódki po lewej stronie etykiety, dodanie `PMID` bez zamykania kłódki (widoczne tylko przy edytowanej książce), zamknięcie kłódki (widoczność przy drugiej książce i brak wpływu na `journalArticle`), ukrycie domyślnego `Miejsce` i `Data dodania`, przywrócenie `Data dodania` z „Dodaj pole…” oraz trwałość po zapisie i ponownym wczytaniu `settings.json`. Zweryfikowano `cargo fmt --check`, pełny zestaw `cargo test --locked -- --test-threads=3` z `ExifTool` w `PATH` (189 zaliczonych, 0 błędów, 10 pominiętych) oraz `cargo build --release --locked` (SHA-256 wydania `target/release/librarian-szkic.exe`: `D71DAF2F23E50D32C0E88B712FFEC0E26D22A97B05671B42BDCC26B69B8483D3`). Wdrożono wspólnie w końcowym wydaniu `release` (`KA-18`) do `A:\2\Librarian\Librarian.exe` ze zgodną sumą SHA-256 `D71DAF2F23E50D32C0E88B712FFEC0E26D22A97B05671B42BDCC26B69B8483D3`.
