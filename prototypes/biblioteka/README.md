# Szkic biblioteki na Windows 11

Z katalogu repozytorium uruchom `cargo run --manifest-path prototypes/biblioteka/Cargo.toml`. Pierwszy start otwiera pustą bibliotekę. Polecenie z dopiskiem `-- --demo` otwiera oddzielny wzorzec z fikcyjnymi publikacjami. Pliki SQLite i settings.json powstają w katalogu Data obok uruchomionego EXE. Oba tryby działają lokalnie.

## Kopia Katalogu na Google Drive i tryb Klienta

Umieść JSON klienta OAuth typu Desktop app w `Runtime/google-drive-client.json` obok programu. Wybierz Katalog w menu Materiały i kliknij ikonę Drive. Pierwsze kliknięcie prowadzi przez zgodę Google i rozpoczyna kopię, każde następne aktualizuje ją na żądanie. Gdy pliku brakuje, ikona otwiera instrukcję jego pobrania. Kopia trafia do `Librarian/Katalog`, a pełny stan biblioteki (kolekcje, opisy, drzewo i kolory tagów, kolumny, widoczne pola, kosz, relacje materiałów i historia) do `Librarian/bibliografia.json`.

Aby uruchomić ten sam program `Librarian.exe` na drugim komputerze w trybie **Klienta (tylko odczyt, bez wysyłania)**, po prostu uruchom `Librarian.exe` na czystym folderze — przy pierwszym uruchomieniu program zapyta, czy ma działać tylko jako Klient. Tryb można też w każdej chwili przełączyć polem **Tryb klienta** w lewym panelu, przełącznikiem `--klient` / `--client` (`--pelny` / `--full` wymusza tryb pełny) albo wpisem `"client_mode": true` w `Data/settings.json`. Klient korzysta z własnej bazy `Data/klient.sqlite3`, pobiera wyłącznie `Librarian/bibliografia.json`, a załączniki (PDF i inne pliki) pobiera z `Librarian/Katalog` na żądanie do `Data/ClientCache` ze sprawdzeniem SHA-256. Integracja sieciowa z Zotero została usunięta ([ADR-0063](../../docs/adr/0063-usuniecie-zotero.md)).

## Sprawdzenie wzorca

W zwykłym oknie można wykonać pierwszy import z osobistego konta Zotero. Jeśli proces aplikacji odziedziczył zmienną `ZOTERO_KEY`, przycisk „Połącz kluczem z ZOTERO_KEY” pozwala użyć jej bez wklejania wartości. [Instrukcja przygotowania konta i oczekiwany wynik](../../docs/konto-testowe-zotero.md). [Panel połączenia](src/import_panel.rs) uruchamia [pobieranie i zapis](src/zotero.rs) w tle. [Migracja do wersji 2](src/import.sql) zachowuje wcześniejsze biblioteki i dodaje stan importu, strony robocze, dane źródłowe i listę pominiętych rekordów.

1. W „Cała biblioteka” są trzy pozycje, od najnowszej według daty dodania. Klikaj nagłówek „Rok” i sprawdź kolejno porządek rosnący, malejący i pierwotny.
2. „Metody badawcze” obejmują „Reading across collections” i „Warsztat bibliografa”. W podkolekcji „Bibliografia” jest tylko „Warsztat bibliografa”. Zaznacz go, aby zobaczyć autorkę Ewę Maj, wydawnictwo, puste pole ISBN i tagi „bibliografia, metody”.
3. „Do przeczytania” jest pustą podkolekcją. W „bez kolekcji” jest wyłącznie „Indeksy rzeczowe”.
4. Zamknij okno i powtórz uruchomienie z `--demo`. Biblioteka otwiera istniejący plik.

## Kod i weryfikacja

Kliknij prawym przyciskiem nagłówek tabeli i wpisz nazwę pola w „Szukaj pola…”. Lista obejmuje pola typów publikacji, role twórców, kolekcje i numer katalogowy. Co najmniej jedna kolumna pozostaje widoczna. Ustawienie dotyczy całej otwartej biblioteki i jest zapisywane w tabeli SQLite `column_visibility` (schemat 3). Gdy wybrane kolumny są szersze od widoku, tabela przewija się w poziomie.

[Widok katalogu](src/catalog.rs) używa stałego nagłówka i przewijanego obszaru wierszy. Tytuł może zająć dwie linie. Kliknięcie wiersza wypełnia stałą prawą kartę z pełnym tytułem, autorami, tagami oraz polami opisu. Przycisk × czyści zaznaczenie i pozostawia pustą kartę o tej samej szerokości. Kliknięcie nazwy tagu na karcie filtruje tabelę. Przy zaznaczeniu kilku wierszy Delete przenosi do kosza tylko otwartą publikację. Lewy panel, lista publikacji i treść karty przewijają się niezależnie. Podsumowanie importu znajduje się w menu Zotero w lewym panelu, a przy pominiętych rekordach dostępne jest „Pokaż błędy”.

