# Plan — UC-002 Przeglądanie opisów

[Specyfikacja](spec.md)

- [x] KA-14 — Dołączony Poppler podał 0 bytes dla czterech niepustych PDF-ów. Test `offline_words_select_copy_and_render_at_distinct_positions` porównuje pole „Rozmiar pliku” z rozmiarem pliku testowego w bajtach.

- [x] KA-13 — Test `groups_reflow_from_one_to_six_columns` odczytał położenie sześciu nagłówków w egui. Dla szerokości 400, 600, 840, 1080, 1280 i 1600 punktów w pierwszym wierszu zmieściło się kolejno od jednej do sześciu grup.

- [x] KA-11 — Test `malformed_metadata_preserves_surrounding_unicode_and_other_fields` sprawdza duże i małe polskie litery Windows-1250 obok słów UTF-8. Test `xmp_recovers_title_and_authors_without_changing_valid_fields` sprawdza odtworzenie uszkodzonego tytułu i autorów z XMP. Pola w `src/pdf_metadata.rs` są podzielone na opis dokumentu, właściwości pliku oraz informacje o utworzeniu i edycji.

- [x] KA-12 — Test `restart_restores_collection_and_active_publication` klika kolekcję i opis, zapisuje ustawienia przy zamknięciu i ponownie otwiera bibliotekę. Sprawdza zaznaczenie, kartę opisu, odsłonięcie podkolekcji, osobny stan demo oraz zachowanie po usunięciu powiązania i kolekcji.

- [x] KA-09 — W `src/pdf_metadata.rs` pasek wybiera plik z katalogu materiałów zaznaczonej publikacji i pobiera właściwości poleceniem `pdfinfo` w tle. Test `card_reserves_space_before_selection_and_after_clear` zaznacza opis A z dwustronicowym plikiem, sprawdza jego nazwę i liczbę stron oraz komunikat po przejściu do opisu B bez PDF-u. Test `offline_words_select_copy_and_render_at_distinct_positions` sprawdza też wersję PDF.
- [x] KA-10 — Test `card_reserves_space_before_selection_and_after_clear` przy szerokościach 840 i 1240 punktów potwierdził pełną szerokość paska, przeciągnięcie górnej krawędzi do wysokości 140 punktów oraz odtworzenie tej wysokości w nowym kontekście egui z `pdf_metadata_height` w `Data/settings.json`. Zapis korzysta z mechanizmu [ADR-0025](../../../../adr/0025-ustawienia-ukladu.md). Formatowanie poprawne, 114 testów zaliczonych, 7 pominiętych.

- [x] Uzgodniono nawigację po drzewie kolekcji i podkolekcji z Zotero.
- [ ] Przygotować widok biblioteki i szczegółów pozycji zgodny z uzgodnionym układem.
- [ ] KA-01 — Wybrać kolejno dwie zaimportowane pozycje o różnych polach i tagach, a następnie porównać szczegóły obu ze źródłem.

Dane do odbioru zapewnia [UC-001](../UC-001-import/plan.md). Wyniki prób zapisano poniżej.

- [ ] KA-02 — Otworzyć bibliotekę wzorcową, rozwinąć jej kolekcje i porównać ścieżki z Zotero. Otworzyć pustą podkolekcję oraz odnaleźć tę samą publikację w obu kolekcjach, do których ją przypisano.

- [ ] KA-03 — Przełączyć aktywną kolekcję między A i B, sprawdzić zawartość tabeli i wykonać [próby przeciągania](../UC-010-przypisanie/plan.md).

- [ ] KA-04 — Umieścić publikacje na trzech poziomach gałęzi, jedną przypisać na dwóch poziomach. Wybrać korzeń gałęzi i porównać wiersze z listą unikalnych publikacji. Sprawdzić również wykluczenie dokumentu z sąsiedniej gałęzi.

- [ ] KA-01 — Zostawić cztery domyślne kolumny tabeli. Zaznaczyć kolejno książkę i artykuł. Porównać wszystkie zapisane metadane obu pozycji z prawym panelem, w tym ISBN książki, DOI artykułu i tagi.

- [ ] KA-01 — Wybrać publikację z pustym polem właściwym dla jej typu i sprawdzić, że etykieta oraz miejsce na wartość są od razu widoczne.

- [ ] KA-05 — Dodać do drzewa widok „Cała biblioteka”. Przygotować opis bez kolekcji, opis w dwóch kolekcjach i opis w koszu. Wybrać widok i sprawdzić, że tabela zawiera dokładnie dwa pierwsze opisy.

## Weryfikacja implementacji

Test `library::tests::offline_reopen_preserves_fixture_and_empty_library` porównuje zawartość pustej biblioteki, zagnieżdżonej kolekcji i publikacji po restarcie. Uruchomienie z katalogu projektu Cargo: `cargo test library::tests::offline_reopen_preserves_fixture_and_empty_library`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

