# UC-030 Ujednolicanie pisowni tagu

[Intencja](intent.md)

- KA-01 — Po imporcie i po odświeżeniu program wykrywa grupy wariantów różniących się wielkością liter lub polskimi znakami. Nazwy są widoczne w oryginalnej pisowni. Wykrycie grupy pozostawia decyzję o zmianie użytkownikowi.
- KA-02 — Po wybraniu pisowni z listy lub podczas [przypisywania tagu](../UC-028-przypisywanie-tagow/spec.md) użytkownik widzi przed zapisem zastępowane nazwy, nazwę docelową oraz liczbę różnych publikacji, których opis ulegnie zmianie. Może zatwierdzić operację albo ją anulować.
- KA-03 — Potwierdzenie ujednolica przypisania w całej bibliotece osobistej, także poza aktywną kolekcją, w publikacjach bez kolekcji i w koszu. Licznik zmian obejmuje również zmieniane opisy w koszu. Po zmianie ich tagów opisy nadal są w koszu. Opis z kilkoma wariantami otrzymuje jedno przypisanie wybranej nazwy. Anulowanie zachowuje dotychczasowe przypisania.
- KA-04 — Gdy po imporcie lub odświeżeniu są grupy do przejrzenia, program pokazuje komunikat z ich liczbą. Użytkownik otwiera listę przyciskiem „Przejrzyj”.
- KA-05 — Użytkownik może oznaczyć parę nazw jako celowo różne. Program zachowuje oba tagi i przy kolejnych odświeżeniach pomija tę parę. Jeśli to była jedyna propozycja, komunikat się nie pojawia.
- KA-06 — Użytkownik może cofnąć oznaczenie pary jako celowo różnej. Przy kolejnym wykrywaniu obie istniejące nazwy ponownie kwalifikują się do propozycji ujednolicenia. Samo cofnięcie zachowuje przypisania.
- KA-07 — Gdy pojawi się trzeci wariant wcześniej rozróżnionej pary, program pozwala połączyć go z dowolnym z dwóch tagów lub zachować jako osobny. Pierwotna para pozostaje rozdzielona. Połączenie podlega podsumowaniu i potwierdzeniu z KA-02.
- KA-08 — Menu panelu tagów pozwala otworzyć listę par oznaczonych jako celowo różne także przy braku nowych propozycji.
- KA-09 — Przy każdej pisowni na liście wariantów widnieje liczba różnych publikacji z tym wariantem w całej bibliotece, łącznie z koszem. Publikacja z dwiema pisowniami liczy się raz przy każdej z nich.
- KA-10 — Przed zatwierdzeniem użytkownik może rozwinąć podsumowanie i zobaczyć tytuły wszystkich publikacji, których przypisania ulegną zmianie. Każda publikacja ma jeden wiersz, a pozycje w koszu mają widoczne oznaczenie.

Zmienione opisy podlegają zasadom [historii](../UC-005-historia-opisu/spec.md) i [eksportu](../UC-004-eksport-zmian/spec.md).

Zmiana nazwy z menu kontekstowego wymaga zapisu i obejmuje wszystkie przypisania, kolor i pozycję w drzewie. Kolizja nazw i anulowanie pozostawiają dane bez zmian.

KA-11 — Otwarcie polecenia Edytuj tag ustawia fokus w polu i zaznacza całą nazwę. Wpisanie tekstu zastępuje zaznaczenie, a Enter zapisuje poprawną nazwę.
