# UC-018 — Plan obsługi kosza

[Specyfikacja](spec.md) · [Synchronizacja](../../../../adr/0003-synchronizacja.md)

- [ ] Obsłużyć potwierdzone usunięcie podczas odświeżania i pokazać jego źródło przy opisie w koszu.
- [ ] KA-01 — W bibliotece testowej usunąć jedną publikację, drugą jedynie odpiąć od kolekcji. Odświeżyć i sprawdzić zawartość aktywnej biblioteki, kosza i oznaczenie pierwszej pozycji.
- [ ] KA-02 — Ponowić odświeżenie, policzyć wpisy w koszu i sprawdzić lokalny plik publikacji.

- [ ] KA-03 — Przywrócić pozycję na koncie, odświeżyć dwa razy i sprawdzić jeden aktywny opis oraz brak wpisu w koszu.

## Weryfikacja implementacji

Test `sync::tests::remote_removal_and_restore_preserve_history_and_respect_file_operations` sprawdza odświeżenie przy zdalnym usunięciu i przywróceniu. Uruchomienie z katalogu projektu Cargo: `cargo test sync::tests::remote_removal_and_restore_preserve_history_and_respect_file_operations`. Odbiór interakcji na pulpicie Windows 11 pozostaje do wspólnego przejścia.
