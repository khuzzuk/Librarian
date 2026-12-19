# Plan — F-001 Biblioteka z Zotero

[Specyfikacja](spec.md) · [Plan pierwszego wydania](../../plan-pierwszego-wydania.md)

- [ ] Przygotować na testowym koncie Zotero bibliotekę wzorcową zawierającą różne typy pozycji, pola i tagi.
- [ ] Zrealizować [UC-001 Import opisów](cases/UC-001-import/plan.md).
- [ ] Zrealizować [UC-002 Przeglądanie opisów](cases/UC-002-przegladanie/plan.md).
- [ ] Po UC-002 zrealizować [UC-031 Możliwe duplikaty](cases/UC-031-mozliwe-duplikaty/plan.md).
- [ ] Po UC-031 zrealizować [UC-032 Scalanie opisów](cases/UC-032-scalanie-opisow/plan.md).
- [ ] Po UC-032 zrealizować [UC-034 Cofnięcie scalenia](cases/UC-034-cofniecie-scalenia/plan.md).
- [ ] Po UC-031 zrealizować [UC-033 Oznaczanie różnych publikacji](cases/UC-033-rozne-publikacje/plan.md).
- [ ] Zrealizować [UC-003 Ręczne odświeżenie](cases/UC-003-odswiezanie/plan.md) i sprawdzić pobranie nowej pozycji na żądanie (KA-03).
- [ ] KA-01 — Porównać listę pozycji źródłowych z opisami dostępnymi po imporcie.
- [ ] KA-02 — Porównać szczegóły każdej pozycji wzorcowej z Zotero.

Odbiór oczekuje na implementację. Powiązane decyzje obejmują [wybór Rust](../../adr/0001-rust.md) i [źródło importu](../../adr/0002-konto-zotero.md).

- [ ] KA-04 — Sprawdzić oba porządki zmian według [planu odświeżania](cases/UC-003-odswiezanie/plan.md).
- [ ] KA-05 — Zrealizować [UC-004 Eksport zmian](cases/UC-004-eksport-zmian/plan.md) i sprawdzić wynik na koncie testowym.

[Decyzja o synchronizacji](../../adr/0003-synchronizacja.md)

- [ ] KA-06 — Sprawdzić wybór pełnego opisu w obu kierunkach synchronizacji i retencję według [planu UC-005](cases/UC-005-historia-opisu/plan.md). [ADR-0004](../../adr/0004-nowsza-wersja-opisu.md)

- [ ] KA-07 — Po wdrożeniu historii i eksportu zrealizować [UC-006 Przywrócenie opisu](cases/UC-006-przywracanie/plan.md) i sprawdzić wynik na koncie testowym.

- [ ] KA-08 — Porównać drzewo po imporcie z drzewem biblioteki wzorcowej według [planu przeglądania](cases/UC-002-przegladanie/plan.md).

- [ ] KA-09 — Zrealizować i zweryfikować [UC-007 Utworzenie kolekcji](cases/UC-007-tworzenie-kolekcji/plan.md).

- [ ] KA-09 — Zrealizować i zweryfikować [UC-008 Zmiana nazwy kolekcji](cases/UC-008-zmiana-nazwy-kolekcji/plan.md).

- [ ] KA-09 — Zrealizować i zweryfikować [UC-009 Przeniesienie kolekcji](cases/UC-009-przenoszenie-kolekcji/plan.md).

- [ ] KA-10 — Zrealizować i zweryfikować [UC-010 Przypisanie dokumentu do kolekcji](cases/UC-010-przypisanie/plan.md).

- [ ] KA-10 — Zrealizować i zweryfikować [UC-011 Usunięcie przypisania do kolekcji](cases/UC-011-odpiecie/plan.md).

- [ ] KA-11 — Zrealizować i zweryfikować [UC-012 Dokumenty bez kolekcji](cases/UC-012-bez-kolekcji/plan.md).

