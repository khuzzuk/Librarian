# Specyfikacja — F-005 Klient Windows (tylko odczyt)

[Intencja](intent.md)

## Kryteria wspólne

- KA-01 — Tryb Klienta uruchamia się w tym samym `Librarian.exe` po podaniu przełącznika `--klient` (lub `--client`), po wyborze „Tylko klient (tylko odczyt)” na ekranie pierwszego uruchomienia, po zaznaczeniu przełącznika „Tryb klienta” w interfejsie albo po ustawieniu `"client_mode": true` w `Data/settings.json`; przełącznik `--pelny` (lub `--full`) wymusza tryb pełny. Przy pierwszym uruchomieniu (gdy brak zapisanego `client_mode` i brak istniejącej bazy `biblioteka.sqlite3` lub `klient.sqlite3` oraz brak flag CLI) program pyta użytkownika o wybór trybu przed utworzeniem jakiejkolwiek bazy.
- KA-02 — W trybie Klienta program nigdy nie otwiera `Data/biblioteka.sqlite3`, nie udostępnia akcji edycji, usuwania, importu, AI ani wysyłania na Google Drive i wykonuje wobec Google Drive wyłącznie żądania odczytu (`GET`).
- KA-03 — Klient pobiera z Google Drive indeks `Librarian/bibliografia.json`, odtwarza pełną strukturę biblioteki do odczytu (kolekcje, opisy, drzewo i kolory tagów, powiązania książka/rozdział, kolumny) w lokalnej bazie `Data/klient.sqlite3` i działa offline na ostatnio pobranym indeksie.
- KA-04 — Załączniki (PDF i inne pliki) pobierają się z `Librarian/Katalog/...` wyłącznie na żądanie, ze sprawdzaniem SHA-256 i trwałym zapisem w lokalnym cache `Data/ClientCache` według sumy kontrolnej.
