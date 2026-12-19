# UC-023 — Specyfikacja zbiorczego usuwania

[Intencja](intent.md)

- KA-01 — Usuwanie zaznaczonych pozycji obejmuje tylko wybrane opisy z kosza.
- KA-02 — Polecenie „Opróżnij kosz” obejmuje wszystkie opisy znajdujące się w koszu w chwili uruchomienia operacji.

Dla każdego objętego opisu obowiązują [reguły trwałego usunięcia](../UC-022-trwale-usuniecie/spec.md), w tym przeniesienie materiałów do bin i zachowanie rezerwacji numeru.

- KA-03 — Usunięcie zaznaczenia i opróżnienie kosza pokazują po jednym zbiorczym potwierdzeniu zgodnym z KA-08 przypadku UC-022.

- KA-04 — Jeśli Windows blokuje przeniesienie materiału, jego opis pozostaje w obu koszach do ponowienia. Pozostałe pozycje są przetwarzane niezależnie. Ponowienie uwzględnia materiały tej publikacji już przeniesione do bin.
