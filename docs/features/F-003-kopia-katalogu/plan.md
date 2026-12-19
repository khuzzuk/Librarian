# Plan F-003

- [x] KA-05. Wyniki w [planie aktualizacji](cases/UC-001-aktualizacja-drive/plan.md) i [planie publikacji](cases/UC-002-publikacja-bibliografii/plan.md). Formatowanie i kompilacja release poprawne, 174 testy zaliczone, 10 pominiętych. Wdrożono A:/2/Librarian/Librarian.exe i potwierdzono zgodność SHA-256 z wydaniem: CCAC2605A064D7C703E174715EBC3C7C62B915710B7CE650642CDA81DC13874D.

- [ ] Po UC-001 odebrać publikację indeksu dla telefonu w [UC-002](cases/UC-002-publikacja-bibliografii/plan.md).

- [x] Określić zakres w [UC-001](cases/UC-001-aktualizacja-drive/spec.md) i przyjąć [ADR-0051](../../adr/0051-kopia-drive.md).
- [x] KA-01 i KA-02 sprawdzone lokalnie klientem rclone, łącznie z nadpisaniem treści i zachowaniem ścieżki po usunięciu źródła. [Wyniki UC-001](cases/UC-001-aktualizacja-drive/plan.md)
- [ ] Odbiór na połączonym koncie Google według [scenariuszy UC-001](cases/UC-001-aktualizacja-drive/spec.md).

- [x] Sprawdzono lokalny callback OAuth z kontrolą state, migrację prywatnego profilu, stronicowanie, zachowanie pliku tylko w chmurze, wybór istniejącego ID, wznowienie od potwierdzonego bajtu i procent na pasku. Formatowanie poprawne; 170 testów zaliczonych, 10 pominiętych. Wdrożono wydanie bez klienta rclone do A:/2/Librarian, SHA-256 EXE 7579a62bf2e7ded21355396d5938991bb19bb5166b758814313b284e8f6a74a2. Logowanie i transfer na rzeczywistym koncie pozostają do odbioru z rejestracją OAuth Google. [ADR-0053](../../adr/0053-natywny-google-drive.md)

- [x] KA-06. Rozszerzono i zweryfikowano eksport pełnego stanu Librariana w [UC-002](cases/UC-002-publikacja-bibliografii/plan.md) (`exports_full_librarian_state_while_keeping_android_v1_shape`, `full_state_round_trips_into_client_sqlite_and_preserves_reader_places`). [ADR-0064](../../adr/0064-tryb-klienta-i-pelny-stan-json.md)
