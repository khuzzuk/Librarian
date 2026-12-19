# UC-022 — Specyfikacja trwałego usunięcia

[Intencja](intent.md)

- KA-01 — Użytkownik wybiera pozycję w lokalnym koszu i uruchamia trwałe usunięcie. Po zakończeniu operacji opis znika z kosza i nie jest dostępny do przywrócenia z niego.

- KA-02 — Po udanej synchronizacji opis jest trwale usunięty również z kosza osobistej biblioteki Zotero. Przy braku sieci część zdalna oczekuje na wznowienie eksportu.
- KA-03 — Przy trwałym usunięciu program przenosi dopasowane pliki z katalogu głównego materiałów do jego podkatalogu `bin`, tworząc go w razie potrzeby. Pliki innych publikacji pozostają na miejscu.
- KA-04 — Numer katalogowy pozostaje bezterminowo zajęty, również po opróżnieniu `bin` i ponownym uruchomieniu programu.

- KA-05 — Katalog materiałów 0042 przenosi się w całości do bin/0042, wraz z plikami, podkatalogami i ich zawartością.
- KA-06 — Przy zajętej nazwie pliku w bin program zachowuje oba pliki. Przenoszonemu nadaje pierwszy wolny wariant, np. 0042 (2).pdf, a przy jego zajęciu 0042 (3).pdf.

- KA-07 — Przy zajętej nazwie katalogu program przenosi całe drzewo do pierwszego wolnego wariantu, np. bin/0042 (2). Oba katalogi zachowują własną zawartość.

- KA-08 — Przed trwałym usunięciem program pokazuje jedno potwierdzenie dla całej operacji z liczbą opisów usuwanych z obu koszy oraz liczbami plików i katalogów przenoszonych do bin. Anulowanie zachowuje opisy i materiały.
