# Plan i odbiór

[Decyzja o źródłach danych](../../../../adr/0027-opisy-wydan-isbn.md).

- [x] KA-01 — Test chapter_review_reuses_local_book_and_import_is_atomic sprawdził grupowanie i usunięcie zatwierdzonego opisu z propozycji. Wejście w UI: Do poprawienia → Propozycje rozdziałów → ISBN → tytuł.
- [x] KA-02 — Test edition_sources_require_exact_isbn_and_normalize_roles sprawdził mapowanie i odrzucenie niewłaściwego wydania. Oba publiczne endpointy zwróciły książkę dla ISBN 9780198269861.
- [x] KA-03 — Test chapter_review_reuses_local_book_and_import_is_atomic potwierdził zachowanie numeru i twórców rozdziału, historię, cofnięcie niepełnej transakcji i ochronę przed powtórnym importem.

- KA-04 — Otworzyć podgląd rozdziału i sprawdzić kierunek strzałki między nazwami typów.

- [x] KA-05 — Test whole_group_commits_or_rolls_back_together potwierdził zapis grupy dla lokalnej i importowanej książki oraz wycofanie transakcji przy błędzie drugiego rozdziału.

- [x] KA-06 — Test issue_row_shows_files_before_title_and_pages_last potwierdził kolejność w egui dla dwóch plików, stron z obu źródeł i pustych danych.

- [x] KA-07 — Test issue_row_shows_files_before_title_and_pages_last potwierdził numer, liczbę stron, zakres zastępczy i brak danych opcjonalnych.

- [x] KA-08–KA-10 — Testy historical_text_keeps_its_record_and_links_to_its_book i book_rows_expand_and_filtered_children_remain_accessible sprawdzają role, odczyt po restarcie, zmianę książki bez ISBN, rozwinięcie i filtr. [ADR-0028](../../../../adr/0028-teksty-ksiazki.md).
- [x] KA-11 — Testy `chapter_review_reuses_local_book_and_import_is_atomic` i `whole_group_commits_or_rolls_back_together` potwierdziły dziedziczenie tagów pojedynczego tekstu i sumy tagów grupy, pierwszeństwo tagu ręcznego i zachowanie tagów istniejącej książki.
- [x] KA-12 — Test `open_proposals_survive_count_change` otworzył sekcję kliknięciem w egui i potwierdził widoczność pozostałego tekstu po zmniejszeniu liczby propozycji.

- [x] KA-13 — W `chapters.rs` test `open_proposals_survive_count_change` klika akcję przy dokumencie, otwiera ponownie bazę i sprawdza typ, historię, liczbę rekordów, pola wydania, zachowanie uwag i odrzucenie ponowienia. Pozostały tekst jest nadal widoczny w grupie.

- KA-14 — Sprawdzić dostęp do ręcznego przypisania i zapis tekstu historycznego przy książce o pustym ISBN.

KA-14 — Test local_picker_accepts_same_title_without_parent_isbn potwierdził filtr tytułu, zapis relacji historycznej, zachowanie typu Dokument i zniknięcie propozycji po zapisie.

W wierszu akcji propozycji dokumentu zmiana typu na książkę jest trzecim przyciskiem, po dodaniu książki z AI i przypisaniu z biblioteki.
Odbiór: 81 testów przeszło, w tym testy zakresów PDF, akcji propozycji i geometrii prawego panelu. cargo fmt --check poprawny.

Kliknięcie tytułu propozycji wybiera rekord do zwykłej edycji po prawej. Wyszukiwanie książki po ISBN pozostaje osobną akcją. Po zapisie ponownie oceniamy propozycję.
Odbiór — proposal_selects_editable_card_and_reevaluates_after_correction sprawdził wybór publikacji, otwarcie i zamknięcie formularza w środkowym panelu i ponowną ocenę po korekcie. 83 testy przeszły, fmt i clippy poprawne.
KA-15 — Sprawdzić rozmiary przycisków i pełne etykiety dla wąskiego i szerokiego panelu.
KA-15 — proposal_buttons_keep_their_width_when_the_panel_changes potwierdził wspólną szerokość oraz układ przy 320 i 1000 punktach. 84 testy przeszły, formatowanie poprawne.
KA-16 — Sprawdzić ISBN 9780415299091 rzeczywistym zapytaniem SRU, odrzucenie wydania z innym głównym ISBN oraz wynik awarii pojedynczego źródła.
KA-16 — Test rzeczywisty k10plus_finds_zonaras_2009 zwrócił wydanie Routledge z 2009 r. Test catalogue_checks_primary_isbn_and_record_type sprawdził ISBN-10 i odrzucenie innego wydania. 88 testów offline przeszło, cargo fmt --check i clippy poprawne.
KA-17 — Sprawdzić kolejność, filtr tytułu, numer w etykiecie oraz brak dopasowań na podstawie pustych numerów.
KA-17 — picker_prioritizes_assigned_number_before_matching_title sprawdził kolejność, tytuł, etykiety i brak numerów. 89 testów przeszło, cargo fmt --check poprawny.
KA-18 — worldcat_button_sits_beside_lookup_and_opens_the_current_isbn sprawdził pozycje obu przycisków i URL przekazany przez kliknięcie. 93 testy przeszły.

