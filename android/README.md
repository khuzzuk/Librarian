# Librarian na Androidzie

## Pierwsze połączenie

1. W projekcie Google Cloud używanym przez plik Windows `Runtime/google-drive-client.json` otwórz [klientów OAuth](https://console.cloud.google.com/auth/clients). Dodaj klienta typu Android dla pakietu `pl.khuzzuk.librarian`. SHA-1 certyfikatu lokalnego APK to `A4:43:72:D0:88:02:1B:A4:85:05:C4:90:B1:FD:6E:77:4C:6F:ED:FD`. Przy innym podpisie wpisz odcisk rzeczywistego APK. Drive API musi być aktywne. Przy ekranie zgody w trybie testowym dodaj konto czytelnika jako użytkownika testowego.
2. W zwykłej bibliotece Windows wybierz Katalog i kliknij ikonę Drive. Poczekaj na komunikat zakończenia. W folderze „Mój dysk/Librarian” pojawi się `bibliografia.json`, obok folderu `Katalog`.
3. Zainstaluj osobisty pakiet APK na Androidzie 8 lub nowszym z usługami Google Play. Otwórz Librarian, dotknij „Połącz z Dyskiem Google” i wybierz to samo konto Google. Po pobraniu indeksu aplikacja otwiera jego prywatną kopię także bez sieci. Dotknij „Odśwież”, żeby pobrać zmiany z komputera.
4. Na liście lub w szczegółach dotknij strzałki pobierania przy załączniku. Po zapisaniu pliku ikona książki otwiera PDF w miejscu ostatniej lektury. Ikona strzałki wychodzącej z kwadratu otwiera inny format w aplikacji telefonu. Stuknięcie w stronę ukrywa menu i paski systemowe, a kolejne je przywraca. Przesunięcie palcem przewija strony.

W Windows kliknij ikonę Drive prawym przyciskiem i wybierz **Wyślij tylko pełną bibliografię JSON**, aby odświeżyć opisy. Zwykłe kliknięcie kopiuje także materiały. Obie akcje aktualizują ten sam plik. Pełny lokalny rekord Zotero znajduje się pod kluczem `zotero`, a data dodania, kolekcje i powiązanie z książką w polach `added`, `collections` i `book` publikacji. Słownik kolekcji znajduje się na najwyższym poziomie JSON.

Jeżeli autoryzacja się nie uda, zanotuj komunikat wraz z kodem Google. Kod 10 wskazuje problem konfiguracji klienta. Sprawdź pakiet i SHA-1 z punktu 1. Gdy Google zamknie okno bez szczegółów, Librarian udostępnia ponowienie. Sam taki wynik nie wskazuje przyczyny.

## Budowanie

Projekt używa Gradle 9.8, JDK 21 i Android SDK 36. W tym katalogu wykonaj `gradle assembleDebug`. Wynikiem jest `build/outputs/apk/debug/Librarian-debug.apk` podpisany lokalnym kluczem debug. Zachowaj klucz podpisu do aktualizacji. Podpis można sprawdzić poleceniem `apksigner verify --print-certs`.

## Kontrakt i weryfikacja

W wersji 1.3 sekcja „Kolekcje” wyświetla przewijaną listę na głównym ekranie biblioteki. Telefon przywraca ostatnią kolekcję po pobraniu indeksu. Kolekcja obejmuje też podkolekcje. „Wyczyść” zapamiętuje „Cała biblioteka” i przywraca porządek A–Z. W „Widok” ustaw sortowanie, filtr PDF lub „Pola na liście”. Wybór pól zatwierdź przez „Gotowe” i „Zastosuj”. Preferencje pozostają na telefonie. `LibraryIndex.java` przygotowuje pola rekordów i listę dostępnych etykiet. `LibraryActivity.java` odtwarza wybory i pokazuje postęp transferu z `DriveLibrary.java` także przy nieznanym rozmiarze PDF.

Pole `files` każdego opisu mapuje ścieżkę względem Katalogu na SHA-256 jego zawartości (64 małe cyfry szesnastkowe). Obejmuje także załączniki innych typów. Telefon uwzględnia również starszą listę `pdfs`. Windows przechowuje obliczone sumy w `Data/biblioteka.sha256.sqlite3` i wykorzystuje je przy obu rodzajach synchronizacji. Pierwsza synchronizacja po aktualizacji wypełnia tę bazę w miarę odczytu plików.

Windows buduje indeks w Rust w `prototypes/biblioteka/src/drive/bibliography.rs`. Android odczytuje wersję 1 w `DriveLibrary.java`. `LocalLibrary.java` przechowuje indeks i zweryfikowane PDF w prywatnym katalogu aplikacji według SHA-256. Starszy indeks bez sum wymaga sprawdzenia metadanych pliku na Drive. Nowa suma oznacza osobną kopię i pozycję lektury. Preferencje Android zapisują numer i względne przesunięcie strony. Usunięcie danych aplikacji usuwa także pliki i pozycje.

Na emulatorze wykonaj `gradle installDebug installDebugAndroidTest`, a potem `adb shell am instrument -w pl.khuzzuk.librarian.test/pl.khuzzuk.librarian.ReaderCheck`. Test podstawia odpowiedzi Drive i korzysta z rzeczywistego PdfRenderer. Logowanie oraz dostęp obu klientów do plików sprawdza się osobno na skonfigurowanym koncie. [Plan odbioru](../docs/features/F-004-biblioteka-mobilna/cases/UC-001-czytanie-na-androidzie/plan.md)
