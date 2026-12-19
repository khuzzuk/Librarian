# Plan UC-001

- [x] KA-09. ReaderCheck na emulatorze Android 17 sprawdził trzy akcje, ponowne użycie lokalnej kopii, MIME text/plain, nazwę pliku i odczyt przez URI z prawem odczytu. Transfer wykorzystał odpowiedzi testowe Drive. [ADR-0059](../../../../adr/0059-otwieranie-zalacznikow-android.md)

- [x] KA-06–08. ReaderCheck na emulatorze Android 17 potwierdził jeden transfer, ponowne użycie kopii, odrzucenie niezgodnej sumy i odczyt indeksu z dysku. Po zamknięciu i ponownym otwarciu aktywności czytnik odtworzył drugą stronę z przesunięciem 120 px (tolerancja 2 px). Dwa zdarzenia stuknięcia w stronę ukryły i przywróciły menu. [ADR-0058](../../../../adr/0058-lokalna-lektura-android.md)

KA-05. ReaderCheck na emulatorze Android 17 sprawdził początkową, pośrednią i końcową liczbę bajtów, pasek 50%, tryb bez znanej długości oraz wykrycie niepełnego transferu. Test używał lokalnego strumienia bajtów.

- [x] KA-03 i KA-04. Test ReaderCheck na emulatorze Android 17 potwierdził adaptacyjną ikonę launchera, pierwszy start z aktywnym przyciskiem połączenia, odczyt kodu z błędnej odpowiedzi i możliwość ponowienia po powrocie bez danych. Dotychczasowy test indeksu i PDF również przeszedł. Pakiet 1.1 jest podpisany tym samym certyfikatem co 1.0. Zgoda na rzeczywistym koncie wymaga weryfikacji na telefonie.

- [ ] KA-01. Zbudować APK, połączyć konto i odświeżyć bibliotekę.
- [ ] KA-02. Otworzyć wielostronicowy PDF, przewinąć przez granicę stron i wrócić do listy.

[ADR-0054](../../../../adr/0054-biblioteka-android.md)

Zbudowano i zainstalowano APK na emulatorze Android 17. Start głównej aktywności zakończony powodzeniem. Test ReaderCheck przeszedł dla indeksu bez transferu PDF, jednego pobrania na żądanie i renderowania pierwszej i trzeciej strony. Do odbioru pozostaje przejście przez zgodę rzeczywistego konta i ręczne przewinięcie dokumentu. [Instrukcja uruchomienia i testu](../../../../../android/README.md)
