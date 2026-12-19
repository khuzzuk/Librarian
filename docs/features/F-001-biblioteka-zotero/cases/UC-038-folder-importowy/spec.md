# Specyfikacja — UC-038 Import PDF-ów z folderu

[Intencja](intent.md)

- KA-05 — Przy pliku można pozostawić „Bez kolekcji” albo wybrać nazwaną kolekcję lub podkolekcję. Ten sam wybór obowiązuje dla metadanych PDF, wyniku katalogowego i szkicu AI. Dopiero zatwierdzenie zapisuje przypisanie razem z opisem.

- KA-01 — Wybrać osobny folder importowy, ponownie uruchomić aplikację i wywołać import. Lista obejmuje zwykłe pliki PDF bezpośrednio w tym folderze. Samo wskazanie folderu nie zmienia plików.
- KA-02 — Po uruchomieniu lista pokazuje postęp dla każdego PDF-u. Program najpierw przygotowuje szkic z metadanych. Szuka poprawnego ISBN-10 lub ISBN-13 w metadanych, a przy braku numeru również na początkowych stronach. Przy kilku numerach użytkownik wybiera ISBN. Dla jednego rozpoznanego lub wybranego numeru importer pyta kolejno BN, K10plus, Open Library i Crossref. Pokazuje wszystkie bezpośrednie dopasowania ISBN z pierwszego katalogu, który je zwrócił, i kończy wyszukiwanie. Po samym szkicu powiązanego wydania, pustej odpowiedzi lub błędzie przechodzi do następnego katalogu. Szkic lokalny pozostaje dostępny.
- KA-03 — Użytkownik może przejrzeć szkic z metadanych lub wynik katalogowy, przeszukać warstwę tekstową całego PDF-u pod kątem ISBN albo otworzyć istniejący formularz opisu z AI. Wpisy z bibliografii mogą dotyczyć cytowanej publikacji, więc pełne wyszukiwanie daje kandydatów do sprawdzenia.
- KA-04 — Przed zatwierdzeniem plik i biblioteka pozostają bez zmian. Po zatwierdzeniu opis i PDF otrzymują nowy wspólny numer. PDF trafia do katalogu materiałów, także na innym dysku. Zmieniony plik wymaga ponownego odczytu. Ponowienie po przerwanym przenoszeniu nie tworzy drugiego opisu.

- KA-06 — Na jednym woluminie zatwierdzenie przenosi ten sam plik pod nazwę z sygnaturą. Między woluminami sukces wymaga ukończenia przenoszenia. Blokada pozwala ponowić zapis bez drugiego opisu.
- KA-07 — Przed zatwierdzeniem szkicu PDF lub wydania użytkownik wybiera typ z listy nowej publikacji. Tytuł i abstrakt zostają zachowane także w typach o innym polu tytułu lub sygnaturze w abstrakcie.

- KA-08 — Po udanym zapisie i przeniesieniu zatwierdzonym ze szkicu zwykłego lub AI importer zamyka się. Po odświeżeniu biblioteka otwiera kartę nowego rekordu w kolekcji docelowej lub w widoku Bez kolekcji. Tabela wskazuje wyłącznie ten opis, a wcześniejsze zapytanie i filtry tagów są wyczyszczone. Błąd pozostawia dostęp do komunikatu w formularzu.

- KA-09 — Ponowne otwarcie importu odczytuje folder również przy trwającej analizie innych plików. Znikają przeniesione pliki, pojawiają się nowe, a niezmienione PDF-y zachowują szkice i wybory użytkownika.

- KA-10 — Zmiana identyfikatora systemowego przy przeniesieniu na exFAT nie przerywa zatwierdzenia. Wznowienie sprawdza zawartość pliku przed uznaniem celu lub usunięciem źródła. Niepotwierdzony cel pozostaje do wyjaśnienia.

- KA-11 — Po przejściu do AI znany pojedynczy ISBN jest widoczny i trafia do szkicu. Wybrane wydanie książkowe uruchamia analizę książki. Przy ogólnym szkicu PDF z jednym ISBN podpowiadany jest tryb książki, a jawny wybór typu użytkownika ma pierwszeństwo.

- KA-12 — Lista i licznik obejmują tylko zwykłe PDF-y bezpośrednio w wybranym folderze. Komunikat oczekującej operacji może oznaczyć istniejący plik. W otwartej liście pojawiają się pliki dodane z zewnątrz, a usunięte znikają przy automatycznym odświeżeniu.

- KA-13 — Przy otwarciu z kolekcji lub podkolekcji jest ona domyślnym celem każdego PDF-u, również dodanego w trakcie pracy. Widok ogólny domyślnie wybiera „Bez kolekcji”. Użytkownik może zmienić cel pojedynczego pliku przed zatwierdzeniem.

KA-14 — Otwórz import ze starszym oczekującym zadaniem, którego oryginał nadal istnieje, a kopia robocza, plik docelowy i opis z dawną sygnaturą są nieobecne. Importer zwalnia zadanie i udostępnia oryginał do ponownego importu. Przy istniejącym opisie zachowuje zadanie i wskazuje brakującą ścieżkę.

KA-15 — Umieść w folderze PDF o innej nazwie niż identyczny materiał o znanej sygnaturze. Importer pokazuje sygnaturę w wierszu po porównaniu treści. Sam rozmiar nie wystarcza. Komunikat nie wymusza decyzji o imporcie. Przy brakującym pliku oczekującej operacji widoczny jest opis problemu.

KA-16 — Z wiersza PDF otwórz Opis z pliku i wybierz Opis z metadanych. Edytowalny szkic korzysta z danych PDF lub jego nazwy według UC-036 KA-26. Dopiero zatwierdzenie przenosi plik do biblioteki i przypisuje wskazaną kolekcję.

KA-17 — Importer PDF zaczyna od BN.

KA-18 — Biblioteka Narodowa jest dostępna bez konfiguracji klucza. Propozycja wydania wymaga zgodnego ISBN w polu MARC 020a.

KA-19 — Uruchomienie importu z folderu odbywa się osobnym przyciskiem „Import” na górnym pasku obok menu „Materiały”, a pozycja „Importuj z folderu…” nie występuje w menu „Materiały”. Przy skonfigurowanym folderze importowym przycisk „Import” jest aktywny, pokazuje ścieżkę folderu w podpowiedzi i uruchamia importer dla bieżącego zakresu. Bez skonfigurowanego folderu przycisk jest widoczny jako nieaktywny z podpowiedzią wskazania folderu w menu „Materiały”.

KA-20 — W widoku importu z folderu oraz w otwieranym z niego formularzu „Opis z pliku…” wyświetlane są pola zgodne z zestawem `visible_fields` zapisanym w `settings.json` dla aktualnie wybranego typu dokumentu (oraz niepuste pola odczytane z PDF-u lub katalogu), bez znaczników systemowych `dateAdded`/`dateModified`. Zmiana typu dokumentu natychmiast dostosowuje zestaw widocznych pól, a wpisane wartości (w tym przypięte pola spoza typu) zapisują się po zatwierdzeniu.
