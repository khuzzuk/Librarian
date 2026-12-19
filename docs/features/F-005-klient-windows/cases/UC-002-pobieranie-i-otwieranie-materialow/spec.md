# Specyfikacja — UC-002 Pobieranie na żądanie i otwieranie materiałów

[Intencja](intent.md) · [F-005](../../spec.md)

## Warunki początkowe

- W trybie Klienta wczytano indeks `bibliografia.json` zawierający publikację z załącznikami (`files` / `pdfs`).

## Przebieg podstawowy

1. Na karcie publikacji (oraz po otwarciu materiału z tabeli) wyświetlana jest lista załączników publikacji.
2. Jeśli plik o danej sumie SHA-256 jest już obecny w lokalnym cache `Data/ClientCache`, widoczna jest akcja otwarcia („Otwórz PDF” lub „Otwórz plik”).
3. Jeśli pliku jeszcze nie pobrano (lub zmieniła się jego suma SHA-256 po odświeżeniu indeksu), widoczna jest akcja pobrania („Pobierz PDF” lub „Pobierz plik”).
4. Kliknięcie pobrania uruchamia transfer w tle (wyłącznie `GET` z `Librarian/Katalog/<ścieżka>`), pokazuje postęp pobierania, oblicza SHA-256 w trakcie zapisu do pliku tymczasowego, porównuje z oczekiwaną sumą, a po zgodności atomowo publikuje plik w `Data/ClientCache` i otwiera go (PDF w czytniku Librariana, inny plik w domyślnej aplikacji Windows).
5. Ponowne otwarcie tej samej wersji PDF korzysta z lokalnego cache offline i odtwarza ostatnią stronę oraz położenie zapisane w `Data/klient.sqlite3`. Nowa suma SHA-256 tworzy nową ścieżkę w cache i rozpoczyna lekturę od początku.

## Warianty i błędy

- Błąd sieci, przerwany transfer lub niezgodna suma SHA-256 — plik tymczasowy zostaje usunięty, dotychczasowy poprawny plik nie jest nadpisywany, a użytkownik widzi komunikat błędu i może ponowić pobieranie.
- Ścieżka pliku zawierająca puste segmenty, `.` lub `..` jest odrzucana przed zapytaniem do Drive.
- Starszy indeks z samą listą `pdfs` bez sum SHA-256 używa `sha256Checksum` z metadanych Drive do zapisu w cache.

## Kryteria akceptacji

- KA-01 — Pobieranie materiału z `Librarian/Katalog/<ścieżka>` wykonuje wyłącznie żądania `GET`, weryfikuje SHA-256 i zapisuje plik atomowo w `Data/ClientCache` (`<sha256>.pdf` dla PDF, `attachments/<sha256><rozszerzenie>` dla pozostałych).
- KA-02 — Ponowne żądanie tego samego pliku przy zgodnej sumie SHA-256 zwraca lokalny plik z cache bez żądań sieciowych; zmiana sumy po odświeżeniu wymusza pobranie nowej wersji.
- KA-03 — Niezgodna suma SHA-256 lub niepoprawna ścieżka (`..`) kończy się błędem bez utworzenia uszkodzonego pliku w cache.
- KA-04 — Karta publikacji w trybie Klienta rozróżnia pliki do pobrania i pobrane lokalnie, pokazuje postęp transferu i po pobraniu otwiera PDF we wbudowanym czytniku z lokalnym zapisem miejsca lektury, a inne pliki w domyślnej aplikacji systemu.
