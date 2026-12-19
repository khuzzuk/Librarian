# UC-023 — Plan zbiorczego usuwania

[Specyfikacja](spec.md) · [ADR-0012](../../../../adr/0012-trwale-usuniecie.md)

- [ ] Powiązać oba polecenia z przebiegiem trwałego usunięcia każdej objętej pozycji.
- [ ] KA-01 — Z trzech opisów testowych w koszu zaznaczyć dwa. Po synchronizacji sprawdzić oba kosze, rezerwacje numerów oraz materiały objętych i pominiętych pozycji.
- [ ] KA-02 — Użyć polecenia „Opróżnij kosz”, sprawdzić zawartość obu koszy i bin oraz dostępność publikacji z aktywnej biblioteki.

- [ ] KA-03 — Dla obu poleceń porównać liczby z przygotowanym zbiorem i sprawdzić, że jedno zatwierdzenie obejmuje cały wskazany zakres.

- [ ] KA-04 — Zablokować plik jednej z trzech publikacji testowych w Windows 11. Sprawdzić, że dwie pozostałe zostały usunięte z obu koszy. Zwolnić blokadę, ponowić próbę i sprawdzić kompletność materiałów bez dodatkowych kopii.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test file_view::tests::group_purge` przygotowuje podsumowanie dla dwóch publikacji i dwóch plików, pomija powtórzenie ID oraz zgłasza nieistniejącą pozycję. Konflikt ścieżki jednej publikacji zachowuje jej plik i wpis do ponowienia, podczas gdy druga trafia do bin. Po zwolnieniu ścieżki wznowienie kończy próbę (część KA-01, KA-03 i KA-04).

Wspólny odbiór obejmuje oba polecenia w oknie, liczby widoczne w potwierdzeniu, sprawdzenie aktywnej biblioteki i kosza po synchronizacji.
