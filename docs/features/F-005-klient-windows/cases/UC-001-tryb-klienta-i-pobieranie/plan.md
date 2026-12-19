# Plan — UC-001 Tryb Klienta i pobieranie bibliografii

[Specyfikacja](spec.md) · [ADR-0064](../../../../adr/0064-tryb-klienta-i-pelny-stan-json.md)

## Kroki implementacji

- [x] Dodano pole `client_mode` w `settings.rs` oraz obsługę flag `--klient`, `--client`, `--pelny`, `--full` i `AppMode` w `main.rs`.
- [x] Dodano moduł `client.rs` realizujący pobieranie `Librarian/bibliografia.json` wyłącznie żądaniami `GET`, walidację `version == 1`, atomowy zapis `Data/bibliografia.json` i transakcyjny import do `Data/klient.sqlite3` (z zachowaniem `reader_*`).
- [x] Dostosowano `main.rs`, `publication_card.rs`, `editor.rs`, `collection_tree.rs`, `search_view.rs`, `catalog.rs` do ścisłego trybu tylko do odczytu w Kliencie.

## Weryfikacja kryteriów

- [x] KA-01 — Test `layout_tests::app_mode_resolves_cli_flags_settings_and_first_run` potwierdził rozpoznawanie `--klient`, `--client`, `--pelny`, `--full`, `--demo`, `client_mode`, istniejących baz oraz pierwszego uruchomienia (`ChooseMode`), pliku `klient.sqlite3` i tytułu „Librarian — Klient” (2026-12-19).
- [x] KA-02 — Test `client::tests::full_state_round_trips_into_client_sqlite_and_preserves_reader_places` potwierdził pełny round-trip `bibliografia.json` -> `klient.sqlite3` (kolekcje, opisy, drzewo i kolory tagów, kolumny, powiązania książek, widoczne pola, kosz, historia, lista plików) przy zachowaniu `reader_place` (2026-12-19).
- [x] KA-03 — Test `layout_tests::client_mode_is_strictly_read_only_and_distinguishes_cached_materials` potwierdził brak przycisków zapisu/importu/edycji/Zotero/wysyłania oraz zablokowanie skrótu Delete (2026-12-19).
- [x] KA-04 — Testy `client::tests::downloads_only_with_get_verifies_sha256_and_uses_local_cache` oraz `client::tests::rejects_invalid_version_and_preserves_existing_client_copy` potwierdziły wyłącznie żądania `GET` i zachowanie dotychczasowego indeksu po błędnej wersji (2026-12-19).
- [x] KA-05 — Test `layout_tests::first_run_prompt_chooses_client_without_creating_full_database` potwierdził wyświetlenie pytania przed utworzeniem bazy, wybór „Tylko klient (tylko odczyt)”, utworzenie wyłącznie `klient.sqlite3` (bez `biblioteka.sqlite3`) oraz zapis `client_mode: true` w `settings.json` (2026-12-19).
- [x] KA-06 — Test `layout_tests::ui_toggle_switches_between_full_and_client_mode_and_persists_setting` potwierdził przełączanie Pełny ↔ Klient przełącznikiem „Tryb klienta” w lewym panelu oraz trwały zapis `client_mode` w `settings.json` (2026-12-19).