KA-06 — Ustawienia obsługuje `src/settings.rs`. Test `dragging_divider_restores_proportion_at_a_different_window_width` przeciąga separator w egui, otwiera ponownie zapisany plik i mierzy szerokość po zmianie rozmiaru okna. Test `window_and_panel_percentages_survive_restart_and_corrupt_file` sprawdza odzyskanie ustawień i obsługę uszkodzonego JSON.

KA-06 — Na osobnym profilu demonstracyjnym na Windows zmaksymalizowano okno, zamknięto je i ponownie uruchomiono program. Przed poprawką `IsZoomed` zwracało prawdę, ale `GetWindowRect` pokazało po restarcie 966 × 638 zamiast 3086 × 1694. Po poprawce oba pomiary zmaksymalizowanego okna dały 3086 × 1694. Przywrócenie zwykłego rozmiaru i zamknięcie zapisało `maximized: false` oraz poprzedni rozmiar klienta z dokładnością do zaokrąglenia DPI. Test `maximize_saved_window_once_after_creating_normal_bounds` sprawdza jednorazowe polecenie maksymalizacji po utworzeniu okna.

- KA-07 — Porównać granice tabeli przed wyborem wiersza, po wyborze i po wyczyszczeniu zaznaczenia. Sprawdzić dostęp do ostatniej kolumny w wąskim oknie.

KA-07 sprawdzono testem `card_reserves_space_before_selection_and_after_clear` przy szerokościach 840 i 1240 punktów. Test klika wiersz i czyści zaznaczenie, porównuje pozycje karty i ostatniego domyślnego nagłówka, następnie włącza osiem kolumn i przewija poziomo do DOI. Przy 840 × 480 punktach sprawdzono również natywny widok pustej karty w bibliotece demonstracyjnej.

Test `card_tags_filter_and_remove_without_resizing_the_card` sprawdza górne wyszukiwanie, licznik po kliknięciu tagu, wymiary karty przy długim tytule, wysokość znaczników i usunięcie pojedynczego przypisania przez × wraz z historią.

Prawy panel pokazuje dane publikacji bez osobnego nagłówka „Karta publikacji”.
Odbiór: 81 testów przeszło, w tym testy zakresów PDF, akcji propozycji i geometrii prawego panelu. cargo fmt --check poprawny.

Formularze aplikacji otwierają się w środkowym panelu, z powrotem do poprzedniego widoku.
Odbiór — proposal_selects_editable_card_and_reevaluates_after_correction sprawdził wybór publikacji, otwarcie i zamknięcie formularza w środkowym panelu i ponowną ocenę po korekcie. 83 testy przeszły, fmt i clippy poprawne.

- [x] KA-08 — Tabela w `src/catalog.rs` obsługuje strzałki i przewija do wybranego wiersza. Test `card_reserves_space_before_selection_and_after_clear` klika opis A, przechodzi w obu kierunkach, sprawdza zaznaczenie na krańcach listy, treść karty B i działanie strzałki po kliknięciu poza tabelą. Test przeszedł dla dwóch szerokości okna. W katalogu `prototypes/biblioteka` sprawdzono `cargo fmt --check` i `cargo test` (114 zaliczonych, 7 pominiętych).
KA-08 — Po zgłoszeniu z instalacji przenośnej przebudowano wydanie release i zaktualizowano A:/2/Librarian/Librarian.exe. Test interfejsu card_reserves_space_before_selection_and_after_clear przeszedł także w profilu release. Porównano SHA-256 wdrożonego EXE z wynikiem kompilacji (7fe617a970d08e97bfb03aec7cc7d1c3b1e8dbd3a7e396a94d86135d39e9f711).

- [x] KA-15 — Test arrows_navigate_visible_collections_and_return_to_table kliknął kolekcję, przeszedł przez rodzeństwo i dzieci czterema strzałkami, sprawdził wybór na krańcach oraz pomijanie zwiniętej gałęzi. Po kliknięciu publikacji strzałka zmieniła wiersz tabeli przy zachowaniu kolekcji.

- [x] KA-16 — Test `inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation` potwierdził położenie nazwy PDF-u nad nagłówkiem Metadane i brak dodatkowej etykiety sygnatury.

- [x] KA-17 — Odświeżanie okna przeniesiono do `browser_refresh`. Test `delete_trashes_only_the_card_and_restore_reopens_the_number_issue` zaznaczył A i B, otworzył kartę A i przeładował bibliotekę po zmianie tytułu C. Potwierdził nowy tytuł C, aktywną kartę A i oba zaznaczone wiersze. Po usunięciu A oraz po przywróceniu A z kosza sprawdził pustą kartę i pusty zbiór zaznaczeń. Test `card_reserves_space_before_selection_and_after_clear` sprawdził wybór strzałkami i wyczyszczenie karty. [ADR-0041](../../../../adr/0041-odswiezanie-i-zaznaczenie.md)

