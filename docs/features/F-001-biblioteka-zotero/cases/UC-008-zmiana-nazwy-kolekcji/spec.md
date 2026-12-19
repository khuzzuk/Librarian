# Specyfikacja — UC-008 Zmiana nazwy kolekcji

[Intencja](intent.md)

Biblioteka jest połączona z kontem z prawem zapisu. Użytkownik wybiera istniejącą kolekcję, zmienia jej nazwę i zapisuje zmianę.

- KA-01 — Po eksporcie ta sama kolekcja ma nową nazwę w obu drzewach oraz zachowuje rodzica, podkolekcje i przypisania publikacji.

Błąd połączenia pozostawia operację w lokalnej kolejce do ponowienia po powrocie sieci. Przy rozbieżnych zmianach formularz kolekcji pozwala zachować lokalną wersję lub przyjąć dane z Zotero.

Formularz zmiany nazwy stosuje ten sam układ grupy zapisu co formularz nowej kolekcji. Obowiązuje [wspólne kryterium KA-16](../../spec.md).
