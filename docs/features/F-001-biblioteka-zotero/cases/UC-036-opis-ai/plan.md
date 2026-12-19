# Opis publikacji z AI

- [ ] Sprawdzić budowę żądania, odczyt i walidację szkicu oraz zapis w bazie testowej.
- [ ] Sprawdzić import pliku numerowanego i pliku bez numeru oraz ponowienie zapisu.

[Decyzja o integracji](../../../../adr/0029-szkic-ai.md).

- KA-04 — Sprawdzić przenośną instalację, kopię bazy i skróty. [ADR 0030](../../../../adr/0030-przenosna-instalacja.md).

Odbiór instalacji na Windows: otwarto bibliotekę wzorcową w oddzielnym katalogu przenośnym. Baza demonstracyjna powstała obok testowego EXE pod Data. Kopię 3022 rekordów sprawdzono przez SQLite quick_check i porównanie liczby rekordów. Silnik rozpoznaje RTX 4070 przez Vulkan. Test import_reviewed_pdf_only_once sprawdza zapis opisu i materiału oraz powtórzenie importu dla pliku numerowanego i nienumerowanego. Test local_secret_round_trip sprawdza zapis i odczyt DPAPI na danym koncie.

- KA-05 — Sprawdzić kilka plików z tym samym numerem, obcy numer i ręczny wybór.
KA-05 sprawdzono testem catalog_pdf_buttons_select_matching_files w egui. Pliki dodano po indeksacji, sprawdzono filtr numeru i rozszerzenia oraz kliknięcie drugiego pliku.

- KA-06 — Sprawdzić katalog startowy dialogu i dopasowanie pliku do numeru 0004 na początku streszczenia.
KA-06 — Test catalog_pdf_buttons_select_matching_files sprawdził numer ze streszczenia i wybór jednego z PDF-ów. Okno rfd otrzymuje ścieżkę material_root przez set_directory; backend Windows używa SetFolder.

- KA-07 — Sprawdzić nową bibliotekę bez katalogu materiałów oraz ponowne otwarcie bazy po przeniesieniu folderu instalacji.

- KA-08 — Sprawdzić dokument z ponad 20 stronami, krótszy PDF i odczyt strony bez warstwy tekstowej.

KA-07 — Sprawdzono rzeczywisty EXE uruchomiony w dwóch różnych katalogach testowych. Nowy profil miał pusty material_root, a po skopiowaniu Data drugi start zachował wskazany zewnętrzny katalog PDF.

KA-08 — Test pdf_range_reads_all_requested_pages przekazał do analizy strony 1–2, 1–20 i 1–21 dla odpowiednich zakresów. Test real_model_first_pages z dołączonym llama.cpp i Qwen2.5-VL przeanalizował 20 pierwszych stron 211-stronicowego PDF. Wynikiem był szkic książki; odbiór nie zapisuje go w bibliotece. Silnik otrzymuje ograniczone porcje tekstu lub pojedyncze strony obrazowe i schemat odpowiedzi JSON. W razie błędu HTTP użytkownik widzi komunikat serwera.

