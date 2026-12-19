# Plan UC-009

1. Udostępnić wyszukiwanie na karcie i w porównaniu opisów.
2. Sprawdzić tytuł, nazwy, pliki bez przypisania oraz materiały w numerowanym katalogu.
3. Porównać opis, historię i pliki po korekcie.

[Dopasowanie numerów](../../../../adr/0007-numer-katalogowy.md) · [Silnik PDF](../../../../adr/0021-silnik-pdf.md)

KA-01–03 — Test `scan_archive_then_correct_one_of_two_records` sprawdził trafienie w warstwie tekstowej PDF, w tekście pliku w podkatalogu 0043 i nazwie nienumerowanego pliku. Zmiana numeru jednego z dwóch opisów 0042 usunęła zgłoszenie powtórzenia i zapisała poprzedni opis w historii. Drugi rekord i materiał pozostały na miejscu.

- [x] KA-04 — Test `inbox_reviews_metadata_scans_isbn_and_moves_only_after_confirmation` sprawdził przeniesienie akcji do menu po imporcie PDF-u. Test `proposal_selects_editable_card_and_reevaluates_after_correction` sprawdził dostęp na karcie bez pliku.
