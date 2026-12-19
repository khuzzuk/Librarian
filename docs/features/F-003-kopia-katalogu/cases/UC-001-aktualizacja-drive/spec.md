# Specyfikacja UC-001

KA-14. Po restarcie niezmieniony plik wykorzystuje zapisaną sumę. Zmiana danych identyfikujących wersję pliku wymusza ponowne haszowanie. Wynik nadal jest porównywany z sumą Google.

- KA-13. Podczas przygotowania podpowiedź wskazuje bieżącą operację, ścieżkę, liczbę sprawdzonych i zakwalifikowanych plików oraz postęp odczytu przy liczeniu sumy pliku. Błąd końcowy wyświetla etap, dostępny opis przyczyny i kod HTTP, jeśli zwrócił go serwer. Podczas ponowienia podpowiedź informuje o jego przyczynie.

- KA-12. Najechanie na pasek pokazuje ścieżkę pliku względem Katalogu oraz bieżącą i średnią prędkość potwierdzonych danych. Bieżąca obejmuje ostatnie pięć sekund, średnia czas od rozpoczęcia pierwszego pliku. Skanowanie pokazuje komunikat przygotowania. Ponowienia nie podwajają liczby bajtów.

- KA-11. Pasek używa jasnego tła i obramowania zwykłych kontrolek oraz ciemnego turkusu akcji. Procent jest wyśrodkowany, ciemny na tle i jasny na wypełnieniu. Przy 0% tor jest pusty, a przy 100% wypełniony. Paleta kontrolek jest opisana w [F-001 KA-15](../../../F-001-biblioteka-zotero/spec.md).

- KA-01. Katalog i jego podfoldery są kopiowane jednostronnie do Librarian/Katalog. Lokalnie usunięty plik pozostaje na Drive.
- KA-02. Jeden klik uruchamia jedną aktualizację. Program nie startuje kolejnych przebiegów z timera.
- KA-03. Błąd pokazuje komunikat; ponowne kliknięcie pozwala spróbować ponownie.
- KA-04–05. Ikona obok Materiały i pasek z procentem w środku pozostają dostępne. W demonstracji integracja jest nieaktywna.
- KA-06–09. Program odczytuje Runtime/google-drive-client.json, sprawdza zgodność klienta zapisanego konta i w razie potrzeby otwiera OAuth. Po zgodzie rozpoczyna transfer dla pierwotnego Katalogu, jeżeli nadal jest wybrany.
- KA-10 / E2E-10. Bez pliku kliknij ikonę: otwiera się okno z instrukcją Google Cloud i ścieżką docelową. Zamknij je, dodaj JSON i kliknij ponownie. Dla aktywnego konta rusza transfer; przy pierwszym użyciu następuje logowanie. Kliknięcie nie otwiera menu ani selektora plików.