KA-19 — Sprawdzić parser 776z oraz rzeczywisty wynik dla 9780511467745. Rozszerzenie zasad [ADR-0032](../../../../adr/0032-k10plus.md).
KA-20 — Usunąć stały limit listy i sprawdzić dostosowanie wysokości do panelu.
Odbiór KA-19 i KA-20 — k10plus_finds_cambridge_iran przeszedł na rzeczywistym katalogu. picker_viewport_grows_with_panel sprawdził obszar listy przy wysokościach 450 i 900. Formatowanie poprawne, 94 testy offline przeszły.

KA-21 — Zweryfikować przejęcie pisowni redaktora i pokrycie znaków czcionką interfejsu dla przykładu 0725.
Odbiór KA-21 — catalog_editor_spelling_can_be_chosen_before_import sprawdził znaki w czcionce interfejsu, wybór wersji bieżącego tekstu w menu oraz zapis redaktora w nowo dodanej książce. Formatowanie poprawne, 98 testów offline przeszło.

KA-22 — Sprawdzić częściowy wynik, pustą odpowiedź, błąd i zakończenie wyszukiwania przy różnej kolejności odpowiedzi.
Odbiór KA-22 — isbn_catalogues_show_independent_progress sprawdził renderowanie częściowego trafienia z dwoma oczekującymi źródłami, błędu i pustej odpowiedzi. Formatowanie poprawne, 99 testów offline przeszło.

- [x] KA-23 — Testy whole_group_commits_or_rolls_back_together i ai_book_inherits_historical_document_number potwierdziły przejęcie 0001 w grupie, odmowę przy różnych numerach oraz zachowanie kolejnego wolnego numeru po zapisie pojedynczym.

- [x] KA-02, KA-16, KA-19 i KA-22 — Adaptery i testy mapowania przeniesiono do `edition_lookup`. Test `isbn_catalogues_show_independent_progress` kliknął wynik Crossref przy dwóch oczekujących odpowiedziach. Wybór pozostał aktywny po błędzie Open Library i pustej odpowiedzi K10plus. [ADR-0040](../../../../adr/0040-wyszukiwanie-wydan-isbn.md)

W katalogu `prototypes/biblioteka` wykonano `cargo fmt --check` i `cargo test --locked` (141 zaliczonych, 8 domyślnie pominiętych). Osobno `cargo test --locked -- --ignored k10plus_finds_` można powtórzyć dla obu prób K10plus. W sprawdzeniu katalog zwrócił bezpośrednio pasujące wydanie dla ISBN 9780415299091 i oznaczony szkic powiązanego wydania dla ISBN 9780511467745.

KA-24 — Sprawdzić mapowanie odpowiedzi WorldCat, zgodność ISBN i regresję importu. Zob. [ADR-0046](../../../../adr/0046-worldcat.md).
Test import_only_the_requested_book potwierdził mapowanie przykładowej odpowiedzi i odrzucenie innego ISBN oraz filmu. cargo fmt --check poprawne. 158 testów przeszło, 9 pominięto. Próba z produkcyjnym API wymaga WSKey instytucji.

KA-25 — Sprawdzić trafienie i brak trafienia przez publiczne API BN oraz regresję pobierania opisów. [ADR-0047](../../../../adr/0047-katalog-bn.md).
Test sieciowy bn_imports_control_edition zaliczony dla 9788365646156. BN zwróciła pustą listę dla 9788382321005. cargo fmt --check poprawne, 158 testów przeszło, 10 pominiętych w przebiegu domyślnym.

Sprawdzić pierwszeństwo BN również przy skonfigurowanym WorldCat według [ADR-0048](../../../../adr/0048-pierwszenstwo-bn.md).
Test bn_is_first_with_or_without_worldcat potwierdził kolejność w obu konfiguracjach. Test isbn_catalogues_show_independent_progress potwierdził pierwsze miejsce późniejszej odpowiedzi BN i zachowanie wybranego rekordu. Pełny przebieg: 159 zaliczonych, 10 pominiętych.

Sprawdzić kolejność źródeł i wyszukiwanie WorldCat przez odsyłacz po usunięciu integracji OCLC. [ADR-0050](../../../../adr/0050-usuniecie-api-worldcat.md).
Test isbn_catalogues_start_with_bn potwierdził cztery źródła importu. Test isbn_buttons_open_worldcat_to_the_right_of_bn sprawdził wspólny wiersz, kolejność i adres wyszukiwania po kliknięciu. cargo fmt --check poprawne, 162 testy zaliczone, 10 pominiętych.
