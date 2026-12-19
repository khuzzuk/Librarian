# Plan — UC-012 Dokumenty bez kolekcji

[Specyfikacja](spec.md) · [Synchronizacja](../../../../adr/0003-synchronizacja.md)

- [ ] Po imporcie, odświeżeniu i każdej lokalnej zmianie przypisań drzewo odzwierciedla aktualny stan biblioteki. Element „bez kolekcji” grupuje dokumenty na podstawie braku przypisań.
- [ ] KA-01 — Sprawdzić pustą bibliotekę, następnie zaimportować dwa nieprzypisane dokumenty i jeden w podkolekcji. Otworzyć element i porównać wyniki. Przypisać kolejno oba dokumenty i sprawdzić zniknięcie elementu. Usunąć ostatnie przypisanie w Zotero, odświeżyć i sprawdzić ponowne pojawienie się elementu.

Wyniki prób zapisano poniżej.

## Weryfikacja implementacji

Test `library::tests::offline_reopen_preserves_fixture_and_empty_library` sprawdza zestaw opisów bez przypisania po restarcie. Uruchomienie z katalogu projektu Cargo: `cargo test library::tests::offline_reopen_preserves_fixture_and_empty_library`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.

- [x] KA-02 — Test first_unfiled_record_appears_in_running_window otworzył pustą bibliotekę, zapisał pierwszy opis przez osobne połączenie SQLite i wybrał nowy element drzewa. Tabela pokazała zapisany tytuł w tej samej sesji.
