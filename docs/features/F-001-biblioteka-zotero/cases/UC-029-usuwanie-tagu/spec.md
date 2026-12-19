# UC-029 Usuwanie tagu z zaznaczonych publikacji

[Intencja](intent.md)

- KA-01 — Po zaznaczeniu publikacji i kliknięciu prawym przyciskiem w zaznaczenie menu tabeli zawiera „Usuń tag z zaznaczonych publikacji” obok „Dodaj tag”.
- KA-02 — Po wykonaniu polecenia wybrany tag znika z zaznaczonych opisów, które go miały. Pozostałe tagi i przypisania poza zaznaczeniem są zachowane. Zmiany podlegają zasadom [edycji metadanych](../UC-016-edycja-metadanych/spec.md).
- KA-03 — Lista obejmuje każdy tag występujący w co najmniej jednej zaznaczonej publikacji. Przy nazwie podaje liczbę zaznaczonych publikacji z tagiem oraz liczbę wszystkich zaznaczonych, np. „ceramika (2 z 5)”.
- KA-04 — Po wyborze tagu program raz pyta o potwierdzenie, podając nazwę i liczbę opisów, z których usunie przypisanie. Potwierdzenie wykonuje operację dla tej grupy. Anulowanie zachowuje wszystkie przypisania.

Po najechaniu na tag w edytowalnym opisie pojawia się ×. Kliknięcie usuwa to przypisanie z bieżącej publikacji, zapisuje historię i kolejkuje eksport.

KA-05 — Menu tagu w tabeli i na karcie otwiera potwierdzenie usunięcia z biblioteki. Monit podaje nazwę i liczbę opisów z bezpośrednim przypisaniem, również w koszu. Anulowanie zachowuje dane. Zatwierdzenie usuwa przypisania, kolor i wpis w hierarchii. Dzieci przechodzą o poziom wyżej. Zmiana zapisuje się atomowo.