- KA-09–11 — Sprawdzić normalizację szkicu, dowód odczytu ISBN, wybór wersji i utworzenie książki przy zmianie dokumentu na rozdział.
KA-09–11 — Test reviewed_ai_chapter_preserves_child_and_creates_parent sprawdził zapis tytułu, osobne pola osoby, cytat z numerem strony, potwierdzenie rozbieżnego ISBN i relację z zachowaniem tytułu rozdziału. Przeszło 77 testów oraz osobna próba real_model_first_pages z 0004.pdf. Jakość rozpoznania tytułu książki nadal wymaga oceny użytkownika. cargo fmt --check i clippy bez ostrzeżeń.
KA-12 — Udostępnić istniejący panel szkicu w wierszu propozycji i sprawdzić otwarcie przyciskiem w teście interfejsu.
KA-12 — Test open_proposals_survive_count_change kliknął nowy przycisk i sprawdził otwarcie szkicu bez zmiany rekordu. Test reviewed_ai_chapter_preserves_child_and_creates_parent sprawdził zapis. 78 testów przeszło, formatowanie poprawne.
KA-13 — Sprawdzić łączenie stron różnego typu oraz rzeczywisty wynik dla książki z rozdziałami w 0004.pdf.
KA-13 — Test title_page_takes_precedence_over_imprint_and_chapter potwierdził odrzucenie rozdziałów i wybór źródeł pola. Lokalny model w real_model_first_pages z 0004.pdf zwrócił Death and Disease in the Ancient City. 79 testów przeszło, cargo fmt --check poprawny.
KA-14 — Sprawdzić szkic z rozdzielonymi i sklejonymi inicjałami, nazwiskiem złożonym i identyfikatorami, a także otwarcie szkicu z wiersza propozycji.
KA-14 — Test normalizes_descriptive_fields_and_moves_middle_initials objął pola opisowe, inicjały, nazwiska złożone, instytucję i zachowanie cytatu. Test open_proposals_survive_count_change potwierdził przycisk na liście propozycji. 80 testów przeszło, cargo fmt --check poprawny.
Weryfikacja końcowa — 81 testów oraz odrębna próba lokalnego modelu na 0004.pdf. Redaktorki w szkicu: Valerie M. | Hope oraz Eireann | Marshall. Uzupełnienie brakującego nazwiska wymaga jednoznacznego dopasowania w odczytanym tekście.

Domyślny zakres to pięć stron z możliwością regulacji.
Odbiór: 81 testów przeszło, w tym testy zakresów PDF, akcji propozycji i geometrii prawego panelu. cargo fmt --check poprawny.
KA-15 — Sprawdzić zapis historycznego dokumentu bez odczytu ISBN i przejście z listy do panelu i z powrotem.
KA-15 — Test historical_text_uses_catalog_isbn_when_ai_read_none zapisał na kopii testowej dokument nr 0004 jako powiązany tekst historyczny. open_proposals_survive_count_change otworzył centralny formularz i wrócił do listy. 82 testy przeszły.
KA-16 — W stopce użyto wspólnego pomiaru najdłuższej etykiety, także przy nieaktywnych akcjach. Sprawdzono kompilację i testy zapisu.

KA-17 — Odtworzyć odczyt 0725.pdf, sprawdzić szkic na lokalnym modelu, uruchomić testy i formatowanie.
Odbiór KA-17 — 95 testów offline przeszło. real_model_first_pages uruchomiony na pierwszych pięciu stronach 0725.pdf zwrócił tytuł tomu, jednego redaktora Ehsana Yarshatera, tom 3(1) i pustą serię.

KA-18 — Sprawdzić jedno i dwa imiona, sprzeczne rozwinięcia, instytucje, zgodę na aktualizację i zapis transakcyjny przy imporcie, konwersji i powiązaniu.
Odbiór KA-18 — ai/names.rs porównuje osoby po zakończeniu szkicu. Test reconciles_both_directions_and_rechecks_ambiguity na tymczasowej bazie sprawdził oba kierunki, domyślny brak zgody, zapis z historią, instytucję i ponowną kontrolę niejednoznaczności. Formatowanie poprawne, 96 testów offline przeszło. Nie wykonano interaktywnego odbioru formularza.

- [x] KA-19 — Test ai_book_inherits_historical_document_number potwierdził przejęcie 1173 z abstraktu, brak numeru przy pustej sygnaturze i brak konfliktu książki po ponownym otwarciu bazy.

- [x] KA-20 — Test reviewed_draft_supports_every_bibliographic_type zbudował rekord ze szkicu dla każdego typu bibliograficznego i sprawdził właściwe pole tytułu.

