# UC-006 — Specyfikacja przywracania

[Intencja](intent.md)

Użytkownik otwiera [historię opisu](../UC-005-historia-opisu/spec.md), wybiera zachowaną wersję i uruchamia przywracanie.

- KA-01 — Wybrane pola i tagi razem tworzą nową bieżącą wersję tej samej publikacji. Czasem zmiany jest moment przywrócenia.
- KA-02 — Dotychczasowy opis bieżący przechodzi do historii. Obowiązuje limit pięciu poprzednich wersji.
- KA-03 — Przywrócenie uruchamia [eksport](../UC-004-eksport-zmian/spec.md). Po udanym eksporcie przy braku konkurencyjnej zmiany ta sama pozycja w Zotero ma przywrócony opis.

Przy pustej historii brak wersji do wyboru. Przy konflikcie eksportu obowiązuje reguła nowszego opisu. Obsługa braku połączenia pozostaje wspólnym zagadnieniem eksportu.
