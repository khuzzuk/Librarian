# Specyfikacja — UC-007 Utworzenie kolekcji

[Intencja](intent.md)

Biblioteka jest połączona z kontem z prawem zapisu. Użytkownik wskazuje poziom główny albo kolekcję nadrzędną, podaje nazwę i zapisuje kolekcję.

- KA-01 — Nowa kolekcja pojawia się pod wybraną nazwą i we wskazanym miejscu także na koncie Zotero.

Błąd połączenia pozostawia operację w lokalnej kolejce do ponowienia po powrocie sieci. Przy rozbieżnych zmianach formularz kolekcji pozwala zachować lokalną wersję lub przyjąć dane z Zotero.

„Zapisz” i „Anuluj” tworzą wspólną grupę o równych wymiarach. Obowiązuje [wspólne kryterium KA-16](../../spec.md).

- KA-02 — W całej bibliotece kliknąć kolekcję prawym przyciskiem i wybrać Utwórz podkolekcję. Formularz wskazuje klikniętego rodzica. Anulowanie zachowuje widok i dane. Po powtórzeniu i zapisaniu nazwy nowa kolekcja ma wskazanego rodzica.
