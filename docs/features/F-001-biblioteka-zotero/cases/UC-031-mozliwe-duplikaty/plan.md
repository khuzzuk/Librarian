# UC-031 Plan przeglądania możliwych duplikatów

[Specyfikacja](spec.md) · [Drzewo biblioteki](../UC-002-przegladanie/plan.md)

- [ ] KA-01 — Dodać widok do drzewa. Otworzyć go w pustej bibliotece, następnie w bibliotece z parą kandydatów. Sprawdzić pusty wynik w pierwszej i dostępność obu odrębnych opisów w drugiej.
- [ ] KA-02 — Uwzględnić wspólny DOI. Przygotować dwa artykuły z tym samym DOI, z podtytułem tylko w jednym opisie. Sprawdzić obecność pary.
- [ ] KA-03 — Powiązać zgodność tytułu, roku i pierwszego autora z regułą tomu. Dla pary bez DOI sprawdzić obecność pary przy tomie 1 w obu opisach, tomie 1 tylko w jednym oraz obu tomach pustych. Zmienić rok i sprawdzić wykluczenie pary. Powtórzyć te próby z DOI wpisanym tylko w jednym opisie, a następnie z dwoma różnymi DOI.
- [ ] KA-04 — Przy tym samym tytule, roku i pierwszym autorze ustawić tom 1 i tom 2 w opisach bez DOI. Sprawdzić brak tej pary. Dopisać DOI najpierw do jednego, a następnie ten sam DOI do drugiego opisu. W obu krokach potwierdzić, że różne tomy nadal wykluczają parę. Dla wspólnego DOI powtórzyć próbę z parami tomów „II” i „2”, „2” i „02” oraz „II” i „02”. Każda para powinna być wykluczona.
- [ ] KA-05 — W dwóch opisach różniących się podtytułem ustawić tom „2” i DOI `10.1234/abc`. W drugim opisie kolejno wpisać `doi:10.1234/abc`, `https://doi.org/10.1234/abc` i `10.1234/ABC`. Za każdym razem sprawdzić obecność pary. Dla ostatniego zapisu zmienić jeden tom z „2” na „02” i sprawdzić wykluczenie pary.
- [ ] KA-06 — Porównać „Historia Łodzi — atlas” z „HISTORIA LODZI: atlas” przy zgodnym autorze i roku. Sprawdzić trafienie, oryginalne etykiety, brak trafienia po usunięciu słowa „atlas” i rozróżnienie pisowni w podpowiedziach tytułów.
- [ ] KA-07 — Przy równych tytułach porównać Jana Kowalskiego z J. Kowalskim (para), Jerzym Kowalskim oraz autorem bez imienia (brak pary). Sprawdzić zgodne nazwy instytucji, pusty tytuł, brak autora oraz opisy mające tylko wspólnego drugiego autora.
- [ ] KA-08 — Przy zgodnym tytule i autorze bez wspólnego DOI sprawdzić lata 2020/2020, 2020/brak i brak/brak (para) oraz 2020/2021 (brak pary). Powtórzyć z pustym prefiksem DOI w obu opisach i różnymi tytułami, aby wykluczyć trafienie na podstawie samego prefiksu.
- [ ] KA-09 — Przygotować trzy opisy ze wspólnym DOI, kolejno z tomem 1, pustym i tomem 2. Jeden przypisać do dwóch kolekcji. Sprawdzić dokładnie dwie pary z pustym tomem po jednej stronie, oryginalne pola i powód wskazania.
- [ ] KA-10 — Po imporcie otworzyć parę i porównać historię z początkową. Przenieść jeden opis do kosza, sprawdzić zniknięcie pary, przywrócić opis i sprawdzić jej powrót. Po edycji tomu i po odświeżeniu z Zotero ponownie porównać listę z aktualnymi opisami.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test duplicates::tests` sprawdza normalizację DOI, oryginalny zapis tomu, dopasowanie tytułu, roku, pierwszego autora i instytucji oraz pary z pustym tomem (KA-02–KA-09, w zakresie reguł porównywania). Zmiana tomu lub umieszczenie opisu w koszu aktualizuje wynik po ponownym odczycie (część KA-10).

Odbiór na pulpicie obejmuje wejście z drzewa, porównanie wyświetlanych oryginalnych pól i powodów wskazania oraz aktualizację po imporcie i odświeżeniu.

- [x] KA-11 potwierdzono w cargo test (persistent_exclusions_leave_other_pairs_and_respect_trash oraz pair_row_fills_panel_and_keeps_both_titles_visible). [Decyzja o wspólnym materiale](../../../../adr/0026-wspolny-material.md).

- [x] KA-12 — Test `shared_isbn_file_filters_only_matching_pairs` sprawdził oba widoki, trzy opisy, warianty ISBN-10 i ISBN-13, brak ISBN, zmianę numeru oraz odświeżenie po usunięciu pliku.

- [x] Test shared_isbn_file_filters_only_matching_pairs potwierdził odczyt z Dodatkowych, pierwszeństwo pola ISBN oraz pominięcie numeru z luźnej uwagi.

- KA-13 — Sprawdzić tę samą parę w obu widokach po dodaniu pliku i zmianie metadanych.
Odbiór: journal_volume_shares_a_file_in_both_reviews obejmuje oba widoki, różne zeszyty, brak pliku oraz zmianę tomu, czasopisma i typu. 78 testów przeszło, cargo fmt --check poprawny.
