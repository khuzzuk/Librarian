# Czytanie lokalnych PDF-ów w Windows

Librarian wyświetla PDF w osobnej karcie. Do odczytu potrzebuje zestawu Poppler dla Windows. W katalogu z programami muszą znajdować się razem `pdftotext.exe`, `pdfinfo.exe` i `pdftoppm.exe` oraz biblioteki DLL wymagane przez wybraną dystrybucję Popplera. Testy projektu przeszły z wersją 25.07.0.

1. Zainstaluj lub rozpakuj Popplera. Odszukaj katalog zawierający te trzy pliki wykonywalne.
2. Dodaj ten katalog do zmiennej środowiskowej użytkownika `Path`. Otwórz nowe okno PowerShell i sprawdź wersje programów.

   ```powershell
   pdftotext -v
   pdfinfo -v
   pdftoppm -v
   ```

3. Uruchom ponownie Librariana. W bibliotece wybierz „Katalog materiałów…” i wskaż folder zawierający np. `0042.pdf` dla publikacji z numerem `0042`. Dwuklik w wiersz otwiera plik lub listę materiałów z tym numerem.
4. Zaznacz tekst przeciągnięciem i użyj Ctrl+C lub przycisku „Kopiuj zaznaczenie”. Wyszukiwanie w PDF i zaznaczanie wymagają warstwy tekstowej. Skan zapisany jako sam obraz można przeglądać.

Gdy program zgłasza brak narzędzi, sprawdź ścieżki poleceniem `Get-Command pdftotext,pdfinfo,pdftoppm | Select-Object Name,Source`. Gdy wznowiona karta wskazuje niedostępny plik, przywróć go pod wyświetloną ścieżką i ponów otwarcie z tej karty.

Po otwarciu karta pokazuje obraz pierwszej, zapamiętanej lub wyszukanej strony, gdy tylko Poppler go dostarczy. Podczas analizy tekstu można już kartkować pojedyncze strony po odczytaniu ich liczby. Pełny układ książki, zapisane powiększenie, zaznaczenia i przewinięcie do trafienia pojawiają się po zakończeniu analizy. Czytnik przechowuje obrazy bieżącego, następnego i poprzedniego widoku w pamięci karty. Skok poza ten zakres wymaga wyrenderowania docelowej strony.

Testy lokalne odczytu i interakcji można powtórzyć z katalogu repozytorium.

```powershell
cargo test --manifest-path prototypes/biblioteka/Cargo.toml pdf::
cargo test --manifest-path prototypes/biblioteka/Cargo.toml reader::
```

[Wybór silnika i ograniczenia](adr/0021-silnik-pdf.md) · [Plan odbioru](features/F-002-czytnik-pdf/plan.md)