- [x] KA-21 — Test preview_pages_and_saved_split wyrenderował dwie strony PDF, zmienił stronę przyciskiem, przeciągnął separator, sprawdził układ w wąskim oknie i odczytał zapisaną proporcję ai_pdf_preview_share z settings.json.

- [x] KA-22 — Test preview_pages_and_saved_split otworzył obie strony w osadzonym czytniku, sprawdził przycisk kopiowania, powiększył stronę i potwierdził zmianę skali oraz brak kontrolek parowania. Pełny zestaw Cargo zakończył się wynikiem 130 zaliczonych i 8 pominiętych.

- [x] KA-23 — Na pierwszych pięciu stronach wskazanego PDF-u test real_model_first_pages z modelem z instalacji przenośnej uzyskał pełny tytuł Śmierć na Rzece Reik Niezbędnik. Test inbox_book_draft_keeps_edition_and_ignores_customer_imprint sprawdził odrzucenie danych nabywcy. Model nadal wymaga weryfikacji ról na zbiorczych stronach redakcyjnych.

- [x] KA-24 — Test series_suggestions_navigate_without_saving_until_confirmed wpisuje fragment w edytorze, wybiera obiema strzałkami, przyjmuje Enterem i zapisuje drugim Enterem. Formularz AI korzysta z tego samego pola w field_suggestions.rs. Osobny przebieg klawiaturowy w formularzu AI pozostaje niesprawdzony.

KA-25 — Sprawdzić generowanie z symulowaną odpowiedzią uciętą w ciągu znaków, poprawną odpowiedzią oraz powtórnym ucięciem.

- [x] KA-25 — Test truncated_draft_retries_once_with_more_room w ai.rs potwierdził przyjęcie kompletnego szkicu, ponowienie po EOF z limitem zwiększonym z 1500 do 4096 tokenów oraz zakończenie po drugim ucięciu. Sprawdzono także błąd struktury bez ponawiania. Próba korzystała z symulowanych odpowiedzi. Kompilacja i cargo fmt --check przeszły. Pełny zestaw: 149 zaliczonych, 8 pominiętych, 3 wcześniejsze błędy testów PDF.

KA-26 — Sprawdzić pierwszeństwo tytułu, brak metadanych, awarię modelu oraz przejście do wspólnego formularza zatwierdzenia.

- [x] KA-26 — Testy w ai/file_draft.rs sprawdziły pierwszeństwo tytułu PDF, nazwę bez rozszerzenia przy pustym tytule i zachowanie autorów oraz tagów. Po symulowanym błędzie AI test odczytał rzeczywisty PDF, poprawił tytuł i zatwierdził zapis. Odczyt korzysta z inbox/inspect.rs, przez ExifTool lub pdfinfo. Bez dostępnych metadanych formularz wskazuje nazwę pliku jako źródło. Pełny przebieg: 152 zaliczone, 8 pominiętych, 2 wcześniejsze błędy testów zapisu PDF.

Sprawdzić KA-27 i KA-28 dla pominiętego numeru, różnych wydań, odpowiedzi katalogu oraz zachowania już wpisanych danych.

- [x] KA-27 — recover_missing_isbn_and_compare_editions_without_replacing_chapter wykrył równoważne ISBN-10 i ISBN-13, odrębne wydanie oraz odrzucił błędną sumę. ai.rs odczytuje pełny tekst wybranej strony przed podziałem dla modelu. Po pustym wyniku sprawdza metadane; dla mieszanych stron może też sprawdzić obraz pierwszych pięciu stron wybranego zakresu.
- [x] KA-28 — real_scan_and_catalogue z modelem Qwen z instalacji przenośnej odczytał ISBN 9780131103627 z obrazu testowego. Formularz po otrzymaniu szkicu sam uruchomił wyszukiwanie i otrzymał pasujący tytuł. Do katalogów przekazywany jest ISBN; szkic pozostaje edytowalny. Wybór wyniku uzupełnia puste pola. Pełny przebieg z trzema wątkami: 156 zaliczonych, 9 pominiętych; osobny test modelu i sieci zaliczony. cargo fmt --check poprawne.

