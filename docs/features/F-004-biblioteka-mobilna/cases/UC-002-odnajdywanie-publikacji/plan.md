# Plan UC-002

KA-05. ReaderCheck na Androidzie 17 potwierdził przywrócenie pojedynczego pola „Abstrakt” i ukrycie tytułu po zamknięciu i ponownym uruchomieniu aktywności. [ADR-0057](../../../../adr/0057-ustawienia-listy-android.md)

KA-04. ReaderCheck potwierdził filtrowanie z głównej listy kolekcji, odtworzenie zaznaczenia i filtrowania po ponownym uruchomieniu oraz wyczyszczenie zapamiętanego ID, gdy kolekcja zniknęła.

- [x] KA-01. ReaderCheck na emulatorze Android 17 odnalazł rekord po zapytaniu „lodz MAJ archiwum przemysl” i sprawdził nazwisko ze starszego pola Autorka.
- [x] KA-02. Ten sam test potwierdził przynależność do nadrzędnej kolekcji, wykluczenie rekordu bez PDF i pustą listę przy braku dopasowań. Starszy indeks bez kolekcji przeszedł test czytnika.
- [x] KA-03. Test sprawdził trzy porządki, zmianę wyników przy pisaniu w rzeczywistym polu i przywrócenie dwóch pozycji przyciskiem Wyczyść. Inspekcja nasłuchu listy potwierdziła przekazanie rekordu z widocznych wyników do karty opisu. Powrót z PDF odbudowuje listę z bieżącymi kryteriami.

Punktem odniesienia były archiwalne [funkcje Mendeley dla Androida](https://blog.mendeley.com/2015/06/16/mendeley-now-on-android/) i [widoki biblioteki mobilnej](https://hilo.hawaii.edu/library/guides/documents/guides/Mendeley-Manual-for-Librarians_2017.pdf#page=21). Dane pozostają zgodne z [ADR-0054](../../../../adr/0054-biblioteka-android.md).

KA-06. Zmierzyć obie kolumny dla wąskiego wiersza z długim tytułem i dwoma plikami, następnie użyć wiersza ponownie dla publikacji bez plików.

Wynik KA-06 — ReaderCheck przeszedł na emulatorze Android 17. Wiersz o szerokości 240 dp zawinął tytuł, zachował dwie ikony po prawej i usunął je po ponownym użyciu dla opisu bez plików. Wdrożono APK 1.6 i potwierdzono zgodność SHA-256.
