# Specyfikacja — UC-001 Tryb Klienta i pobieranie bibliografii

[Intencja](intent.md) · [F-005](../../spec.md)

## Warunki początkowe

- Program `Librarian.exe` uruchomiono z przełącznikiem `--klient` / `--client` albo z `"client_mode": true` w `Data/settings.json`.
- Do pobrania z Google Drive wymagany jest plik `Runtime/google-drive-client.json` tego samego projektu OAuth co główna instalacja.

## Przebieg podstawowy

1. Okno uruchamia się z tytułem „Librarian — Klient” i otwiera lokalną bazę cache `Data/klient.sqlite3` (nie otwiera `Data/biblioteka.sqlite3`).
2. Jeśli brak pobranej bibliografii, wyświetla pusty widok z przyciskiem pobrania z Google Drive.
3. Użytkownik klika przycisk odświeżenia z Google Drive. Przy braku zapisanego tokenu program uruchamia logowanie OAuth w przeglądarce i zapisuje token przez DPAPI w `%LOCALAPPDATA%\Librarian\drive-account.dpapi`.
4. Program pobiera `Librarian/bibliografia.json`, sprawdza `version == 1`, zapisuje plik atomowo w `Data/bibliografia.json` i w jednej transakcji przebudowuje `Data/klient.sqlite3` (kolekcje, opisy, rekordy, powiązania książek, drzewo i kolory tagów, kolumny oraz listę plików `client_file`), zachowując lokalne dane czytnika PDF.
5. Użytkownik przegląda drzewo kolekcji, drzewo tagów z kolorami, tabelę publikacji (sortowanie, kolumny, wyszukiwanie) i kartę publikacji wyłącznie w trybie odczytu.

## Warianty i błędy

- Brak `Runtime/google-drive-client.json` — program otwiera okno z instrukcją dodania pliku.
- Błąd sieci, anulowanie logowania lub niepoprawny JSON — program zachowuje poprzednią poprawną kopię `Data/bibliografia.json` i `Data/klient.sqlite3`, wyświetla komunikat błędu i pozwala ponowić próbę.
- Praca offline — po ponownym uruchomieniu Klient natychmiast wczytuje ostatni zapisany stan z `Data/klient.sqlite3`.

## Kryteria akceptacji

- KA-01 — Przełącznik `--klient` / `--client` oraz ustawienie `client_mode: true` uruchamiają tryb Klienta z tytułem „Librarian — Klient” na osobnej bazie `Data/klient.sqlite3`; przełącznik `--pelny` / `--full` wymusza tryb pełny.
- KA-05 — Przy pierwszym uruchomieniu (brak `client_mode` w `Data/settings.json`, brak `Data/biblioteka.sqlite3` i `Data/klient.sqlite3` oraz brak flag CLI) program przed utworzeniem bazy wyświetla ekran wyboru „Tylko klient (tylko odczyt)” / „Pełna wersja” z przyciskami równej szerokości; wybór „Tylko klient” zapisuje `client_mode: true` i tworzy wyłącznie `Data/klient.sqlite3` (bez tworzenia `Data/biblioteka.sqlite3`). Istniejące instalacje z `biblioteka.sqlite3` uruchamiają się bez pytania w trybie pełnym.
- KA-06 — W lewym panelu (poza trybem `--demo`) widoczny jest przełącznik „Tryb klienta”, który natychmiast przełącza aplikację między trybem pełnym (`biblioteka.sqlite3`) a trybem Klienta (`klient.sqlite3`), aktualizuje tytuł okna i zapisuje `client_mode` w `Data/settings.json` (nieaktywny podczas aktywnego formularza lub transferu Google Drive).
- KA-02 — Pobranie `bibliografia.json` (wersja 1) odtwarza publikacje, kolekcje, powiązania książka/rozdział, drzewo i kolory tagów, ustawienia kolumn, widoczne pola oraz listę załączników, nie tracąc lokalnych kart ani miejsc lektury czytnika PDF.
- KA-03 — Interfejs Klienta nie wyświetla i nie obsługuje żadnych akcji modyfikujących bibliotekę ani wysyłających na Google Drive (brak „Nowy opis”, edycji/usuwania opisów, kolekcji i tagów, skrótu Delete, przeciągania, importu, AI, zapisu metadanych PDF, przycisku wysyłania Drive).
- KA-04 — Klient Google Drive używany w trybie Klienta wykonuje wyłącznie żądania `GET` i przy błędzie lub niezgodnej wersji JSON zachowuje dotychczasową lokalną kopię biblioteki.