Zapytanie zatwierdza się Enterem lub przyciskiem „Szukaj (Enter)”. Filtry usuwają z zaznaczenia ukryte opisy. Gdy ukryją aktywny opis, karta pozostaje pusta i Delete nie przenosi publikacji do kosza. Po zapisie nowego opisu tabela zaznacza go i przewija do jego wiersza. W Windows UI Automation można wybrać wiersz po nazwie publikacji i odczytać tytuł otwartej karty. [Dostępność katalogu](../../docs/adr/0044-dostepnosc-windows.md)

Prawy panel przekazuje aktywny opis i zaznaczone wiersze edytorowi. Okno stosuje filtr tagu oraz zleca odświeżenie po zapisie. [Karta publikacji](src/publication_card.rs) · [Testy karty w oknie](src/layout_tests/publication_card.rs) · [ADR-0043](../../docs/adr/0043-karta-publikacji.md)

Przed narysowaniem paneli okno sprawdza, czy biblioteka wymaga przeładowania, a następnie obsługuje wynik importu. Aktywną kartę i wiersze zaznaczone w tabeli przechowuje `catalog::Selection`. [Główne okno](src/main.rs) · [Odświeżanie i nawigacja po imporcie](src/browser_refresh.rs) · [Zaznaczenie w katalogu](src/catalog.rs) · [ADR-0041](../../docs/adr/0041-odswiezanie-i-zaznaczenie.md)

Drzewo kolekcji obsługuje rozwijanie gałęzi, przejścia klawiaturą i wybór celu przeciągania. Po upuszczeniu zwraca oknu identyfikatory kolekcji i publikacji. Okno zapisuje przypisania i zleca odświeżenie. [Widok drzewa](src/collection_tree.rs) · [Testy interakcji w oknie](src/layout_tests/collection_tree.rs) · [ADR-0042](../../docs/adr/0042-drzewo-kolekcji.md)

Odczyt i filtrowanie znajdują się w [library.rs](src/library.rs), a schemat i fikcyjne dane w [schema.sql](src/schema.sql) i [demo.sql](src/demo.sql). Etykiety pól we wzorcu są polskie. Importer pobiera polskie nazwy typów, pól i ról twórców ze schematu Zotero.

[Wyszukiwanie wydań po ISBN](src/edition_lookup.rs) obsługuje zapytanie do jednego katalogu i mapuje odpowiedź na pola Zotero. [Ekran rozdziałów](src/chapters.rs) łączy wyniki równoległych zapytań. [Import z folderu](src/inbox/inspect.rs) sprawdza katalogi po kolei i zatrzymuje się na pierwszym z bezpośrednimi dopasowaniami. [ADR-0040](../../docs/adr/0040-wyszukiwanie-wydan-isbn.md)

## Praca offline i odbiór

Przy imporcie z folderu pole „Kolekcja docelowa” w wierszu PDF-u pozwala wybrać kolekcję przed zatwierdzeniem szkicu lokalnego, katalogowego albo AI. Domyślna opcja to „Bez kolekcji”.

W menu **Materiały → Folder importowy…** wskaż osobny katalog wejściowy. Po dodaniu do niego PDF-ów wybierz **Materiały → Importuj z folderu…**. Rozwiń wiersz, aby przejrzeć szkic z metadanych, wyniki katalogowe i dalsze działania. Import sprawdza poprawność ISBN-10 i ISBN-13 w metadanych, następnie w warstwie tekstowej pierwszych sześciu stron. Na żądanie przeszukuje cały tekst; dla skanów dostępny jest opis z lokalnym AI. Jeden znaleziony numer uruchamia wyszukiwanie online, przy kilku numerach wybiera użytkownik. „Zatwierdź i przenieś PDF” nadaje nowy numer, zapisuje opis i przenosi plik do katalogu materiałów. Ponowienie importu kończy zatwierdzone operacje przerwane np. przez blokadę pliku. [UC-038](../../docs/features/F-001-biblioteka-zotero/cases/UC-038-folder-importowy/spec.md)

„Nowy opis” zapisuje publikację lokalnie. Pola i tagi edytuje się na karcie po prawej. Zapisane wersje można przeglądać i przywracać w historii. Po połączeniu konta kolejka wysyła poprawki w tle. „Odśwież z Zotero” pobiera zmiany z konta. W „Do poprawienia” można porównać obie wersje, jeśli kolejność zmian jest niepewna.

