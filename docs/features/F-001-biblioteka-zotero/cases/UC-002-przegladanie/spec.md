# Specyfikacja — UC-002 Przeglądanie opisów

[Intencja](intent.md)

- KA-14 — Dla niepustego PDF-u „Rozmiar pliku” podaje liczbę bajtów z systemu plików, także gdy Poppler poda zero.

- KA-13 — Dla pliku z pełnymi metadanymi zmieniać szerokość okna. Pasek rozmieszcza grupy pól w jednym lub kilku wierszach, od jednej do sześciu kolumn. Grupy bez wartości są pomijane, kolejność pozostałych jest stała, długie wartości zawijają się.

- KA-11 — Zaznaczyć PDF z polskimi znakami. Poprawne sekwencje UTF-8 pozostają bez zmian, a starsze polskie bajty Windows-1250 w wyniku odczytu są dekodowane do liter. Pasek grupuje dostępne pola w sekcje z osobnymi etykietami i wartościami. Daty rozpoznane przez Poppler mają format ISO.

Jeśli pole tekstowe zawiera już znak �, program odczytuje odpowiadającą mu poprawną wartość z osadzonych metadanych XMP, o ile plik ją zawiera.

- KA-12 — Wybrać podkolekcję i opis, zamknąć program i uruchomić ponownie. Drzewo odsłania kolekcję, tabela zaznacza opis, a karta pokazuje jego dane. Usunięta kolekcja prowadzi do całej biblioteki, a opis usunięty z kolekcji pozostawia pustą kartę. Tryb demonstracyjny zapamiętuje własny wybór.

Po [imporcie](../UC-001-import/spec.md) użytkownik otwiera bibliotekę, odnajduje pozycję w jej strukturze i wybiera ją, aby odczytać szczegóły.

- KA-10 — Dolny pasek metadanych zajmuje całą szerokość okna. Przeciągnięcie górnej krawędzi zmienia jego wysokość. Po ponownym uruchomieniu pasek odtwarza wysokość zapisaną w punktach logicznych. Przy wczytaniu wcześniejszych ustawień przyjmuje domyślną wysokość 74 punktów i zachowuje pozostałe preferencje.

- KA-01 — Po zaznaczeniu jednej publikacji prawy panel wyświetla wszystkie jej metadane, w tym pola właściwe dla typu publikacji, autorów i tagi. Wybór kolumn tabeli nie ogranicza zawartości panelu.

- KA-02 — Po otwarciu biblioteki można rozwinąć kolekcję, wybrać jej podkolekcję i odnaleźć przypisane publikacje. Pusta podkolekcja również jest widoczna.

Prawy panel od razu pokazuje także puste pola właściwe dla typu publikacji. Edycję opisuje [UC-016](../UC-016-edycja-metadanych/spec.md).

- KA-03 — Wybranie kolekcji wyświetla tabelę jej dokumentów. Drzewo pokazuje wyłącznie kolekcje i podkolekcje. Wiersze tabeli są źródłem [przeciągania do kolekcji](../UC-010-przypisanie/spec.md).

- KA-04 — Tabela kolekcji obejmuje jej dokumenty oraz dokumenty ze wszystkich poziomów podkolekcji. Publikacja przypisana w kilku miejscach tej gałęzi zajmuje jeden wiersz.

- KA-05 — Po wybraniu w drzewie pozycji „Cała biblioteka” tabela pokazuje po jednym wierszu dla każdej publikacji spoza kosza, również bez przypisanej kolekcji.

- KA-06 — Pasek poleceń grupuje czynności biblioteki w jednym wierszu. Program przywraca rozmiar i maksymalizację okna oraz procentowe szerokości nawigacji i karty publikacji. [ADR-0025](../../../../adr/0025-ustawienia-ukladu.md)