- [ ] Po przygotowaniu tabeli zrealizować [UC-013 Wybór kolumn tabeli](cases/UC-013-kolumny-tabeli/plan.md).

- [ ] Po przygotowaniu tabeli zrealizować [UC-014 Sortowanie tabeli](cases/UC-014-sortowanie/plan.md).

- [ ] Po przygotowaniu tabeli zrealizować [UC-015 Wyszukiwanie w kolekcji](cases/UC-015-wyszukiwanie/plan.md).
- [ ] Po UC-002 i UC-015 zrealizować [UC-027 Filtrowanie publikacji według tagów](cases/UC-027-filtrowanie-tagow/plan.md).

- [ ] Sprawdzić, że import, odświeżanie i eksport opisów nie przesyłają plików PDF. [Zakres synchronizacji PDF](../../adr/0005-lokalne-pdf.md)

- [ ] Po przygotowaniu prawego panelu powiązać [UC-016 Edycja metadanych](cases/UC-016-edycja-metadanych/plan.md) z zapisem wersji i eksportem.
- [ ] Po UC-016 zrealizować [UC-028 Przypisywanie tagu do publikacji](cases/UC-028-przypisywanie-tagow/plan.md).
- [ ] Po UC-028 zrealizować [UC-029 Usuwanie tagu z zaznaczonych publikacji](cases/UC-029-usuwanie-tagu/plan.md).
- [ ] Po imporcie, odświeżaniu i obsłudze przypisywania tagów zrealizować [UC-030 Ujednolicanie pisowni tagu](cases/UC-030-ujednolicanie-tagow/plan.md).

- [ ] KA-12 — Zrealizować [UC-017 Nowy opis](cases/UC-017-nowy-opis/plan.md). Sprawdzić import, odświeżanie i eksport na koncie z biblioteką osobistą oraz grupową, a następnie wykonać próbę zapisu offline i wznowienia eksportu.

- [ ] Przeprowadzić odbiór pierwszej wersji biblioteki na [Windows 11](../../adr/0010-windows.md).

- [ ] Powiązać odświeżanie z [UC-018 Kosz po usunięciu w Zotero](cases/UC-018-kosz/plan.md).

- [ ] Zrealizować [UC-019 Usunięcie publikacji z programu](cases/UC-019-usuniecie-lokalne/plan.md) i sprawdzić oba kierunki zmian stanu kosza.

- [ ] Zrealizować [UC-020 Przywrócenie z lokalnego kosza](cases/UC-020-przywrocenie-z-kosza/plan.md).

- [ ] Zrealizować [UC-021 Rozstrzygnięcie konfliktu usunięcia z edycją](cases/UC-021-konflikt-usuniecia/plan.md).

- [ ] Po obsłudze kosza zrealizować [UC-022 Trwałe usunięcie opisu](cases/UC-022-trwale-usuniecie/plan.md).

- [ ] Po trwałym usuwaniu pojedynczej pozycji zrealizować [UC-023 Zbiorcze usuwanie](cases/UC-023-zbiorcze-usuwanie/plan.md).

- [ ] Zrealizować [UC-024 Pierwsze uruchomienie offline](cases/UC-024-start-offline/plan.md).
- [ ] KA-13 — Na Windows 11 sprawdzić polskie nazwy typów i pól różnych publikacji, polecenia, ustawienia oraz komunikaty błędów.
- [ ] Przeprowadzić próbę importu i wyszukiwania na bibliotece o skali do ok. 5000 opisów oraz z ok. 2500 lokalnych PDF-ów. Odnotować osobno liczbę opisów, liczbę PDF-ów z tekstem, czas importu i czas wyszukiwania w obu trybach.

- [ ] Zrealizować [UC-025 Nadanie nowego numeru po konflikcie](cases/UC-025-nowy-numer/plan.md).

- [ ] Zrealizować [UC-026 Powiązanie opisów tej samej publikacji](cases/UC-026-powiazanie-opisow/plan.md).

- [UC-035 Rozdziały według ISBN](cases/UC-035-rozdzialy-isbn/plan.md).

