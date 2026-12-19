# Specyfikacja — F-001 Biblioteka z Zotero

[Intencja](intent.md)

## Kryteria robocze

- KA-01 — Po imporcie użytkownik może odnaleźć każdy opis z biblioteki wzorcowej na połączonym koncie Zotero.
- KA-02 — Dla każdej pozycji wzorcowej użytkownik może odczytać wartości uzgodnionych pól i przypisane tagi.
- KA-03 — Po pierwszym imporcie użytkownik pobiera nowe publikacje poleceniem „Odśwież”.

- KA-04 — „Odśwież” aktualizuje lokalne dane, gdy zmiana na koncie Zotero jest nowsza. Starsza zmiana z konta nie nadpisuje nowszej lokalnej.
- KA-05 — Zapisanie zmiany danych bibliotecznych w programie uruchamia eksport na połączone konto Zotero.

- KA-06 — Przy konflikcie obowiązuje cały nowszy opis. Dla każdej publikacji program przechowuje bieżący opis i do pięciu ostatnich poprzednich wersji.

- KA-07 — Przywrócenie zachowanej wersji zapisuje jej treść jako bieżący opis i uruchamia eksport do Zotero.

- KA-08 — Po otwarciu zaimportowanej biblioteki użytkownik widzi drzewo kolekcji o tych samych nazwach i zagnieżdżeniach co na koncie Zotero.

- KA-09 — Utworzenie, zmiana nazwy lub przeniesienie kolekcji w programie uruchamia zapis na połączonym koncie Zotero. Po udanym zapisie oba drzewa pokazują tę samą zmianę.

- KA-10 — Dokument może należeć do wielu kolekcji. Usunięcie jednego przypisania zachowuje dokument w bibliotece i wszystkie pozostałe przypisania. Zapis zmiany uruchamia eksport na konto Zotero.
- KA-11 — Drzewo zawiera element „bez kolekcji” dokładnie wtedy, gdy biblioteka zawiera co najmniej jeden dokument bez żadnego przypisania. Po wybraniu elementu widać wszystkie takie dokumenty.

- KA-12 — Import, odświeżanie i eksport dotyczą wyłącznie biblioteki osobistej. Opisy tworzone i edytowane offline są zapisywane lokalnie i automatycznie przekazywane na konto po odzyskaniu połączenia zgodnie z regułami konfliktów.

- KA-13 — Pierwsze wydanie ma polski interfejs, w tym nazwy typów publikacji, etykiety pól, polecenia i komunikaty. Wartości metadanych zachowują język źródłowy.

- KA-14 — Przyciski zatwierdzające zapis mają wspólny styl akcji głównej, czytelną etykietę i widoczny stan fokusu.

- KA-15 — Zwykłe i małe przyciski używają wspólnej palety i zaokrągleń w stanach spoczynku, wskazania, fokusu i wciśnięcia.

- KA-16 — Przyciski główne i pomocnicze tej samej grupy mają jednakową wysokość i kompaktową szerokość dostosowaną do najdłuższej etykiety, również przy nieaktywnym zapisie. W Windows UI Automation widoczne są nazwy, role i fokus podstawowych elementów katalogu.

- KA-17 — Program nie zawiera integracji sieciowej z Zotero, nie wyświetla menu „Zotero” ani przycisku „Synchronizuj z Zotero”, nie przechowuje poświadczeń Zotero i nie zapisuje zmian do kolejek eksportu Zotero; istniejąca lokalna baza `biblioteka.sqlite3` otwiera się i edytuje bez utraty danych ([ADR-0063](../../adr/0063-usuniecie-zotero.md)). Kryteria KA-01, KA-03, KA-04, KA-05, KA-07, KA-09, KA-10, KA-12 w części dotyczącej połączenia z kontem Zotero zostały wycofane.
