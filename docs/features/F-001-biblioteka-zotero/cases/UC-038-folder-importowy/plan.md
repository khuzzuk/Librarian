# Plan — UC-038 Import PDF-ów z folderu

[Specyfikacja](spec.md) · [ADR-0037](../../../../adr/0037-import-folderu.md)

- [x] KA-05 — `inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation` wybiera „Metody badawcze / Bibliografia”, sprawdza tę ścieżkę w panelu AI, wraca do szkicu i zatwierdza import. Po ponownym otwarciu bazy nowy opis należy do wskazanej podkolekcji.

- [x] KA-01 i KA-02 — Test interfejsu `inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation` otwiera folder zapamiętany w settings.json, pomija plik TXT i czeka na szkic. `isbn_candidates_validate_checksum_and_deduplicate_editions` sprawdza poprawność i normalizację numerów. Uruchomiono również `cargo test online_edition_for_verified_isbn -- --ignored`: test z tytułem, autorem i ISBN w metadanych PDF-u odebrał lokalny szkic oraz zgodny rekord z rzeczywistego katalogu online.
- [x] KA-03 — Test interfejsu otworzył i zamknął formularz AI bez zapisu oraz uruchomił pełne szukanie ISBN. Dla zeskanowanych stron bez tekstu standardowe wyszukiwanie ISBN nie wykonuje OCR; osobny formularz AI umożliwia analizę obrazów.
- [x] KA-04 — Ten sam test uruchomiono z folderem źródłowym na C: i katalogiem materiałów na A: przez `LIBRARIAN_TEST_MATERIALS_VOLUME`. Plik i trzy dotychczasowe rekordy pozostały na miejscu do zatwierdzenia. Po zatwierdzeniu powstał czwarty opis i plik 0002.pdf o identycznej zawartości. `locked_source_resumes_without_a_second_publication` sprawdza dokończenie zatwierdzonej operacji po zwolnieniu blokady i powtórne wznowienie bez duplikatu.

- [x] KA-06/07 — Test locked_source_resumes_without_a_second_publication sprawdził blokadę, zachowanie identyfikatora oryginalnego pliku i jedno przypisanie po ponowieniu. W teście inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation wybrano E-mail, przeniesiono materiał z C: na A: i sprawdzono jego treść, brak źródła, temat oraz sygnaturę w abstrakcie. [ADR-0038](../../../../adr/0038-przenoszenie-importu.md)

- [x] KA-08 — Test inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation zatwierdził import, sprawdził zamknięcie importera, przejście do wybranej podkolekcji i zaznaczenie utworzonego rekordu.

- [x] KA-09 — Ten sam test ponownie otworzył importer i znalazł nowy PDF po usunięciu poprzedniego z listy. Test reopening_folder_preserves_in_progress_draft_and_discards_missing_file sprawdził odświeżenie podczas analizy, zachowanie szkicu, kolekcji i działającego zadania.

- [x] KA-10 — Test inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation uruchomiono z TEMP, TMP i LIBRARIAN_TEST_MATERIALS_VOLUME na dysku D: (exFAT). Sprawdził przeniesienie, treść docelowego PDF-u, zamknięcie importera i zaznaczenie utworzonego rekordu. Test recovery_verifies_content_when_file_ids_change obejmuje nowy dziennik i starszy wpis ze źródłem oraz podmieniony cel o tym samym rozmiarze. [ADR-0039](../../../../adr/0039-weryfikacja-przeniesienia.md)

- [x] KA-11 — Test inbox_book_draft_keeps_edition_and_ignores_customer_imprint potwierdził typ książki, tytuł katalogowy i ISBN w wynikowym rekordzie. Sprawdził także podpowiedź dla ISBN w Dodatkowych i pierwszeństwo jawnego wyboru rozdziału.

- [x] KA-12 — Test pending_moves_only_mark_files_present_in_the_folder potwierdził filtr i status istniejącego źródła. Test reopening_folder_preserves_in_progress_draft_and_discards_missing_file sprawdził zniknięcie usuniętego pliku i aktualizację licznika w otwartym importerze.

