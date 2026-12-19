# Plan — UC-039 Przypisanie PDF-u z folderu importowego do istniejącego opisu

[Specyfikacja](spec.md) · [ADR-0061](../../../../adr/0061-przypisanie-pdf-do-opisu.md) · [ADR-0038](../../../../adr/0038-przenoszenie-importu.md) · [ADR-0039](../../../../adr/0039-weryfikacja-przeniesienia.md) · [ADR-0007](../../../../adr/0007-numer-katalogowy.md) · [ADR-0009](../../../../adr/0009-przydzial-numerow.md)

## Zależności i decyzje

Przypadek korzysta z dziennika `inbox_move` i wznawiania z [UC-038](../UC-038-folder-importowy/plan.md). Właściciel rozstrzygnął miejsca uruchomienia, folder `bin` i nadawanie numeru (2026-12-09).

## Kroki

- [x] `inbox::storage::attach` — przeniesienie PDF-u pod sygnaturę istniejącego opisu, nadanie brakującego numeru, wpis dziennika z opcjonalnym `replaced`.
- [x] `inbox::storage::finish` — odłożenie podmienianego pliku do `bin` przed umieszczeniem nowego, rozpoznanie po sygnaturze lub SHA-256.
- [x] Moduł `attach` — wyszukiwarka opisów, monit decyzji i formularz wyboru PDF-u z folderu importowego.
- [x] Wiersz importu — przycisk „Przypisz do opisu…”, zadanie w tle, zamknięcie importera i zaznaczenie opisu (z zachowaniem szerokości i zawijania grupy akcji przy długim nagłówku).
- [x] Menu Materiały — „Dołącz PDF z folderu importowego…” dla zaznaczonego opisu.

## Weryfikacja

| Kryterium ze specyfikacji | Test lub kroki ręczne | Wynik |
| --- | --- | --- |
| KA-01 | `inbox::storage::tests::attach_keeps_numbered_record_and_numbers_abstract_type` | Zaliczony (`0001.pdf`, brak zmiany opisu i historii) |
| KA-02 | `inbox::storage::tests::attach_numbers_record_adds_next_and_replaces_into_bin`, `attach::tests::target_lists_next_letter_shared_count_and_rejects_trash`, `layout_tests::inbox_and_library_assign_pdfs_to_an_existing_description` | Zaliczony (pierwsza wolna litera, lista podmian, zachowanie poprzednich PDF-ów, licznik współdzielenia) |
| KA-03 | `inbox::storage::tests::attach_numbers_record_adds_next_and_replaces_into_bin`, `layout_tests::inbox_and_library_assign_pdfs_to_an_existing_description` | Zaliczony (nowy plik pod wskazaną nazwą, stary w `bin` z dopiskiem ` (2)` przy kolizji) |
| KA-04 | `inbox::storage::tests::attach_numbers_record_adds_next_and_replaces_into_bin`, `inbox::storage::tests::attach_keeps_numbered_record_and_numbers_abstract_type`, `layout_tests::inbox_and_library_assign_pdfs_to_an_existing_description` | Zaliczony (nadanie numeru w `archiveLocation` i `abstractNote`, zachowanie poprzedniej wersji w historii) |
| KA-05 | `inbox::storage::tests::locked_replaced_pdf_resumes_once_without_retiring_the_new_file` | Zaliczony (wznowienie kończy podmianę raz bez odkładania nowego pliku do `bin`) |
| KA-06 | `layout_tests::inbox_and_library_assign_pdfs_to_an_existing_description` | Zaliczony (menu Materiały → wybór PDF-u → monit → odświeżenie karty opisu) |
| KA-07 | `layout_tests::inbox_and_library_assign_pdfs_to_an_existing_description`, `inbox::storage::tests::attach_numbers_record_adds_next_and_replaces_into_bin`, `attach::tests::target_lists_next_letter_shared_count_and_rejects_trash` | Zaliczony (anulowanie wyszukiwarki i monitu, odrzucenie identycznego PDF-u, kosza i konfliktu numeru) |
| KA-08 | `layout_tests::inbox_and_library_assign_pdfs_to_an_existing_description`, `layout_tests::inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation` | Zaliczony (równa szerokość przycisków w układzie 1240×740 i 840×740 oraz zawijanie całymi przyciskami) |

`cargo fmt --check` bez uwag. `cargo test --locked -- --test-threads=2` z `Runtime/ExifTool` i `Runtime/Poppler` w `PATH`: 184 zaliczone, 0 błędów, 10 pominiętych (2026-12-09).
