# Propozycje rozdziałów

- KA-01 — Do poprawienia grupuje aktywne dokumenty, artykuły prasowe i naukowe według poprawnego ISBN z Dodatkowych. Użytkownik wybiera pojedynczy opis i książkę o zgodnym ISBN.
- KA-02 — Przy braku lokalnej książki użytkownik uruchamia równoległe wyszukiwanie w K10plus, Open Library i Crossref. Widzi źródło i pola przed zatwierdzeniem. Brak wyniku i błąd sieci pozwalają ponowić próbę.
- KA-03 — Po zatwierdzeniu rozdział zachowuje własnych twórców i numer materiału, otrzymuje bookTitle i ISBN. Nowa książka i zmiana typu zapisują się w jednej transakcji z historią i kolejką Zotero. Przy zmianie danych użytkownik ponawia wybór.

- KA-04 — Strzałka między typami jest rysowana liniami i pozostaje czytelna niezależnie od czcionki.

- KA-05 — Jedno kliknięcie przy wskazanej książce zapisuje wszystkie widoczne propozycje jej ISBN. W podglądzie wydania z sieci można tak samo dodać jedną książkę i zapisać całą grupę. Zmiana składu grupy lub błąd jednego rozdziału przerywa całą transakcję.

- KA-06 — Wiersz publikacji pokazuje przypisane materiały przed tytułem, a po nim podane strony. Pierwszeństwo ma pole Strony, następnie oznaczony wiersz Pages lub Strony w Dodatkowych.

KA-06 obejmuje środkową listę po rozwinięciu Propozycji rozdziałów. Grupy książek są początkowo rozwinięte. Jeśli indeks plików nie zawiera ścieżki, wiersz pokazuje poprawny numer materiału z rekordu.

- KA-07 — Istniejąca książka w nagłówku grupy, przy akcji zbiorczej i w wyborze książki pokazuje własny numer materiału przed tytułem oraz podaną liczbę stron po tytule.

- KA-08 — Samodzielny dokument z ISBN również można świadomie przypisać do książki jako tekst historyczny lub rozdział.

- KA-09 — Relacja zawiera identyfikatory obu rekordów i rolę tekstu. Źródło historyczne zachowuje opis Zotero. Wybranie rozdziału zapisuje metadane rozdziału. Tabela rozwija powiązane teksty pod książką; przy filtrowaniu osierocony wynik pozostaje dostępny samodzielnie.

- KA-10 — Z karty tekstu można wybrać lub zmienić lokalną książkę i rolę także bez wspólnego ISBN.

- KA-11 — Nowo importowana książka otrzymuje sumę tagów tekstów przypisanych w tej operacji. Każda nazwa występuje raz. Tag ręczny ma pierwszeństwo przed automatycznym o tej samej nazwie.
- KA-12 — Po zapisie zmiana liczby propozycji zachowuje stan rozwinięcia listy i pozostałych grup książek.

- KA-13 — Dla dokumentu z ISBN otworzyć Do poprawienia, rozwinąć propozycje i wybrać Zmień na książkę przy tytule. Po odświeżeniu ten sam rekord jest książką i znika z propozycji tekstów. Dane wydania z Dodatkowych uzupełniają puste pola. Uwagi, sprzeczne wartości i zakresy stron pozostają w Dodatkowych. Nieaktualna propozycja nie może zmienić rekordu.

- KA-14 — Przy propozycji i w jej podglądzie dostępny jest wybór książki z biblioteki niezależnie od ISBN. Przy zgodnym tytule wyszukiwanie od razu pokazuje pasujące pozycje. Zapis jako tekst historyczny zachowuje typ dokumentu.

W wierszu akcji propozycji dokumentu zmiana typu na książkę jest trzecim przyciskiem, po dodaniu książki z AI i przypisaniu z biblioteki.

Kliknięcie tytułu propozycji wybiera rekord do zwykłej edycji po prawej. Wyszukiwanie książki po ISBN pozostaje osobną akcją. Po zapisie ponownie oceniamy propozycję.
KA-15 — Przyciski przy tytule mają wspólną szerokość mieszczącą wszystkie etykiety. Przy zwężeniu panelu mogą przechodzić w całości do następnej linii.
KA-16 — Wyszukiwanie po ISBN obejmuje K10plus. Rekord MARC musi opisywać książkę z pasującym pierwszym poprawnym ISBN z pola 020a, z uwzględnieniem równoważności ISBN-10 i ISBN-13. W wynikach widać źródło i rok. Użytkownik może również otworzyć wyszukiwanie ISBN w WorldCat.
KA-17 — Formularz przypisania pokazuje najpierw książki z tym samym poprawnym numerem materiału, także offline. Początkowa podpowiedź tytułu nie ukrywa tych wyników. Ręczny filtr tytułu działa w obu grupach. Rekord źródłowy, wynik i wybrana książka pokazują czterocyfrowy numer albo informację o braku numeru.
KA-18 — Pobranie opisów po ISBN i otwarcie WorldCat mają postać dwóch przycisków wspólnej szerokości w jednym wierszu.

KA-19 — Jawne powiązanie ISBN w MARC 776z pozwala zaproponować oznaczony szkic z tytułem i osobami. Wyniki bezpośrednie mają pierwszeństwo. Szkic zachowuje szukany ISBN i wskazuje źródło bez kopiowania danych wydawniczych.
KA-20 — Lista książek w panelu ręcznego przypisania zajmuje pozostałą wysokość i szerokość. Wybór roli, wyszukiwarka i zapis pozostają dostępne przy przewijaniu listy.

KA-21 — W podglądzie importu osoba może zachować zapis katalogowy, przejąć imiona i nazwisko osoby z tą samą rolą w bieżącym tekście lub otrzymać zapis ręczny. Wybór dotyczy jednej osoby i trafia do książki dopiero przy zapisie. Interfejs wyświetla znaki transliteracji Iḥsān Yāršātir.

KA-22 — Każdy automatycznie odpytywany katalog ma stały wiersz ze stanem oczekiwania, liczbą opisów, brakiem wyniku albo błędem. Oczekiwanie sygnalizuje animacja książek. Trafienie można wybrać podczas oczekiwania na inne źródła. Pusty wynik lub błąd jednego katalogu zachowuje propozycje z pozostałych. Nowa próba zeruje stany.

KA-23 — Nowa książka dziedziczy poprawną sygnaturę tekstu, także z początku abstraktu. Przy braku poprawnej sygnatury powstaje bez numeru. W grupie można przejąć jedyny poprawny numer. Przy kilku różnych numerach zapis grupowy wymaga wskazania pojedynczego tekstu przez jego własną akcję. Powiązanie z istniejącą książką zachowuje jej numer.

KA-24 — Automatyczne katalogi wydań to BN, K10plus, Open Library i Crossref.

KA-25 — Biblioteka Narodowa jest dostępna bez konfiguracji klucza. Propozycja wydania wymaga zgodnego ISBN w polu MARC 020a.

KA-26 — W zestawieniu równoległych wyników zgodne wydania BN widnieją na początku niezależnie od kolejności odpowiedzi.
