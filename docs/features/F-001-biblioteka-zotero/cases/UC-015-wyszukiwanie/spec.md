# Specyfikacja — UC-015 Wyszukiwanie w kolekcji

[Intencja](intent.md)

Użytkownik wybiera kolekcję i zatwierdza wpisane zapytanie klawiszem Enter. Domyślnie pole wyboru rozszerzonego wyszukiwania jest odznaczone.

- KA-01 — Oba tryby obejmują aktywną kolekcję i wszystkie jej podkolekcje. Każda pasująca publikacja pojawia się raz.
- KA-02 — Domyślnie przeszukiwane są pola opisu i tagi, z pominięciem abstraktu i DOI. Treść PDF-ów wchodzi do zakresu po zaznaczeniu pola wyboru.
- KA-03 — Jedno pole wyboru rozszerza to samo zapytanie o abstrakt, DOI i treść PDF-ów. Odznaczenie przywraca podstawowy zakres.
- KA-04 — Wpisywanie i poprawianie tekstu zachowuje dotychczasowe wyniki do chwili naciśnięcia Enter. Enter uruchamia wyszukiwanie aktualnego zapytania.
- KA-05 — Przy trafieniu w PDF-ie wynik publikacji wskazuje źródło i pokazuje krótki fragment jego treści z wyróżnionym hasłem.
- KA-06 — W pierwszej wersji program przeszukuje warstwę tekstową PDF-u. Tekst widoczny wyłącznie na obrazie strony pozostaje poza zakresem.

- KA-07 — Wynik publikacji od razu pokazuje wszystkie pasujące fragmenty PDF-ów. Kliknięcie fragmentu PDF-u otwiera [czytnik na wybranym wystąpieniu](../../../F-002-czytnik-pdf/cases/UC-001-otwarcie-trafienia/spec.md).
- KA-08 — Rozszerzone zapytanie przeszukuje wyłącznie dostępne lokalnie zasoby i działa offline.

Notatki Zotero są poza zakresem obu trybów wyszukiwania w pierwszym wydaniu.

- KA-09 — W obu trybach zapytanie bez cudzysłowu wymaga wszystkich podanych słów w przeszukiwanej treści danej publikacji, w dowolnej kolejności. Zapytanie w cudzysłowie wymaga całej frazy w podanej kolejności w jednym fragmencie tekstu.

- KA-10 — W obu trybach wielkość liter i polskie znaki diakrytyczne nie wpływają na dopasowanie słów ani fraz. Zapytanie `Lodz` znajduje „Łódź”. Wynik prezentuje oryginalną pisownię.
- KA-11 — W zapytaniu mieszanym publikacja musi spełnić każdy warunek. Dla `"historia Warszawy" mapa` wymagana jest fraza „historia Warszawy” oraz słowo „mapa” w przeszukiwanej treści tej samej publikacji.

- KA-12 — Słowo poza cudzysłowem dopasowuje także początek słowa, np. `archeo` znajduje „archeologia”. W cudzysłowie nadal obowiązuje dokładna fraza według KA-09 i KA-10.
- KA-13 — W pozycji [„Cała biblioteka”](../UC-002-przegladanie/spec.md) oba tryby przeszukują wszystkie widoczne tam publikacje. Każda pasująca publikacja pojawia się raz.
- KA-14 — Zmiana kolekcji lub przejście między kolekcją a widokiem „Cała biblioteka” czyści pole zapytania i pokazuje pełną tabelę nowego widoku bez naciskania Enter.

Wyszukiwanie znajduje się na prawym końcu górnego paska. Liczba wyników po uwzględnieniu zapytania i tagów widnieje w nawiasie obok nazwy widoku.

- KA-15 — Wpisanie zapytania ma widoczną wskazówkę zatwierdzenia Enterem. Przy braku wyników komunikat identyfikuje zastosowane kryterium, a „Wyczyść wyszukiwanie” przywraca zawartość bieżącego zakresu. Pusta biblioteka prowadzi do akcji „Nowy opis”.
