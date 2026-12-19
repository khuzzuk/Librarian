# Plan — UC-037 Zapis opisu do PDF

[Specyfikacja](spec.md) · [ADR-0036](../../../../adr/0036-zapis-metadanych-pdf.md)

- [x] KA-01 i KA-02 — Test interfejsu `chapter_pdf_requires_source_and_writes_only_after_confirmation` otwiera formularz dla wspólnego PDF-u, próbuje zatwierdzić zapis przed wyborem, wybiera tekst i anuluje. Po ponownym otwarciu wybiera książkę, zatwierdza i odczytuje jej tytuł z PDF-u przez Poppler.
- [x] KA-03 i KA-04 — Test `writes_verified_unicode_info_and_xmp_and_rejects_stale_preview` odczytuje zapisane Info i XMP z pliku o polskiej nazwie. Sprawdza kolejność autorów, tagi, zachowanie autora przy zmianie samego tytułu, liczbę stron i odrzucenie zapisu po zewnętrznej zmianie PDF-u.

Sprawdzić podgląd książki, zapis kompletnych danych i wspólny plik w grupie. [ADR-0045](../../../../adr/0045-pelny-opis-pdf.md)

- [x] KA-02 i KA-05 — chapter_pdf_uses_parent_and_writes_only_after_confirmation sprawdził wybór książki, anulowanie i zapis. writes_verified_unicode_info_and_xmp_and_rejects_stale_preview porównał cały rekord JSON po odczycie pliku przez ExifTool oraz osobne pola typu, ISBN, DOI, wydawcy i języka podczas weryfikacji zapisu.
- [x] KA-06 — selected_pdfs_write_once_and_reader_follows_active_file zaznaczył trzy opisy, zatwierdził dwa różne PDF-y, sprawdził oba raporty i odczytał właściwe tytuły. Pełny przebieg: 155 zaliczonych, 8 pominiętych; cargo fmt --check poprawne.

Sprawdzić KA-07 po rzeczywistym zapisie pliku.

- [x] KA-07 — chapter_pdf_uses_parent_and_writes_only_after_confirmation zapisał opis książki do wspólnego PDF-u i sprawdził pojawienie się sekcji opisu w pasku. Obie ścieżki zapisu odświeżają odczyt zachowując ścieżkę wybranego pliku.