Z katalogu `prototypes/biblioteka` można powtórzyć próby okna poleceniem `cargo test --locked layout_tests`. W odbiorze wykonano `cargo fmt --check` i cały zestaw `cargo test --locked` z Popplerem i ExifTool w `PATH`. Formatowanie poprawne, 142 testy zaliczone, 8 domyślnie pominiętych.

- [x] KA-02, KA-12 i KA-15 — `arrows_navigate_visible_collections_and_return_to_table` przeszedł przed wydzieleniem drzewa i po nim. Sprawdził cztery strzałki, krańce listy, odsłanianie i zwijanie podkolekcji, przejście z publikacji B do A po kliknięciu tabeli oraz powrót strzałek do drzewa. `restart_restores_collection_and_active_publication` potwierdził odsłonięcie zapisanej podkolekcji po restarcie. [ADR-0042](../../../../adr/0042-drzewo-kolekcji.md)

Próby okna można powtórzyć w katalogu `prototypes/biblioteka` poleceniem `cargo test --locked -- layout_tests::collection_tree restart_restores_collection_and_active_publication`. Po wydzieleniu drzewa przeszły `cargo fmt --check`, `cargo check --locked` i pełny zestaw `cargo test --locked` z Popplerem i ExifTool w `PATH` (142 zaliczone, 8 domyślnie pominiętych).

## Wydzielenie prawej karty publikacji

[ADR-0043](../../../../adr/0043-karta-publikacji.md)

- [x] KA-07 — porównać szerokość pustej, wypełnionej i ponownie wyczyszczonej karty przy szerokości okna 840 i 1240 punktów.

Odbiór 2026-12-06. Panel miał tę samą szerokość przed otwarciem opisu, z otwartym opisem i po kliknięciu ×, przy oknach o szerokości 840 i 1240 punktów. Po wyczyszczeniu wróciły etykiety pustej karty, a nagłówek tabeli zachował położenie. Sprawdzono w `card_reserves_space_before_selection_and_after_clear`.

W katalogu `prototypes/biblioteka` polecenie `cargo test --locked layout_tests::publication_card` potwierdziło działanie czterech testów okna. `cargo fmt --check` zakończyło się poprawnie. W pełnym przebiegu `cargo test --locked` przeszły 143 testy, a 8 oznaczonych `#[ignore]` pominięto.

## Odbiór poprawek użyteczności

- [x] KA-18 — W oknie 840 × 480 pełna nazwa „Możliwe duplikaty” mieści się w panelu. W bibliotece wzorcowej użytkownik technologii asystującej odnajduje pole wyszukiwania, wiersz z tytułem i jego zaznaczenie oraz odczytuje otwartą kartę.

[Decyzja o dostępności Windows](../../../../adr/0044-dostepnosc-windows.md)

W bibliotece wzorcowej uruchomionej na Windows przy 840 × 480 UI Automation wskazał pole „Szukaj publikacji”, przycisk wiersza „Warsztat bibliografa” i po jego aktywacji osobny element „Tytuł: Warsztat bibliografa”. Pełna nazwa „Możliwe duplikaty” była widoczna. Test `accessible_publication_row_opens_its_named_card` sprawdza również zaznaczenie w drzewie dostępności. Sprawdzenie dotyczyło UI Automation, bez odsłuchu syntezatora Narratora.

Sprawdzić KA-19 w drzewie biblioteki demonstracyjnej.

Test interfejsu selected_publication_reveals_memberships_and_child_menu_uses_clicked_parent potwierdził dwa oznaczenia, odsłonięcie podkolekcji i wyczyszczenie oznaczeń po wyborze opisu bez przypisań. Drzewo pobiera sumę przypisań z Library::selected_collections. Test strzałek potwierdził przejście do odsłoniętej gałęzi.

KA-20 — Sprawdzić renderowane tło po kliknięciu i po otwarciu samej karty oraz wersję EXE w instalacji przenośnej.

- [x] KA-20 — Test selected_publication_reveals_memberships_and_child_menu_uses_clicked_parent sprawdził tła dwóch wierszy po kliknięciu publikacji, brak wyróżnień przy opisie bez kolekcji i wyróżnienie przy otwartej karcie bez wyboru grupowego. Cargo: 154 zaliczone, 8 pominiętych; cargo fmt --check poprawne. Zweryfikowaną kompilację release wdrożono jako A:/2/Librarian/Librarian.exe.

Sprawdzić KA-21 na PDF-ie z rekordem i bez niego.

- [x] KA-21 — writes_verified_unicode_info_and_xmp_and_rejects_stale_preview porównał pełny rekord odczytany przez Poppler z zapisaną wartością i sprawdził brak rekordu dla PDF-u bez XMP. Pola i widok surowego rekordu wyświetla pdf_metadata.rs. cargo fmt --check poprawne; 156 testów zaliczonych, 9 pominiętych.
