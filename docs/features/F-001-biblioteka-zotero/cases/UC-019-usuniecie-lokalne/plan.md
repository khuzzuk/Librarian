# UC-019 — Plan usunięcia lokalnego

[Specyfikacja](spec.md) · [Eksport offline](../../../../adr/0008-eksport-offline.md)

- [ ] Powiązać lokalne przeniesienie do kosza z eksportem zmiany stanu pozycji.
- [ ] KA-01 — Usunąć pozycję testową z biblioteki programu, sprawdzić oba kosze oraz dostępność jej PDF-u na dysku.
- [ ] KA-02 — Powtórzyć offline i sprawdzić kosz na koncie po powrocie sieci.

## Weryfikacja implementacji

Test `sync::tests::remote_removal_and_restore_preserve_history_and_respect_file_operations` sprawdza synchronizację stanu kosza za pomocą lokalnego serwera. Uruchomienie z katalogu projektu Cargo: `cargo test sync::tests::remote_removal_and_restore_preserve_history_and_respect_file_operations`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

Test `delete_trashes_only_the_card_and_restore_reopens_the_number_issue` przechodzi od dwóch zgłoszeń przez Delete na aktywnej karcie do pustej listy. Sprawdza zachowanie drugiej publikacji i pliku PDF, a po przywróceniu sprawdza ponowne zgłoszenie obu opisów. Test `delete_shortcut_leaves_text_fields_and_dialogs_alone` sprawdza zachowanie skrótu przy edycji tekstu i w otwartym oknie.

## Wydzielenie prawej karty publikacji

[ADR-0043](../../../../adr/0043-karta-publikacji.md)

- [x] KA-03 — zaznaczyć dwa opisy, nacisnąć Delete i sprawdzić zawartość kosza po odświeżeniu.

Odbiór 2026-12-06. Przy zaznaczonych A i B oraz otwartej karcie A po naciśnięciu Delete w koszu znalazł się tylko A. Ponowny Delete w koszu zachował rekord i plik materiału. Sprawdzono w `delete_trashes_only_the_card_and_restore_reopens_the_number_issue`.

W katalogu `prototypes/biblioteka` polecenie `cargo test --locked layout_tests::publication_card` potwierdziło działanie czterech testów okna. `cargo fmt --check` zakończyło się poprawnie. W pełnym przebiegu `cargo test --locked` przeszły 143 testy, a 8 oznaczonych `#[ignore]` pominięto.

## Odbiór poprawek użyteczności

- [x] KA-04 — W bibliotece wzorcowej otwarcie „Warsztatu bibliografa” i zatwierdzenie „Indeksy” opróżnia kartę. Naciśnięcie Delete pozostawia oba opisy w bibliotece i pusty kosz. Filtr zachowuje aktywną kartę, jeśli publikacja nadal pasuje.

[Decyzja o dostępności Windows](../../../../adr/0044-dostepnosc-windows.md)

W oknie Windows wybrano „Warsztat bibliografa”, wpisano „Indeksy” i wciśnięto Enter. Pozostały jeden wynik i pusta karta. Test `applying_search_clears_a_hidden_card_before_delete` wykonał również Delete i ponownie otworzył bazę, potwierdzając pusty kosz. `delete_trashes_only_the_card_and_restore_reopens_the_number_issue` potwierdza zachowanie skrótu przy zaznaczeniu grupowym.