- [UC-036 Opis publikacji z AI](cases/UC-036-opis-ai/plan.md).

- [UC-037 Zapis opisu do PDF](cases/UC-037-metadane-pdf/plan.md).

- [UC-038 Import PDF-ów z folderu](cases/UC-038-folder-importowy/plan.md).

- [x] Po UC-038 zrealizować [UC-039 Przypisanie PDF-u z folderu importowego do istniejącego opisu](cases/UC-039-pdf-do-opisu/plan.md). [ADR-0061](../../adr/0061-przypisanie-pdf-do-opisu.md) — `cargo fmt --check` poprawne, 184 testy zaliczone, 0 błędów, 10 pominiętych (2026-12-09).

- [x] KA-14 — Edytor, formularze kolekcji i tagów, import, podgląd AI, rozdziały i zapis do PDF korzystają z `catalog::confirm_button`. Sprawdzono wywołania, formatowanie i testy aplikacji (136 zaliczonych, 8 pominiętych).

- [x] KA-15 — Sprawdzono użycia standardowych przycisków, małych przycisków oraz jawnych wypełnień. Paleta stanów znajduje się w `catalog::theme`, przyciski główne korzystają z `catalog::confirm_button`, a próbki kolorów tagów zachowują własne wypełnienia. Formatowanie prawidłowe, 139 testów zaliczonych, 8 pominiętych.

## Odbiór poprawek użyteczności

- [x] KA-16 — Przyciski główne i pomocnicze tej samej grupy mają jednakową wysokość i kompaktową szerokość dostosowaną do najdłuższej etykiety, również przy nieaktywnym zapisie. W Windows UI Automation widoczne są nazwy, role i fokus podstawowych elementów katalogu. Zakres obejmuje [UC-002](cases/UC-002-przegladanie/plan.md), [UC-015](cases/UC-015-wyszukiwanie/plan.md), [UC-017](cases/UC-017-nowy-opis/plan.md), [UC-019](cases/UC-019-usuniecie-lokalne/plan.md), [UC-027](cases/UC-027-filtrowanie-tagow/plan.md).

[Decyzja o dostępności Windows](../../adr/0044-dostepnosc-windows.md)

W oknie 840 × 480 Windows UI Automation udostępnił pola, przyciski i tytuły publikacji. Test `new_publication_buttons_keep_the_same_size_when_save_becomes_available` zmierzył prostokąty „Zapisz” i „Anuluj” w obu stanach formularza. Wersję okienkową zbudowano przez `cargo build --locked`. `cargo fmt --check` przeszedł, a `cargo test --locked` zakończył się wynikiem 150 zaliczonych, 0 błędów i 8 testów oznaczonych `#[ignore]`.

Wspólny rozmiar grupy akcji dotyczy również [UC-007](cases/UC-007-tworzenie-kolekcji/plan.md), [UC-008](cases/UC-008-zmiana-nazwy-kolekcji/plan.md), [UC-016](cases/UC-016-edycja-metadanych/plan.md), [UC-028](cases/UC-028-przypisywanie-tagow/plan.md).

## Usunięcie integracji z Zotero

- [x] KA-17 — Usunięto moduły, UI i zależności integracji Zotero (`zotero.rs`, `zotero/*`, `sync.rs`, `import_panel.rs`, `collision.rs`, `release_tests.rs`, `keyring`), zachowano lokalny moduł `record.rs` ze schematem `schema-pl.json` oraz pełną zgodność istniejącej bazy `biblioteka.sqlite3`. Zweryfikowano testami (`offline_edit_restores_full_history_without_zotero_outbox`, `global_unify_confirms_once_preserves_trash_and_skips_unchanged`, `move_preserves_membership_and_rejects_cycles`, `dpapi_round_trip`), `cargo fmt --check` poprawne, `cargo test` 177 zaliczonych, 0 błędów, 9 pominiętych (2026-12-19). [ADR-0063](../../adr/0063-usuniecie-zotero.md)
