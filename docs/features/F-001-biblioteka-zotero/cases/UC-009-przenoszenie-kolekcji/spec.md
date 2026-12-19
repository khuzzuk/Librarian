# Specyfikacja — UC-009 Przeniesienie kolekcji

[Intencja](intent.md)

Biblioteka jest połączona z kontem z prawem zapisu. Użytkownik wybiera kolekcję i nowe miejsce w drzewie, po czym zapisuje zmianę. Próba umieszczenia kolekcji w niej samej lub jej podkolekcji pozostawia drzewo w dotychczasowym stanie.

- KA-01 — Po eksporcie kolekcja wraz z podkolekcjami i przypisaniami publikacji znajduje się w wybranym miejscu w obu drzewach.

Błąd połączenia pozostawia operację w lokalnej kolejce do ponowienia po powrocie sieci. Przy rozbieżnych zmianach formularz kolekcji pozwala zachować lokalną wersję lub przyjąć dane z Zotero.
