# Plan — UC-002 Pobieranie na żądanie i otwieranie materiałów

[Specyfikacja](spec.md) · [ADR-0064](../../../../adr/0064-tryb-klienta-i-pelny-stan-json.md) · [ADR-0058](../../../../adr/0058-lokalna-lektura-android.md)

## Kroki implementacji

- [x] Dodano lokalny cache `Data/ClientCache` ze sprawdzaniem SHA-256 i atomową publikacją plików (`<sha256>.pdf` oraz `attachments/<sha256><ext>`).
- [x] Dodano pobieranie pliku na żądanie z `Librarian/Katalog/<ścieżka>` wyłącznie żądaniami `GET`, z postępem i walidacją segmentów ścieżki.
- [x] Zintegrowano listę załączników na karcie publikacji (`ClientView::item_links`) i akcję otwierania z tabeli (`ClientView::open_item` / `chooser`) z wbudowanym czytnikiem PDF (`reader::Reader`) oraz systemowym otwieraniem plików Windows.

## Weryfikacja kryteriów

- [x] KA-01 — Test `client::tests::downloads_only_with_get_verifies_sha256_and_uses_local_cache` potwierdził pobranie PDF i TXT z `Librarian/Katalog/...` wyłącznie metodą `GET`, poprawność ścieżek w `ClientCache` oraz weryfikację SHA-256 (2026-12-19).
- [x] KA-02 — Ten sam test potwierdził brak żądania sieciowego przy ponownym otwarciu tej samej sumy SHA-256 (lokalny cache) (2026-12-19).
- [x] KA-03 — Test `client::tests::rejects_checksum_mismatch_and_path_traversal` potwierdził odrzucenie niezgodnej sumy SHA-256 i ścieżek z `..` / `\` bez zapisu uszkodzonego pliku w cache (2026-12-19).
- [x] KA-04 — Test `layout_tests::client_mode_is_strictly_read_only_and_distinguishes_cached_materials` potwierdził przełączenie etykiety z „Pobierz PDF” na „Otwórz PDF” po zapisaniu pliku w `ClientCache` (2026-12-19).