KA-29 — Sprawdzić adres wyszukiwania oraz testy porównania wydań.
Test formatted_isbn_opens_the_worldcat_isbn_index potwierdził adres dla 9788382321005. cargo fmt --check zaliczono. Pełny zestaw testów Cargo: 157 zaliczonych, 9 pominiętych.

KA-30 — Sprawdzić mapowanie odpowiedzi WorldCat, zgodność ISBN i regresję importu. Zob. [ADR-0046](../../../../adr/0046-worldcat.md).
Test import_only_the_requested_book potwierdził mapowanie przykładowej odpowiedzi i odrzucenie innego ISBN oraz filmu. cargo fmt --check poprawne. 158 testów przeszło, 9 pominięto. Próba z produkcyjnym API wymaga WSKey instytucji.

KA-31 — Sprawdzić trafienie i brak trafienia przez publiczne API BN oraz regresję pobierania opisów. [ADR-0047](../../../../adr/0047-katalog-bn.md).
Test sieciowy bn_imports_control_edition zaliczony dla 9788365646156. BN zwróciła pustą listę dla 9788382321005. cargo fmt --check poprawne, 158 testów przeszło, 10 pominiętych w przebiegu domyślnym.

Sprawdzić pierwszeństwo BN również przy skonfigurowanym WorldCat według [ADR-0048](../../../../adr/0048-pierwszenstwo-bn.md).
Test bn_is_first_with_or_without_worldcat potwierdził kolejność w obu konfiguracjach. Test isbn_catalogues_show_independent_progress potwierdził pierwsze miejsce późniejszej odpowiedzi BN i zachowanie wybranego rekordu. Pełny przebieg: 159 zaliczonych, 10 pominiętych.

Sprawdzić wpisanie fragmentu miejsca i wybór miejscowości z klawiatury we wspólnym mechanizmie podpowiedzi.
Test place_suggestions_navigate_without_saving_until_confirmed potwierdził wybór Warszawy po wpisaniu wars i osobne zatwierdzenie. Edytor i formularz szkicu używają field_suggestions::edit. cargo fmt --check poprawne, 160 testów zaliczonych, 10 pominiętych.

Sprawdzić wybór wcześniej zapisanego wydawcy po wpisaniu fragmentu nazwy oraz osobne zatwierdzenie zmiany.
Test publisher_suggestions_navigate_without_saving_until_confirmed potwierdził dopasowanie fragmentu nazwy wydawcy, wybór i osobny zapis. Szkic korzysta z tego samego edytora podpowiedzi. cargo fmt --check poprawne, 161 testów zaliczonych, 10 pominiętych.

Sprawdzić wybór języka z biblioteki po wpisaniu fragmentu nazwy oraz osobne zatwierdzenie zmiany.
Test language_suggestions_navigate_without_saving_until_confirmed potwierdził dopasowanie fragmentu SKI, wybór języka strzałkami i osobny zapis. Formularz szkicu korzysta ze wspólnego pola podpowiedzi. cargo fmt --check poprawne, 162 testy zaliczone, 10 pominiętych.

Sprawdzić kolejność źródeł i wyszukiwanie WorldCat przez odsyłacz po usunięciu integracji OCLC. [ADR-0050](../../../../adr/0050-usuniecie-api-worldcat.md).
Test isbn_catalogues_start_with_bn potwierdził cztery źródła importu. Test isbn_buttons_open_worldcat_to_the_right_of_bn sprawdził wspólny wiersz, kolejność i adres wyszukiwania po kliknięciu. cargo fmt --check poprawne, 162 testy zaliczone, 10 pominiętych.

