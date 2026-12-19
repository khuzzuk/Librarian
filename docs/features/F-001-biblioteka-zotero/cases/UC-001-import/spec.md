# Specyfikacja — UC-001 Import opisów

[Intencja](intent.md)

Użytkownik ma bibliotekę na koncie Zotero. Pierwsze połączenie programu z kontem automatycznie rozpoczyna synchronizację, w tym import opisów. Po zakończeniu opisy są dostępne do przeglądania.

- KA-01 — Przy pierwszym imporcie do pustej biblioteki każda pozycja bibliograficzna ze źródła ma odpowiadający jej opis.
- KA-02 — Zaimportowany opis zachowuje wartości uzgodnionych pól i przypisania tagów.

- KA-03 — Po połączeniu konta użytkownik może uruchomić import bez przygotowywania pliku eksportu.

Import obejmuje metadane właściwe dla typu publikacji, twórców i tagi zgodnie z [UC-002](../UC-002-przegladanie/spec.md). Po zakończeniu pierwszego importu kolejne pobranie uruchamia polecenie „Odśwież” zgodnie z [UC-003](../UC-003-odswiezanie/spec.md).

- KA-11 — Dla zestawu dwóch poprawnych publikacji i jednego uszkodzonego rekordu użytkownik po połączeniu konta widzi dwie publikacje i jedno pominięcie. Podsumowanie wskazuje klucz lub pozycję rekordu i powód. Błąd całego żądania lub zapisu przerywa operację albo powoduje ponowienie partii.

- KA-04 — Import zachowuje nazwy i hierarchię kolekcji, w tym kolekcje puste, oraz przypisania publikacji do kolekcji.

- KA-05 — Źródłem importu jest wyłącznie osobista biblioteka połączonego użytkownika.

- KA-06 — Wyniki pierwszego importu są dostępne do przeglądania po zakończeniu pobierania opisów.

- KA-07 — Licznik pierwszego importu pokazuje liczbę pobranych opisów oraz ich łączną liczbę, np. „1200 z 5000 opisów”.

- KA-08 — Po utracie i odzyskaniu połączenia pierwszy import wznawia się automatycznie od ostatniej zapisanej partii. Licznik uwzględnia każdy opis raz. Wyniki stają się dostępne po zakończeniu importu.
- KA-09 — Po zakończeniu importu podsumowanie pokazuje liczbę pobranych opisów, wskazuje pozycje wymagające poprawy i umożliwia przejście do [widoku „Do poprawienia” (F-002 UC-005)](../../../F-002-czytnik-pdf/cases/UC-005-do-poprawienia/spec.md), gdy są zgłoszenia.

- KA-10 — Po ponownym uruchomieniu program automatycznie wznawia niedokończony pierwszy import od ostatniej zapisanej partii. Przy starcie offline wznawia pobieranie po powrocie połączenia.
