# ADR-0064 — Tryb Klienta (tylko odczyt z Google Drive) i pełny stan w bibliografia.json

Status — przyjęty na podstawie ustaleń z właścicielem  
Data — 2026-12-19

## Kontekst

Użytkownik chce uruchamiać `Librarian.exe` na drugim komputerze w trybie tylko do odczytu — tak jak w aplikacji na Androida — aby przeglądać aktualną bibliotekę z Google Drive i pobierać potrzebne materiały bez ryzyka modyfikacji bazy źródłowej ani wysłania czegokolwiek na Google Drive. Jednocześnie `bibliografia.json` powinno zawierać pełny stan Librariana (nie tylko aktywne opisy i kolekcje), z zachowaniem pełnej zgodności wstecznej z aplikacją mobilną.

## Rozważane opcje

1. Osobny plik wykonywalny `Librarian-Klient.exe` — wymaga utrzymywania i wdrażania dwóch binariów Windows.
2. Pobieranie całej kopii Katalogu przy każdej synchronizacji Klienta — wymaga dużej przestrzeni dyskowej i długiego czasu startu na drugim komputerze.
3. Ten sam `Librarian.exe` uruchamiany w trybie Klienta przez przełącznik (`--klient` / `--client`) lub ustawienie `client_mode: true` w `Data/settings.json`, z jednostronnym pobieraniem pełnego `bibliografia.json` (wersja 1 rozszerzona o opcjonalne sekcje) i pobieraniem załączników na żądanie do lokalnego cache według SHA-256.

## Decyzja i uzasadnienie

Przyjmujemy opcję 3 zgodnie z wyborem właściciela:

1. **Pełny stan w `bibliografia.json` (wersja 1):** zachowujemy dotychczasowe pola `version: 1`, `publications` (tylko aktywne opisy, zgodne z Androidem) i `collections`, a dodajemy opcjonalne sekcje główne: `tag_tree`, `tag_colors`, `columns` (`order`, `visibility`), `trash` (usunięte opisy z powodem), `shared_material_pairs`, `distinct_pairs`, `distinct_tags`, `reserved_numbers`, `history` oraz `visible_fields` (jeśli dostępne). Aplikacja Android ignoruje nieznane pola główne i działa bez zmian.
2. **Tryb Klienta w `Librarian.exe`:** uruchamiany przełącznikiem `--klient` (lub `--client`), ustawieniem `"client_mode": true` w `Data/settings.json` (z możliwością wymuszenia trybu pełnego przez `--pelny` / `--full`), a także bezpośrednio z interfejsu:
   - przy **pierwszym uruchomieniu** (brak `client_mode` w `settings.json` oraz brak istniejącej bazy `biblioteka.sqlite3` i `klient.sqlite3` w `Data`, bez flag CLI) program przed utworzeniem jakiejkolwiek bazy pyta użytkownika, czy uruchomić się jako **Tylko klient (tylko odczyt)** czy **Pełna wersja**, i zapisuje wybór w `Data/settings.json`; istniejące instalacje z `biblioteka.sqlite3` uruchamiają się bez pytania w trybie pełnym;
   - w lewym panelu (poza trybem `--demo`) dostępny jest przełącznik **„Tryb klienta”**, który natychmiast przełącza między bazą `Data/klient.sqlite3` i `Data/biblioteka.sqlite3`, aktualizuje tytuł okna i zapisuje `client_mode` w `Data/settings.json`.
3. **Izolacja danych i ścisły brak wysyłania:** Klient korzysta z własnej lokalnej bazy roboczej `Data/klient.sqlite3`, lokalnej kopii `Data/bibliografia.json` oraz cache plików `Data/ClientCache/` (nazwy plików wg SHA-256: `<sha256>.pdf` dla PDF i `attachments/<sha256><rozszerzenie>` dla pozostałych, jak w [ADR-0058](0058-lokalna-lektura-android.md)). Klient nie otwiera `Data/biblioteka.sqlite3`, ukrywa i blokuje wszystkie akcje edycji/usuwania/importu/AI/wysyłania, a jego klient Google Drive wykonuje wyłącznie żądania odczytu (`GET`).
4. **Materiały na żądanie:** odświeżenie pobiera wyłącznie `Librarian/bibliografia.json` i przebudowuje bazę `Data/klient.sqlite3` w jednej transakcji (z zachowaniem lokalnych kart i miejsc lektury czytnika PDF). Załączniki pobierane są z `Librarian/Katalog/<ścieżka>` na żądanie ze sprawdzaniem SHA-256 i atomowym zapisem. PDF-y otwierają się we wbudowanym czytniku Librariana, a pozostałe pliki w domyślnej aplikacji Windows.

## Konsekwencje i powiązania

Ten sam pakiet `Librarian.exe` działa jako pełna wersja na głównym komputerze i jako bezpieczny Klient na kolejnych maszynach. Pierwsze połączenie Klienta z Google Drive wymaga `Runtime/google-drive-client.json` tego samego projektu OAuth (`drive.file` z [ADR-0053](0053-natywny-google-drive.md)) i logowania w przeglądarce; po pobraniu indeksu i wybranych plików Klient działa również offline. Powiązania: [ADR-0053](0053-natywny-google-drive.md), [ADR-0054](0054-biblioteka-android.md), [ADR-0055](0055-pelny-json-bibliografii.md), [ADR-0056](0056-sumy-materialow.md), [ADR-0058](0058-lokalna-lektura-android.md), [F-003 UC-002](../features/F-003-kopia-katalogu/cases/UC-002-publikacja-bibliografii/plan.md), [F-005 Klient Windows](../features/F-005-klient-windows/plan.md).