- [x] KA-32 — Dodano wybór modelu (`Gemma 4 12B`, `Qwen3-VL 8B`) w formularzu szkicu AI (`ai.rs`), zapamiętywanie w `settings.json` (`ai_model`), parametry uruchomienia `llama-server.exe` (`--reasoning off` dla Gemma 4 12B) oraz pobieranie wybranego modelu w `Runtime/download-model.ps1`. Zob. [ADR-0060](../../../../adr/0060-wybor-modelu-ai.md). Testy `model_selector_lists_both_models_tracks_readiness_and_configures_server` oraz `window_and_panel_percentages_survive_restart_and_corrupt_file` sprawdziły listę obu modeli, status gotowości w `Data/Models`, zmianę wyboru w UI, trwałość `ai_model` i argumenty serwera. Zweryfikowano składnię `download-model.ps1`, `cargo fmt --check`, pełny zestaw `cargo test --locked -- --test-threads=3` z `ExifTool` w `PATH` (175 zaliczonych, 0 błędów, 10 pominiętych), `cargo build --release --locked` oraz wdrożenie do `A:\2\Librarian` ze zgodnością sum SHA-256 dla `Librarian.exe` (`0C092EA2A01EDE51D4A7BAB5A477B642860D9B6F76E2AB54A6238C2FD526BB3C`) i `Runtime/download-model.ps1` (`72277F771EE203666696250538956296D5D10D127363F665DF61DA3FC24C1974`). Próba inferencji na pobranych wagach obu modeli czeka na pobranie plików do `Data/Models`.

- [x] KA-33 — Rozdzielono blokadę pobierania na `download-<id>.lock` z obsługą czytelnego komunikatu UTF-8 w `Runtime/download-model.ps1` oraz dodano wykrywanie aktywnej blokady pobierania w tle w `ai.rs` (także dla starszego `download.lock` z plikiem `.part`), wyświetlające bieżący pasek postępu po powrocie do panelu bez blokowania drugiego modelu. Test `active_download_lock_is_detected_per_model_without_blocking_other_model` potwierdził niezależną detekcję blokady. Zweryfikowano składnię `download-model.ps1`, `cargo fmt --check`, pełny zestaw `cargo test --locked -- --test-threads=3` z `ExifTool` w `PATH` (176 zaliczonych, 0 błędów, 10 pominiętych), `cargo build --release --locked` oraz wdrożenie do `A:\2\Librarian` ze zgodnością sum SHA-256 dla `Librarian.exe` (`A737E686AF7B1DD70623852A7F989E994EBC3B84DD54189A12CE95796B4B6BE2`) i `Runtime/download-model.ps1` (`733D25641143AFF5A97492B4C2F575C657635AF08147A49B03BE2D24D262E1F6`).

- [ ] KA-34 i KA-35 — Zaktualizowano prompt w `ai.rs` (`volume`, 4-cyfrowy rok w `date`, sama liczba w `edition`, polskie role i mianownik), dodano normalizację `edition_number`, `year_only` i akceptację polskiej odmiany w `check_book_evidence` (`normalize.rs`), normalizację `date`/`edition` przy uzupełnianiu z katalogów (`isbn_lookup.rs`) oraz dwukierunkowy wybór wariantu autora między AI a biblioteką (`names.rs`, `ai.rs`). Testy `normalizes_edition_to_number_date_to_year_and_accepts_polish_inflection`, `offers_choice_for_middle_initials_and_polish_diacritics` i `author_choice_ui_switches_between_ai_and_library_variants` przeszły. Zweryfikowano `cargo fmt --check`, pełny zestaw `cargo test --locked -- --test-threads=3` z `ExifTool` w `PATH` (179 zaliczonych, 0 błędów, 10 pominiętych) oraz `cargo build --release --locked` (SHA-256 wydania: `E1759D0AA6CF37F92EA20D4152ACE24384172C8FB0DF0882E81D3B7C524C6EC8`). Wdrożenie do `A:\2\Librarian\Librarian.exe` oczekuje — plik jest obecnie zablokowany przez uruchomiony program Librarian.
