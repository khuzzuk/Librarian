# UC-017 — Plan tworzenia opisu

[Specyfikacja](spec.md) · [Eksport offline](../../../../adr/0008-eksport-offline.md)

- [ ] Udostępnić tworzenie opisu z aktywnego widoku, sprawdzanie typu i tytułu oraz automatyczne wypełnienie pola numeru według uzgodnionych reguł.
- [ ] KA-01 — Utworzyć opis offline, ponownie otworzyć bibliotekę i porównać metadane z wpisanymi.
- [ ] KA-02 — Przywrócić połączenie. Zasymulować utratę potwierdzenia po zapisie na koncie i ponowienie eksportu. Sprawdzić obecność dokładnie jednej pozycji.
- [ ] KA-03 — Sprawdzić zapis z samym tytułem, z samym typem oraz z oboma polami. Tylko ostatnia próba tworzy publikację.
- [ ] KA-04 — Utworzyć pozycję z podkolekcji i sprawdzić jej bezpośrednie przypisanie. Powtórzyć z widoku „bez kolekcji” i sprawdzić pustą listę przypisań.
- [ ] KA-05 — W bibliotece z numerami 0001 i 0002 oraz bez innych materiałów rozpocząć opis offline. Sprawdzić wartość 0003 oraz oznaczenie przy polu. Po zapisie i eksporcie porównać numer na koncie z wartością lokalną.

- [ ] KA-06 — Przy opisach 0001 i 0003 oraz pustym katalogu materiałów sprawdzić, że formularz pokazuje 0004.
- [ ] KA-07 — Powtórzyć próbę po dodaniu 0004.pdf bez opisu. Sprawdzić komunikat z nazwą pliku i wykluczenie 0004 z przydziału.
- [ ] KA-08 — Przed zapisaniem nowego opisu spróbować zmienić numer przez wpisanie i wklejenie tekstu. Sprawdzić zachowanie wartości i jej dyskretnego oznaczenia.

[Decyzja o przydziale numerów](../../../../adr/0009-przydzial-numerow.md)

- [ ] KA-09 — Przy najwyższym numerze opisu 0003 i pliku 0004.pdf zapisać nowy opis. Sprawdzić numer 0005 oraz obecność zgłoszenia dotyczącego 0004.pdf.

- [ ] KA-10 — Przy najwyższym numerze aktywnym 0041 i opisie 0042 w koszu bez pliku utworzyć opis i sprawdzić numer 0043. [Reguły kosza](../../../../adr/0011-reguly-kosza.md)

- [ ] KA-11 — Sprawdzić przydział kolejnego numeru według próby KA-04 w [planie trwałego usunięcia](../UC-022-trwale-usuniecie/plan.md).

## Weryfikacja implementacji

Test `changes::tests::offline_edit_restores_full_history_and_queues_once` tworzy książkę offline, sprawdza edycję i ponowne otwarcie opisu. Uruchomienie z katalogu projektu Cargo: `cargo test changes::tests::offline_edit_restores_full_history_and_queues_once`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

- [x] KA-05 — Formularz wskazuje pole zapisu na podstawie schematu Zotero. Dla typu bez pola archiwum zapisuje cztery cyfry na początku abstraktu zgodnie z [ADR-0024](../../../../adr/0024-numer-w-abstrakcie.md). Funkcje `catalog_field` i `set_catalog_number` w `changes.rs` obsługują tworzenie opisu, zmianę numeru przy kolizji oraz zachowanie numeru po scaleniu.
- [x] Test `abstract_numbers_round_trip_for_all_twelve_types` tworzy 12 różnych typów publikacji, w tym opis dla zastanego pliku. Sprawdza dane odesłane przez symulator, dopasowanie numerów po pobraniu oraz ponowne otwarcie SQLite. Test `renumber_preserves_abstract_and_merge_preserves_a_leading_year` sprawdza zamianę samego prefiksu i zachowanie początkowych cyfr należących do treści przejętej z książki.

- [x] KA-12 sprawdzone przez `all_bibliographic_types_round_trip` w editor.rs dla 37 typów, ich pól i ról.

## Odbiór poprawek użyteczności

- [x] KA-13 — Po utworzeniu opisu okno wskazuje nowy wiersz jako jedyne zaznaczenie, przewija do niego tabelę i otwiera kartę, także gdy dotychczasowe kryteria ukryłyby rekord. Przyciski „Zapisz” i „Anuluj” zajmują równą wysokość i szerokość.

[Decyzja o dostępności Windows](../../../../adr/0044-dostepnosc-windows.md)

W pustej bibliotece Windows wybrano artykuł z czasopisma i zapisano tytuł „Próba odbiorowa katalogu”. Tabela natychmiast pokazała wyróżniony wiersz, a karta właściwy tytuł. Test `saving_a_new_record_reveals_it_after_a_conflicting_search` potwierdza wyczyszczenie sprzecznych kryteriów i przewinięcie do nowego wiersza w dłuższej tabeli. Test `new_publication_buttons_keep_the_same_size_when_save_becomes_available` mierzy oba przyciski przed uzupełnieniem formularza i po nim.
