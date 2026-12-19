# UC-027 Filtrowanie publikacji według tagów

[Intencja](intent.md)

Użytkownik otwiera widok biblioteki, wybiera tagi pod drzewem kolekcji i odczytuje pasujące publikacje w tabeli. Jeśli żadna publikacja nie spełnia warunków, tabela wyników jest pusta.

- KA-01 — Po wybraniu kolekcji lista pod drzewem zawiera tagi publikacji z tej kolekcji i wszystkich jej podkolekcji. W widoku „Cała biblioteka” obejmuje tagi z całej biblioteki, w tym z publikacji bez kolekcji.
- KA-02 — Po wybraniu kilku tagów każdy wynik ma wszystkie wybrane tagi i należy do aktywnego zakresu.
- KA-03 — Gdy użytkownik wybierze tagi i zatwierdzi zapytanie klawiszem Enter, tabela pokazuje publikacje spełniające jednocześnie filtr tagów i warunki [wyszukiwania](../UC-015-wyszukiwanie/spec.md).
- KA-04 — Zmiana kolekcji, w tym przejście do widoku „Cała biblioteka” lub z niego, usuwa zaznaczenie wszystkich tagów i czyści wyszukiwanie zgodnie z UC-015. Tabela pokazuje pełną zawartość nowego zakresu.
- KA-05 — Przycisk „Wyczyść tagi” usuwa wszystkie zaznaczenia tagów. Zachowuje tekst w polu wyszukiwania i ostatnie zatwierdzone zapytanie. Tabela od razu pokazuje wyniki tego zapytania w aktywnym zakresie lub cały zakres przy braku zapytania. Przycisk pozostaje dostępny przy aktywnym filtrze także wtedy, gdy wyników jest zero.
- KA-06 — Przy pustym polu wyszukiwania tagów lista pod drzewem pokazuje dokładnie tagi przypisane publikacjom w bieżących wynikach. Po zmianie filtra lub zatwierdzeniu zapytania lista odpowiada nowej zawartości tabeli. Przy zerze wyników lista tagów jest pusta.
- KA-07 — Obok każdego tagu widnieje liczba różnych publikacji z tym tagiem w aktualnych wynikach, np. „Polska (12)”. Liczniki aktualizują się wraz z wynikami.
- KA-08 — Lista tagów jest domyślnie uporządkowana alfabetycznie według nazw.
- KA-09 — Wpisywanie nazwy w polu nad listą na bieżąco zawęża widoczne tagi. Tabela publikacji i zaznaczenia pozostają takie jak przed wpisaniem tekstu. Wybranie znalezionego tagu stosuje filtr z KA-02. Opróżnienie pola przywraca listę z KA-06.
- KA-10 — Pole nad listą dopasowuje ciąg znaków w dowolnym miejscu nazwy tagu. Wpisanie „hist” pokazuje zarówno „historia”, jak i „prehistoria”.
- KA-11 — Dopasowanie nazw ignoruje wielkość liter i polskie znaki diakrytyczne. Po wpisaniu „lodz” lista pokazuje tag „Łódź” w jego oryginalnej pisowni.
- KA-12 — Po wybraniu znalezionego tagu program zaznacza go, opróżnia pole wyszukiwania tagów i pokazuje wszystkie tagi z nowych wyników. Zachowuje wcześniej wybrane tagi i zapytanie o publikacje.

Przycisk „Wyczyść tagi” pojawia się po prawej stronie nagłówka „Tagi”. Włączenie filtra zachowuje położenie pola wyszukiwania i początku listy.

Lista zajmuje dostępną szerokość lewego panelu.

KA-10 — Przyciski tagów zajmują jedną lub więcej kolumn zależnie od szerokości. Nazwa, kolor i liczba publikacji obsługują trzy kliknięcia: rosnąco, malejąco i domyślnie. Kolor można ustawić i usunąć.

KA-11 zastępuje układ KA-10: jeden tag zajmuje jeden wiersz z osobnymi komórkami Nazwa, Kolor i Liczba. Nagłówki sortują w trzech krokach i pozostają ponad przewijaną listą.

KA-12 — Każdy tag może mieć jednego rodzica i wiele dzieci do trzech poziomów łącznie. Można utworzyć lub przenieść podtag i odłączyć go. Filtr rodzica oraz licznik uwzględniają potomków, każdą publikację jednokrotnie. Sortowanie porządkuje rodzeństwo. Paleta otrzymuje sześć nowych barw.

KA-13 — Kliknięcie wolnej części dowolnej komórki przełącza filtr wiersza. Strzałka drzewa i próbka koloru działają niezależnie. Użytkownik może zmieniać kolejność i proporcje kolumn. settings.json odtwarza układ, sortowanie, filtr nazwy, zaznaczenia i zwinięte gałęzie.

KA-14 — Przytrzymanie lewego przycisku na wierszu i przeciągnięcie go nad inny wskazuje docelowego rodzica. Dopiero upuszczenie przenosi gałąź. Upuszczenie poza tabelą, na siebie, na potomka lub z przekroczeniem trzech poziomów zachowuje hierarchię. Gest przeciągania zachowuje zaznaczenie filtrów.

KA-15 — Na przewijanej tabeli przeciągnięcie wiersza lewym przyciskiem utrzymuje pozycję listy. Kółko myszy i pasek przewijania nadal przewijają tabelę.

KA-16 — Przy tagu z podtagami program rysuje strzałkę w prawo dla zamkniętej gałęzi i w dół dla otwartej. Ikona jest niezależna od zestawu znaków czcionki, zachowuje stały rozmiar i ma opis działania.

KA-17 — Na każdym poziomie hierarchii wiersz rezerwuje jednakowe miejsce na strzałkę. Przycisk tagu zaczyna się w tym samym miejscu dla grupy i liścia. Wcięcie wskazuje poziom zagnieżdżenia.

KA-18 — Paleta oraz sortowanie rodzeństwa w kolumnie Kolor stosują wspólną kolejność odcieni. Drugi klik odwraca kierunek, trzeci przywraca kolejność domyślną. Przypisane wcześniej kolory zachowują swoje identyfikatory.

KA-19 — Kliknięcie nazwy tagu na karcie dodaje tag do filtrów bieżącego zakresu. W widokach problemów i duplikatów program przechodzi do całej biblioteki (do kosza dla publikacji w koszu), czyści poprzednie wyszukiwanie i filtruje po klikniętym tagu.

- KA-20 — Przy szerokości okna 840 punktów nagłówki „Nazwa”, „Kolor” i „Liczba” są czytelne, także po zmianie sortowania. Włączenie filtra usuwa z zaznaczenia opisy poza wynikami i opróżnia kartę, gdy filtr ukryje otwarty opis.

- KA-21 — W oknie 840 × 480 przewinięcie lewego panelu odsłania listę tagów, a kliknięcie tagu zawęża tabelę.
