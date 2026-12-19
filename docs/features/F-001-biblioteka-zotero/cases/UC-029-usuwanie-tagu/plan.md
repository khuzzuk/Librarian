# UC-029 Plan usuwania tagu

[Specyfikacja](spec.md) · [Dodawanie tagu w menu tabeli](../UC-028-przypisywanie-tagow/plan.md) · [Synchronizacja](../../../../adr/0003-synchronizacja.md)

- [ ] KA-01 — Dodać polecenie do menu zaznaczenia. Zaznaczyć dwa z trzech opisów, otworzyć menu prawym przyciskiem i sprawdzić obecność obu poleceń.
- [ ] KA-02 — Powiązać usunięcie przypisania z zapisem zmienionych opisów. Nadać wszystkim trzem opisom tagi „mapa” i „Polska”. Usunąć „mapa” z dwóch zaznaczonych. Sprawdzić tag „Polska” we wszystkich trzech i „mapa” wyłącznie w trzecim. Porównać wynik po eksporcie z kontem testowym.
- [ ] KA-03 — Zaznaczyć pięć publikacji, w tym dwie z tagiem „ceramika”. Sprawdzić pozycję „ceramika (2 z 5)” oraz brak tagu występującego wyłącznie poza zaznaczeniem.
- [ ] KA-04 — Wybrać „ceramika” i sprawdzić jedno pytanie o usunięcie z dwóch opisów. Anulować i ponownie sprawdzić licznik. Powtórzyć, potwierdzić i porównać wszystkie pięć opisów. Sprawdzić usunięcie tagu z dokładnie dwóch bez kolejnych pytań.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test tag_edit::tests::new_name_and_remove` potwierdza licznik dwóch przypisań wśród trzech zaznaczonych opisów. Po zatwierdzeniu usuwa wyłącznie wskazany tag, zachowuje pozostałe przypisania i historię niezmienionego opisu (część KA-02–KA-04).

Wspólny odbiór obejmuje wejście z menu kontekstowego, anulowanie, tekst pytania i sprawdzenie przypisań po synchronizacji.

Test `card_tags_filter_and_remove_without_resizing_the_card` sprawdza górne wyszukiwanie, licznik po kliknięciu tagu, wymiary karty przy długim tytule, wysokość znaczników i usunięcie pojedynczego przypisania przez × wraz z historią.

KA-05 — Sprawdzić anulowanie, usunięcie rodzica i tagu bez opisów oraz zachowanie podtagów i innych przypisań.
Test delete_tag_requires_confirmation_and_preserves_descendants sprawdził liczbę przypisań, anulowanie, usunięcie koloru i przypisań po potwierdzeniu, przeniesienie dzieci oraz usunięcie rodzica bez przypisań. cargo fmt --check poprawne, 112 testów zaliczonych, 6 pominiętych.
