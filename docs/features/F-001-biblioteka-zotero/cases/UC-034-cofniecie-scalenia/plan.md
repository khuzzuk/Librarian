# UC-034 Plan cofnięcia scalenia

[Specyfikacja](spec.md) · [Plan scalenia](../UC-032-scalanie-opisow/plan.md) · [ADR o odwracalnym scaleniu](../../../../adr/0014-wygasniecie-cofniecia-scalenia.md)

- [ ] KA-01 — Udostępnić polecenie dla scalonej pozycji w koszu. Porównać dostępność przed i po trwałym usunięciu na danych testowych.
- [ ] KA-02 — Zapisać stan obu opisów i sumy kontrolne plików, scalić i cofnąć. Porównać klucze, metadane, przypisania i pliki z danymi początkowymi. Sprawdzić wynik eksportu po ponownym połączeniu.
- [ ] KA-03 — Po restarcie i potwierdzeniu eksportu sprawdzić dostępność cofnięcia. Zapisać pierwszą poprawkę tytułu, sprawdzić niedostępność polecenia również po restarcie. Powtórzyć z poprawką pobraną z Zotero.
- [ ] KA-04 — Przy nieedytowanym opisie zająć dawną nazwę 0456.pdf obcym plikiem. Sprawdzić propozycję 0456a.pdf i anulować. Porównać opisy i pliki. Ponowić, zaakceptować wariant i sprawdzić zawartość obu plików oraz przypisanie odzyskanego pliku.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test file_view::tests::merge_chooses_identity` po ponownym otwarciu biblioteki przygotowuje cofnięcie, rozpoznaje zajętą dawną nazwę i pokazuje proponowany wariant. Po wykonaniu operacji porównuje zawartość obu plików, przywrócony tytuł i stan kosza (część KA-02 i KA-04).

Wspólny odbiór obejmuje dostępność polecenia w koszu, anulowanie kolizji w oknie, wygaśnięcie cofnięcia po poprawce lokalnej i zdalnej oraz stan opisów po synchronizacji.
