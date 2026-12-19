# Plan UC-002

- [x] KA-05. Test `exports_active_descriptions_and_relative_pdf_names` zweryfikował dokładne sumy PDF i TXT w obiekcie files oraz zgodność listy pdfs. [ADR-0056](../../../../adr/0056-sumy-materialow.md)

- [x] KA-03. Test `full_json_preserves_source_fields_collections_links_and_legacy_rows` potwierdził równość pełnego obiektu, datę, przynależność do kolekcji, relację z książką i eksport starszego opisu.
- [x] KA-04. Test eksportu bez Katalogu przeszedł. Przegląd ścieżki UI i kolejki potwierdził zachowanie wybranego trybu po OAuth i pomijanie planowania transferu materiałów przy wysyłaniu samego JSON. Weryfikacja transferu na koncie Google pozostaje otwarta.

Wydanie z pełnym JSON: `cargo fmt --check` poprawny, 173 testy zaliczone, 10 pominiętych. Zbudowano release i sprawdzono SHA-256 kopii `A:/2/Librarian/Librarian-F195BB7E621A.exe`: `F195BB7E621A9A08E8E02CFE897B929E6FCA14F216F8202AD9BB845B0902C1F0`. Zastąpienie docelowego EXE oczekuje na zamknięcie działającej aplikacji.

- [ ] KA-01. Sprawdzić zawartość indeksu i wynik wysłania.
- [ ] KA-02. Zweryfikować kolejność operacji i porównanie skrótu przy ponowieniu.
- [x] KA-06. Rozszerzono `drive/bibliography.rs` o pełny stan Librariana (`tag_tree`, `tag_colors`, `columns`, `trash`, `shared_material_pairs`, `distinct_pairs`, `distinct_tags`, `reserved_numbers`, `history`, `visible_fields`). Testy `exports_full_librarian_state_while_keeping_android_v1_shape`, `full_json_preserves_source_fields_collections_links_and_legacy_rows` oraz `exports_active_descriptions_and_relative_pdf_names` potwierdziły zachowanie zgodności v1 z Androidem i kompletność sekcji stanu (2026-12-19). [ADR-0064](../../../../adr/0064-tryb-klienta-i-pelny-stan-json.md)

[ADR-0054](../../../../adr/0054-biblioteka-android.md)

[ADR-0055 — pełne opisy w indeksie](../../../../adr/0055-pelny-json-bibliografii.md)

KA-01. Test `exports_active_descriptions_and_relative_pdf_names` przeszedł dla lokalnego opisu, wpisu w koszu i PDF w numerowanym podfolderze. KA-02. Inspekcja kolejki potwierdziła porównanie SHA-256 i umieszczenie zmienionego indeksu na końcu. Błąd wysyłania przerywa pętlę. Transfer na docelowym koncie pozostaje do odbioru.

`cargo fmt --check` i budowanie release zakończone powodzeniem. Pełny `cargo test` z ExifTool w PATH dał 172 zaliczone i 10 pominiętych. Wdrożenie EXE oczekuje na zamknięcie uruchomionego Librarian. SHA-256 wydania Windows: `7DEB40FC22A0B74EB2AF33B8049963658532C2BAA22DA23046B3F073F74DFCEC`.