- KA-07 — Karta publikacji zajmuje stały prawy panel także przy pustym zaznaczeniu. Bez wyboru nazwy podstawowych pól pozostają widoczne z pustymi wartościami. Otwarcie publikacji i wyczyszczenie wyboru przyciskiem × zachowują szerokość prawego panelu i tabeli. Przy szerszym zestawie kolumn ostatnia kolumna jest dostępna po przewinięciu tabeli w poziomie.

Karta zachowuje szerokość przy zmianie opisu. Długie nazwy tagów zajmują jeden wiersz znacznika i udostępniają pełny tekst po najechaniu.

Prawy panel pokazuje dane publikacji bez osobnego nagłówka „Karta publikacji”.

Formularze aplikacji otwierają się w środkowym panelu, z powrotem do poprzedniego widoku.

- KA-09 — Zaznaczyć opis z PDF-em i porównać nazwę pliku, zapisany tytuł, autora i liczbę stron z właściwościami PDF. Przejść strzałką do opisu bez PDF-u i sprawdzić komunikat o braku pliku. Przy kilku PDF-ach można wybrać plik. Błąd odczytu zastępuje dane poprzedniego pliku. Dolny pasek zastępuje podsumowanie importu.

- KA-08 — W tabeli z kilkoma opisami kliknąć wiersz i naciskać ↓ oraz ↑. Każde naciśnięcie wybiera sąsiedni widoczny opis w kolejności tabeli, pokazuje jego kartę i w razie potrzeby przewija listę. Na krańcach wybór pozostaje w miejscu. Po przeniesieniu fokusu poza tabelę strzałki nie zmieniają opisu.

- KA-15 — Po kliknięciu kolekcji ↑ i ↓ wybierają sąsiednią widoczną kolekcję w kolejności drzewa, bez zawijania. → rozwija gałąź lub wchodzi do pierwszej podkolekcji, ← zwija gałąź lub przechodzi do rodzica. Wybór odświeża tabelę i przewija drzewo. Po kliknięciu wiersza tabeli strzałka w dół wybiera następną publikację w tej samej kolekcji. Ponowne kliknięcie kolekcji przekazuje strzałki z powrotem do drzewa.

- KA-16 — W karcie wybranego opisu nazwy materiałów są klikalne i widoczne nad nagłówkiem Metadane. Karta pomija osobny nagłówek powtarzający sygnaturę.

- KA-17 — Zaznaczyć dwa opisy i zapisać zmianę w otwartej bibliotece. Po przeładowaniu danych aktywna karta i zaznaczenie obu wierszy pozostają dostępne. Gdy aktywny opis trafia do kosza lub z niego wraca, okno czyści kartę i zaznaczenie grupowe. Ręczna zmiana kolekcji albo wyczyszczenie karty również usuwa poprzedni wybór.

- KA-18 — W oknie 840 × 480 pełna nazwa „Możliwe duplikaty” mieści się w panelu. W bibliotece wzorcowej użytkownik technologii asystującej odnajduje pole wyszukiwania, wiersz z tytułem i jego zaznaczenie oraz odczytuje otwartą kartę.

- KA-19 — W całej bibliotece wybrać publikację przypisaną do kilku kolekcji, w tym do zwiniętej podkolekcji. Drzewo odsłania i wyróżnia przypisania bez zmiany filtra. Dodanie wiersza rozszerza wyróżnienie o jego kolekcje. Wybranie wyłącznie opisu bez przypisań usuwa wyróżnienia.

KA-20 — Kliknięcie wiersza tabeli lub otwarcie karty z Do poprawienia wyróżnia pełnym tłem bezpośrednie kolekcje aktywnego opisu i zaznaczonych wierszy. Zakres widoku pozostaje wybrany niezależnie od wyróżnienia.

KA-21 — Pasek przedstawia pola osadzonego rekordu, także niestandardowe i administracyjne, z zachowaniem właściwości technicznych. Zmiana pliku usuwa poprzedni opis; PDF bez rekordu Librarian pokazuje dostępne właściwości.