Wybierz „Katalog materiałów…”, żeby powiązać opisy z numerowanymi plikami. „Odśwież materiały” ponawia skan katalogu. Zatwierdź zapytanie klawiszem Enter. Tryb rozszerzony uwzględnia tekst PDF, a kliknięcie trafienia otwiera jego stronę. [Konfiguracja Popplera i czytnika](../../docs/czytnik-pdf.md).

Symulator działa na lokalnym adresie HTTP w trakcie testów. Testy tworzą tymczasową bazę, używają fikcyjnego klucza i mogą zasymulować utratę potwierdzenia po przyjęciu zapisu przez serwer. Domyślne polecenie to `cargo test`. Osobną próbę 5000 opisów i 2500 materiałów uruchamia `cargo test release_scale -- --ignored --nocapture`. [Plan odbioru i pomiary](../../docs/plan-pierwszego-wydania.md).

Dane pól i polskie etykiety dostarcza [schemat Web API Zotero](https://api.zotero.org/schema). Edytor offline używa wersji 45 z [repozytorium schematu Zotero](https://github.com/zotero/zotero-schema/blob/b86c79b56479cadac3288e1f122cf34ef04e8809/schema.json), sekcji itemTypes oraz polskich tłumaczeń. Kliknięcie typu nad tytułem pozwala go zmienić. Kopię zawiera [schema-pl.json](src/zotero/schema-pl.json). Migracje kolejnych wersji bazy zachowują dane istniejącej biblioteki.

W „Do poprawienia” opisy o wspólnym numerze materiału są zestawione obok siebie. Polecenie „Szukaj po tytule…” przeszukuje katalog materiałów i jego podkatalogi. Można skrócić zapytanie, otworzyć wynik lub ustawić znaleziony numer w wybranym opisie. Szczegóły wyszukiwania opisuje [UC-009](../../docs/features/F-002-czytnik-pdf/cases/UC-009-szukanie-materialu/spec.md). Kliknięcie ikony obok „Rozszerzone” uruchamia synchronizację z połączonym kontem Zotero.

## Wydanie przenośne i lokalny model

W dolnym pasku Biblioteki wybierz PDF i kliknij „Zapisz dane z opisu…”. Dla dokumentu lub rozdziału wskaż opis tekstu albo całą książkę. Porównaj dotychczasowe i proponowane wartości, a następnie użyj „Zapisz do PDF”. Szczegóły mapowania i testów opisuje [UC-037](../../docs/features/F-001-biblioteka-zotero/cases/UC-037-metadane-pdf/spec.md).

Do odtworzenia wydania Windows użyj [pakietu ExifTool 13.65 x64](https://downloads.sourceforge.net/project/exiftool/exiftool-13.65_64.zip), SHA-256 `3ed377e69485924abd624b5d6ecbe568d628e0471351d8f1cde5af77e2075dce`. Zawartość katalogu z archiwum umieść w `Runtime/ExifTool` obok aplikacji, zmień nazwę `exiftool(-k).exe` na `exiftool.exe` i zachowaj katalog `exiftool_files` z licencjami. Przy uruchamianiu testów Cargo dodaj katalogi ExifTool i Popplera do PATH.

Uruchom Librarian.exe. Materiały → Lokalny model AI pobiera dwa pliki Qwen2.5-VL 7B do Data/Models. Pakiet używa llama.cpp b12987 Vulkan w Runtime i Popplera w Runtime/Poppler. Pobieranie wznawia pliki .part i sprawdza ich SHA-256. Po pobraniu model działa offline. Baza i ustawienia są w Data. Plik poświadczeń Zotero w Data chroni DPAPI bieżącego użytkownika Windows. Przy pierwszym odczycie aplikacja może zaimportować klucz ze starego magazynu poświadczeń. Przy przeniesieniu na inny komputer poświadczenie wymaga ponownego połączenia.

Katalog materiałów wybierz przez Materiały → Katalog materiałów. Nowy PDF umieść w tym katalogu. Aby przenieść aplikację, po jej zamknięciu skopiuj cały folder z EXE, Runtime i Data. Jeśli na drugim komputerze PDF-y mają inną ścieżkę, wskaż ją ponownie. Po odświeżeniu materiałów otwórz Do poprawienia. Przygotuj szkic z pierwszych 5 stron (zakres można zmienić przyciskami − i +), całego PDF albo wskazanych stron. Można również wkleić tekst. Analiza pokazuje postęp, korzysta z obrazów dla stron o ubogiej warstwie tekstowej i składa jeden szkic do zatwierdzenia. Zatwierdzenie importu pliku bez numeru nadaje mu nazwę z numerem katalogowym. Szczegóły w [UC-036](../../docs/features/F-001-biblioteka-zotero/cases/UC-036-opis-ai/spec.md).
