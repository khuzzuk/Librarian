# UC-028 Przypisywanie tagu do publikacji

[Intencja](intent.md)

- KA-01 — Podczas dodawania tagu w prawym panelu program podpowiada nazwy z aktywnej kolekcji i wszystkich jej podkolekcji. Tag użyty wyłącznie w sąsiedniej gałęzi biblioteki nie pojawia się w podpowiedziach.
- KA-02 — Po wpisaniu nazwy nowej w całej bibliotece i naciśnięciu Enter program pyta o utworzenie tagu o podanej nazwie. Potwierdzenie tworzy tag i przypisuje go do otwartej publikacji. Anulowanie kończy operację bez utworzenia tagu ani zmiany opisu.
- KA-03 — Użytkownik może zaznaczyć kilka publikacji w tabeli i jednym poleceniem dodać ten sam tag do każdej z nich. Operacja zachowuje dotychczasowe tagi publikacji i obejmuje wyłącznie zaznaczone wiersze.
- KA-04 — Gdy użytkownik wpisze dokładną nazwę jedynego pasującego tagu spoza aktywnej gałęzi i naciśnie Enter, program od razu przypisuje ten tag do opisu.
- KA-05 — Przy tworzeniu tagu dla kilku publikacji program pyta raz o utworzenie i przypisanie, podając nazwę tagu oraz liczbę zaznaczonych opisów. Potwierdzenie przypisuje tag do całego zaznaczenia. Anulowanie pozostawia wszystkie opisy bez zmian i nie tworzy tagu.
- KA-06 — Polecenie „Dodaj tag” z menu kontekstowego tabeli pomija zaznaczone opisy, które mają już wybrany tag. Tylko faktycznie zmienione opisy trafiają do historii i eksportu.
- KA-07 — Jeśli w bibliotece istnieje jeden tag odpowiadający całej wpisanej nazwie po pominięciu wielkości liter i polskich znaków diakrytycznych, Enter przypisuje go w oryginalnej pisowni. Wpisanie „lodz” przypisuje istniejący tag „Łódź” bez tworzenia nowej nazwy.
- KA-08 — Jeśli po pominięciu wielkości liter i polskich znaków pasuje kilka istniejących nazw, program pokazuje warianty w oryginalnej pisowni. Dla wariantów proponowanych do ujednolicenia użytkownik wskazuje nazwę docelową i przechodzi do [podsumowania zmian w całej bibliotece](../UC-030-ujednolicanie-tagow/spec.md). Zatwierdzenie zapisuje również przypisanie do edytowanego opisu. Anulowanie zachowuje dotychczasowe dane.
- KA-09 — Gdy pasujące nazwy są oznaczone jako celowo różne, program przedstawia je do wyboru także przy dokładnej zgodności wpisanej pisowni. Przypisuje tag wskazany na liście i zachowuje odrębność tagów.

Zapisane zmiany podlegają zasadom [edycji metadanych](../UC-016-edycja-metadanych/spec.md).

KA-10 — Na karcie publikacji plus w wierszu tagów otwiera pole. Strzałki wybierają podpowiedź, Enter ją zapisuje. Enter bez wskazania wymaga potwierdzenia. Esc anuluje. Polecenie zbiorcze jest w menu Tagi.

KA-11 — Na karcie publikacji i w wyszukiwaniu obowiązują tagi jawne oraz obaj możliwi przodkowie. Wspólny przodek występuje raz. Przeniesienie podtagu przelicza dziedziczenie istniejących opisów. Usunięcie podtagu zachowuje jawnie nadany tag nadrzędny.

KA-12 — Po zapisie tagu pole jest puste i gotowe na kolejny tag. Escape zamyka dodawanie. Tab opuszcza pole bez zapisu roboczej nazwy i otwiera pierwsze edytowalne pole metadanych.

KA-13 — Dla wielu zaznaczonych opisów dodanie istniejącego lub nowego tagu oraz usunięcie tagu wymagają potwierdzenia. Monit podaje liczbę faktycznych zmian. Pozostałe tagi są zachowane.

KA-14 — Upuszczenie tagu na wiersz tabeli publikacji przypisuje go tylko wskazanemu opisowi. Ponowienie nie powiela tagu ani historii. Upuszczenie poza wierszem nie zapisuje przypisania. Przenoszenie między tagami nadal zmienia hierarchię.

„Potwierdź” i „Anuluj” tworzą grupę o wspólnych wymiarach, która zawija się przy braku miejsca. Obowiązuje [wspólne kryterium KA-16](../../spec.md).
