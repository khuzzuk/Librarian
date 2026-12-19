# Plan — UC-015 Wyszukiwanie w kolekcji

[Specyfikacja](spec.md) · [Tabela biblioteki](../UC-002-przegladanie/plan.md)

- [ ] Powiązać zapytanie z aktywną gałęzią i przełącznikiem zakresu. Uzgodnić obsługę niedostępnych plików przed wyborem mechanizmu wyszukiwania.
- [ ] KA-01 — Umieścić pasujące opisy w kolekcji, podkolekcji i poza gałęzią. Sprawdzić wyniki obu trybów, również przy wielokrotnym przypisaniu jednej publikacji.
- [ ] KA-02 i KA-03 — Użyć jednego hasła obecnego w sześciu różnych publikacjach odpowiednio tylko w tytule, tagu, abstrakcie, DOI, tekście PDF-u i notatce. Porównać wyniki przed zaznaczeniem (dwie publikacje), po zaznaczeniu (pięć) i po odznaczeniu (dwie).
- [ ] Obsłużyć zatwierdzanie zapytania klawiszem Enter i wyświetlanie fragmentu przy trafieniach w treści.
- [ ] KA-04 — Zatwierdzić pierwsze hasło, wpisać drugie i sprawdzić, że lista zmienia się dopiero po naciśnięciu Enter.
- [ ] KA-05 — Wyszukać w trybie rozszerzonym hasło obecne w PDF-ach dwóch publikacji. Dla obu sprawdzić źródło, zgodność fragmentu z oryginałem i wyróżnienie hasła.
- [ ] KA-06 — Porównać dwa PDF-y z tym samym hasłem, jeden z warstwą tekstową, drugi wyłącznie z obrazem strony. Umieścić hasło tylko w załącznikach i sprawdzić, że wyszukiwanie rozszerzone znajduje pierwszą publikację.

- [ ] KA-07 — Wyszukać powtarzające się hasło w dwóch PDF-ach tej samej publikacji. Porównać wszystkie widoczne fragmenty z wystąpieniami w źródłach.
- [ ] KA-08 — Odłączyć sieć i powtórzyć zapytanie dla lokalnych plików. Sprawdzić te same wyniki.

[Lokalne PDF-y](../../../../adr/0005-lokalne-pdf.md)

- [ ] KA-09 — Przygotować tytuły „historia Warszawy”, „historia ulic Warszawy”, „Warszawy historia” i „historia Krakowa”. W obu trybach wyszukać historia Warszawy (pierwsze trzy pozycje), następnie "historia Warszawy" (tylko pierwsza).

- [ ] KA-10 — Wyszukać `Lodz`, `ŁÓDŹ` i `"mapa lodzi"` w zestawie zawierającym „Łódź” i „Mapa Łodzi”. Powtórzyć dla pól opisu oraz PDF-u w trybie rozszerzonym. Porównać dopasowania i oryginalną pisownię.
- [ ] KA-11 — Dla zapytania `"historia Warszawy" mapa` porównać trzy publikacje: pełna fraza i tag „mapa”, sama fraza oraz „historia ulic Warszawy” z tagiem „mapa”. Tylko pierwsza ma trafić na listę. Powtórzyć z frazą występującą w PDF-ie w trybie rozszerzonym.

- [ ] KA-12 — Dodać dopasowanie początku słowa poza cudzysłowem. Dla tytułu „Podstawy archeologii” sprawdzić w obu trybach trafienie dla `archeo` i brak trafienia dla `cheo` oraz `"archeo"`.
- [ ] KA-13 — Podłączyć zakres z [UC-002](../UC-002-przegladanie/plan.md). W obu trybach wyszukać wspólne hasło w opisach z dwóch różnych gałęzi i opisie bez kolekcji. Sprawdzić komplet wyników i pojedynczy wiersz opisu przypisanego do obu gałęzi.
- [ ] KA-14 — Powiązać zmianę widoku z wyczyszczeniem zapytania i wyników. Wyszukać hasło w kolekcji A, przejść do B i sprawdzić puste pole oraz obecność opisu B bez tego hasła. Powtórzyć przy przejściu do całej biblioteki i z powrotem.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test query::tests` sprawdza kolejność i granice fraz, warunki w kilku polach, prefiksy oraz oryginalne zakresy polskich wyrazów z akcentami (KA-09–KA-12). `cargo test search_view::tests` sprawdza stan przed i po zatwierdzeniu tekstu, dodatkowe pola w trybie rozszerzonym, zakres i reset. Próba wydaniowa odnalazła 125 rzeczywistych lokalnych PDF-ów z samym trafieniem w tekście.

Do wspólnego odbioru pozostają przebiegi w oknie opisane powyżej, w tym przełączanie widoków, wpisywanie zapytań, wyróżnienie wszystkich fragmentów i porównanie strony tekstowej ze skanem.

Test `card_tags_filter_and_remove_without_resizing_the_card` sprawdza górne wyszukiwanie, licznik po kliknięciu tagu, wymiary karty przy długim tytule, wysokość znaczników i usunięcie pojedynczego przypisania przez × wraz z historią.

## Odbiór poprawek użyteczności

- [x] KA-15 — Wpisanie zapytania ma widoczną wskazówkę zatwierdzenia Enterem. Przy braku wyników komunikat identyfikuje zastosowane kryterium, a „Wyczyść wyszukiwanie” przywraca zawartość bieżącego zakresu. Pusta biblioteka prowadzi do akcji „Nowy opis”.

[Decyzja o dostępności Windows](../../../../adr/0044-dostepnosc-windows.md)

W pustej bibliotece Windows przycisk „Nowy opis” z komunikatu otworzył formularz. Po zapisaniu pierwszego opisu zatwierdzenie „ornitologia” przyciskiem „Szukaj (Enter)” pokazało komunikat o braku wyników z treścią tego zapytania. „Wyczyść wyszukiwanie” przywróciło ten sam zakres i jeden wiersz. W bibliotece wzorcowej sprawdzono również Enter.
