# UC-028 Plan przypisywania tagu

[Specyfikacja](spec.md) · [Plan edycji metadanych](../UC-016-edycja-metadanych/plan.md) · [ADR o synchronizacji](../../../../adr/0003-synchronizacja.md)

- [ ] KA-01 — Powiązać podpowiedzi z aktywną kolekcją. W dwóch sąsiednich kolekcjach przygotować tagi „mapa Polski” i „mapa Europy”. Otworzyć opis w pierwszej i wpisać „mapa”. W podkolekcji pierwszej kolekcji dodać opis z tagiem „mapa miasta”. Sprawdzić, że w kolekcji nadrzędnej podpowiedzi obejmują „mapa Polski” i „mapa miasta”, a pomijają „mapa Europy”.
- [ ] KA-02 — Dodać potwierdzenie przed zapisem nowej nazwy. Wpisać nieużywaną nazwę, nacisnąć Enter i anulować. Sprawdzić opis oraz brak nowej nazwy w podpowiedziach. Powtórzyć i potwierdzić, a następnie sprawdzić przypisanie w ponownie otwartym opisie.
- [ ] KA-03 — Połączyć polecenie dodania tagu z zaznaczeniem w tabeli. Z trzech opisów zaznaczyć dwa, przypisać istniejący tag i ponownie otworzyć każdy opis. Sprawdzić dodanie tagu do obu zaznaczonych, zachowanie wcześniejszych tagów i stan trzeciego opisu.
- [ ] KA-04 — Przy zatwierdzaniu nazwy sprawdzić jej istnienie w całej bibliotece. W pierwszej kolekcji ręcznie wpisać „mapa Europy” i nacisnąć Enter. Sprawdzić natychmiastowe przypisanie tagu bez pytania o utworzenie.
- [ ] KA-05 — Dodać wspólne potwierdzenie dla zaznaczenia. Z trzech opisów wybrać dwa i wpisać nieużywaną nazwę. Sprawdzić nazwę i liczbę 2 w pytaniu, anulować i sprawdzić brak nowego tagu. Powtórzyć i potwierdzić raz. Sprawdzić przypisanie tylko do dwóch wybranych opisów bez dalszych pytań.
- [ ] KA-06 — W menu tabeli dodać „Dodaj tag”. Zaznaczyć dwa opisy, z których jeden ma już „Łódź”. Po przypisaniu porównać tagi, historię i zmiany oczekujące na eksport. Powtórzenie operacji powinno pominąć oba opisy.
- [ ] KA-07 — Rozpoznawać istniejący tag po całej nazwie. Przy jedynym pasującym tagu „Łódź” wpisać „lodz”, nacisnąć Enter i sprawdzić nazwę „Łódź” w opisie oraz brak pytania o utworzenie.
- [ ] KA-08 — Przygotować opisy z tagami „Łódź” i „Lodz”. W trzecim wpisać „lodz”, nacisnąć Enter i sprawdzić, że oba warianty są do wyboru. Anulować i porównać opisy ze stanem początkowym. Powtórzyć, wybrać „Łódź”, zatwierdzić podsumowanie i sprawdzić przypisanie wybranej nazwy zgodnie z [UC-030](../UC-030-ujednolicanie-tagow/plan.md).
- [ ] KA-09 — Oznaczyć „Łódź” i „Lodz” jako celowo różne. Wpisać dokładnie „Lodz”, wybrać z listy „Łódź” i sprawdzić, że opis otrzymał „Łódź”, a w bibliotece pozostały obie nazwy.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test tag_edit::tests` sprawdza anulowanie nowej nazwy i zbiorcze przypisanie do wskazanych opisów, pomijanie niezmienionych rekordów, wybór wariantu i ochronę celowo odróżnionych nazw (część KA-02, KA-03 i KA-05–KA-09).

Odbiór w oknie obejmuje podpowiedzi dla gałęzi, wywołanie z menu, klawisz Enter i pokazanie właściwej nazwy oraz liczby opisów przed potwierdzeniem.

KA-10 — Sprawdzić obsługę klawiatury, potwierdzenie i brak zapisu przy anulowaniu.
Odbiór KA-10 — arrows_accept_a_suggestion_and_plain_enter_waits_for_confirmation sprawdził dwie strzałki, Enter i anulowanie potwierdzenia. Formatowanie poprawne, 101 testów offline przeszło.

KA-11 — Sprawdzić kartę z dwoma podtagami, przeniesienie gałęzi i zachowanie tagu przypisanego bezpośrednio.
Odbiór KA-11 — card_tracks_inherited_tags_after_reparenting sprawdził renderowanie dwóch podtagów, jeden wspólny nadtag, zmianę gałęzi i tag bezpośredni. 105 testów offline przeszło.

KA-12 — Sprawdzić kolejne przypisanie po Enterze, anulowanie i przejście do metadanych klawiszem Tab.
Test widgetu egui sprawdził kolejne wpisywanie, potwierdzenie, Escape oraz sygnał przejścia przez Tab. cargo fmt --check i cargo test --offline zakończone poprawnie (106 testów zaliczonych, 6 pominiętych).

KA-13 — Dodać tag obecny tylko w części zaznaczenia, sprawdzić podaną liczbę, anulować i ponowić. Zweryfikować także usuwanie.
Test new_name_and_remove_only_change_confirmed_selection sprawdził monit dla istniejącego tagu przy jednej zmianie na dwa zaznaczenia, anulowanie, nadanie nowego i usunięcie tagu. 107 testów zaliczonych, 6 pominiętych.

KA-14 — Przeciągnąć tag nad publikację, sprawdzić podświetlenie i zapis po upuszczeniu. Ponowić i sprawdzić historię oraz pozostałe publikacje.
Test drag_tag_from_sidebar_to_one_publication przeciągnął tag bibliografia z lewej tabeli na Reading across collections. Sprawdził zapis przypisania, zachowanie wcześniejszego tagu, pojedynczy wpis historii po powtórzeniu i historię pozostałych publikacji. cargo fmt --check poprawne, 113 testów zaliczonych, 6 pominiętych.

Układ akcji sprawdzono w implementacji grupy przycisków i w pełnym zestawie testów. Wynik pomiaru wspólnego rozmiaru oraz zakres odbioru okna Windows opisuje [plan funkcji](../../plan.md).