- [x] KA-13 — Test inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation potwierdził ręczny wybór celu, zapis rekordu i domyślne wskazanie aktywnej podkolekcji przy kolejnym imporcie. Formatowanie poprawne, 134 testy zaliczone, 8 pominiętych.

- [x] KA-14 — Test `missing_stage_releases_only_an_unassigned_import` sprawdził oba warianty przez skan importera, pozostawienie oryginału i stan dziennika. Formatowanie poprawne, 137 testów zaliczonych, 8 pominiętych.

- [x] KA-15 — Test `numbered_materials_match_by_contents_across_names` sprawdza porównanie SHA-256 kandydatów o zgodnym rozmiarze i sygnatury z katalogów. Test widoku `inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation` potwierdza komunikat po analizie ISBN. Test `missing_file_message_names_the_pdf` sprawdza nazwę PDF-u w komunikacie. Formatowanie poprawne, 139 testów zaliczonych, 8 pominiętych.

- [x] KA-02 — Importer pobiera wyniki przez `edition_lookup`. `folder_lookup_stops_at_first_catalogue_with_exact_editions` sprawdził pominięcie szkicu pokrewnego wydania i błędnego ISBN, przyjęcie obu trafień z Open Library oraz zakończenie przed zapytaniem do Crossref. `folder_lookup_continues_after_an_error_and_an_empty_result` potwierdził dotarcie do Crossref po błędzie K10plus i pustej odpowiedzi Open Library. [ADR-0040](../../../../adr/0040-wyszukiwanie-wydan-isbn.md)

W katalogu `prototypes/biblioteka` wykonano `cargo fmt --check` i `cargo test --locked` (141 zaliczonych, 8 domyślnie pominiętych). Osobno przeszedł `online_edition_for_verified_isbn` z rzeczywistym katalogiem i PDF-em z ISBN 9780131103627. Powtórzenie tej próby umożliwia `cargo test --locked -- --ignored online_edition_for_verified_isbn` z Popplerem i ExifTool w `PATH`.

- [x] KA-08 — Test okna `inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation` zatwierdził PDF przy aktywnym filtrze tagów, zapytaniu i zaznaczonym innym opisie. Po przeładowaniu sprawdził podkolekcję, widoczność nowej publikacji, aktywną kartę i wybór jednego wiersza. Test `pending_import_selects_unfiled_record_when_library_becomes_available` sprawdził drugi wariant. Wynik importu bez kolekcji pozostał oczekujący przy błędzie odczytu biblioteki i został zaznaczony w „Bez kolekcji” po udostępnieniu danych. [ADR-0041](../../../../adr/0041-odswiezanie-i-zaznaczenie.md)

Obie próby przeszły w `cargo test --locked` z katalogu `prototypes/biblioteka` z Popplerem i ExifTool w `PATH`. Cały zestaw zakończył się wynikiem 142 zaliczonych, 8 domyślnie pominiętych. `cargo fmt --check` przeszedł.

KA-16 — Sprawdzić otwarcie formularza z importu i zatwierdzenie szkicu w docelowej kolekcji.

- [x] KA-16 — Test inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation wybrał kolekcję, otworzył Opis z pliku i wywołał Opis z metadanych. Sprawdził obecność oryginału i liczbę rekordów przed zapisem. Po powrocie do importera zatwierdził przeniesienie i sprawdził docelową kolekcję. Zapis ze wspólnego formularza po zmianie tytułu sprawdza dodatkowo failed_analysis_returns_reviewable_file_draft.

KA-17 — Sprawdzić mapowanie odpowiedzi WorldCat, zgodność ISBN i regresję importu. Zob. [ADR-0046](../../../../adr/0046-worldcat.md).
Test import_only_the_requested_book potwierdził mapowanie przykładowej odpowiedzi i odrzucenie innego ISBN oraz filmu. cargo fmt --check poprawne. 158 testów przeszło, 9 pominięto. Próba z produkcyjnym API wymaga WSKey instytucji.

KA-18 — Sprawdzić trafienie i brak trafienia przez publiczne API BN oraz regresję pobierania opisów. [ADR-0047](../../../../adr/0047-katalog-bn.md).
Test sieciowy bn_imports_control_edition zaliczony dla 9788365646156. BN zwróciła pustą listę dla 9788382321005. cargo fmt --check poprawne, 158 testów przeszło, 10 pominiętych w przebiegu domyślnym.

Sprawdzić pierwszeństwo BN również przy skonfigurowanym WorldCat według [ADR-0048](../../../../adr/0048-pierwszenstwo-bn.md).
Test bn_is_first_with_or_without_worldcat potwierdził kolejność w obu konfiguracjach. Test isbn_catalogues_show_independent_progress potwierdził pierwsze miejsce późniejszej odpowiedzi BN i zachowanie wybranego rekordu. Pełny przebieg: 159 zaliczonych, 10 pominiętych.

Sprawdzić kolejność źródeł i wyszukiwanie WorldCat przez odsyłacz po usunięciu integracji OCLC. [ADR-0050](../../../../adr/0050-usuniecie-api-worldcat.md).
Test isbn_catalogues_start_with_bn potwierdził cztery źródła importu. Test isbn_buttons_open_worldcat_to_the_right_of_bn sprawdził wspólny wiersz, kolejność i adres wyszukiwania po kliknięciu. cargo fmt --check poprawne, 162 testy zaliczone, 10 pominiętych.

- [x] KA-19 — Wydzielono akcję „Importuj z folderu…” z menu „Materiały” w `material_view.rs` do osobnego przycisku „Import” na górnym pasku obok „Materiały” (aktywnego ze ścieżką folderu w podpowiedzi po skonfigurowaniu folderu importowego, a bez folderu nieaktywnego z podpowiedzią wskazania folderu w menu „Materiały”). Testy `layout_tests::drive_button_opens_beside_materials_before_and_after_catalog_selection`, `layout_tests::inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation` oraz `layout_tests::inbox_and_library_assign_pdfs_to_an_existing_description` sprawdziły położenie przycisku „Import” obok „Materiały”, stan nieaktywny bez folderu, brak starej pozycji „Importuj z folderu…” w menu „Materiały” oraz uruchomienie importera jednym kliknięciem przycisku „Import”. Zweryfikowano `cargo fmt --check`, pełny zestaw `cargo test --locked -- --test-threads=3` z `ExifTool` w `PATH` (187 zaliczonych, 0 błędów, 10 pominiętych) oraz `cargo build --release --locked` (SHA-256 wydania `target/release/librarian-szkic.exe`: `01D72C2DDA421F53E0F8C9B559A2236DA05EEB289A9E92567F2E5255C9746506`). Wdrożono wspólnie w końcowym wydaniu `release` (`UC-016` `KA-18`) do `A:\2\Librarian\Librarian.exe` ze zgodną sumą SHA-256 `D71DAF2F23E50D32C0E88B712FFEC0E26D22A97B05671B42BDCC26B69B8483D3`.

- [x] KA-20 — Dodano wspólny helper `editor::draft_fields` i przekazano `visible_fields` z `settings` ([ADR-0062](../../../../adr/0062-widoczne-pola-typu.md)) do `inbox.rs` oraz `ai.rs` (a także `chapters.rs` i `main.rs`). Oba formularze importu wyświetlają i zapisują pola zgodne z `visible_fields` dla wybranego typu dokumentu (oraz niepuste pola z PDF/katalogu), z wyłączeniem znaczników systemowych `dateAdded`/`dateModified`, a zmiana typu dokumentu natychmiast dostosowuje widoczne pola. Test `inbox::tests::inbox_and_file_draft_follow_visible_fields_from_settings` potwierdził filtrowanie pól dla `document`, przełączenie typu na `journalArticle` z przypiętym niestandardowym polem `ISBN` oraz `PMID`, zgodność formularza „Opis z pliku…” / „Opis z metadanych” i zapis obu pól do SQLite. Zweryfikowano `cargo fmt --check`, pełny zestaw `cargo test --locked -- --test-threads=3` z `ExifTool` w `PATH` (190 zaliczonych, 0 błędów, 10 pominiętych), `cargo build --release --locked` oraz wdrożenie do `A:\2\Librarian\Librarian.exe` ze zgodnością SHA-256 (`F6BF35E6A8D18DD7014A40AE092E95B075A67593B0BB0CA3AF7BD52845996EF1`).
