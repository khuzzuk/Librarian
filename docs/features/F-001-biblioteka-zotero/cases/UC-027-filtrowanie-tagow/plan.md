# UC-027 Filtrowanie publikacji według tagów

[Specyfikacja](spec.md)

- [ ] KA-01 — Na podstawie zakresu z [UC-002](../UC-002-przegladanie/plan.md) zbudować listę tagów pod drzewem. Przypisać różne tagi publikacjom w kolekcji, podkolekcji, sąsiedniej gałęzi i poza kolekcjami. Sprawdzić pierwsze dwa tagi w kolekcji nadrzędnej i wszystkie cztery w całej bibliotece.
- [ ] KA-02 — Dodać wybór wielu tagów. Przygotować opisy z tagiem „Polska”, z tagiem „archeologia” i z oboma. Po wybraniu obu tagów sprawdzić, że zostaje trzeci opis.
- [ ] KA-03 — Połączyć filtr z wynikami [UC-015](../UC-015-wyszukiwanie/plan.md). Przygotować dwa opisy zawierające słowo „ceramika”, z których jeden ma tag „Polska”, oraz opis z tym tagiem bez szukanego słowa. Wybrać „Polska”, wpisać „ceramika” i nacisnąć Enter. Sprawdzić, że w tabeli jest tylko opis spełniający oba warunki. Powtórzyć dla zapytania bez trafień i sprawdzić pustą tabelę.
- [ ] KA-04 — Połączyć reset tagów ze zmianą zakresu. Wybrać dwa tagi i zatwierdzić zapytanie w A. Przejść do B, gdzie są także opisy bez tych tagów. Sprawdzić puste zaznaczenie, puste pole i kompletną tabelę. Powtórzyć dla przejścia do całej biblioteki i z powrotem.
- [ ] KA-05 — Dodać przycisk „Wyczyść tagi”. Zatwierdzić „ceramika”, wybrać dwa tagi, a potem wpisać „mapa” bez naciskania Enter. Kliknąć przycisk i sprawdzić, że oba zaznaczenia znikły, tabela pokazuje wszystkie trafienia dla „ceramika”, a w polu nadal widnieje „mapa”. Powtórzyć czyszczenie przy zerze trafień i bez zapytania.
- [ ] KA-06 — Wyznaczać listę tagów z aktualnych wyników. Przygotować publikacje „Ceramika” (Polska, glina), „Monety” (Polska, srebro) i „Atlas” (mapy). Po wyborze „Polska” sprawdzić obecność tagów Polska, glina i srebro. Po zatwierdzeniu „ceramika” mają pozostać Polska i glina. Po zapytaniu bez trafień sprawdzić pustą listę.
- [ ] KA-07 — Obliczać liczniki na podstawie publikacji w wynikach. Przygotować dwa opisy z tagiem „Polska”, jeden z nich w dwóch kolekcjach. W całej bibliotece sprawdzić „Polska (2)”, następnie wyszukać tytuł jednej publikacji i sprawdzić „Polska (1)”.
- [ ] KA-08 — Posortować nazwy tagów alfabetycznie. Dodać kolejno tagi „srebro”, „archeologia” i „glina”. Sprawdzić kolejność „archeologia”, „glina”, „srebro”, także gdy „srebro” ma najwięcej publikacji.
- [ ] KA-09 — Dodać pole nad listą. Wybrać „Polska”, a następnie wpisać „arch” w polu nazw tagów. Sprawdzić widoczność „archeologia”, zachowanie filtra „Polska” i dotychczasowych wierszy tabeli. Wybrać „archeologia” i sprawdzić wyniki dla obu tagów. Wpisać „arch” ponownie, ręcznie opróżnić pole i porównać listę z tagami tych wyników.
- [ ] KA-10 — Dopasowywać fragment w całej nazwie. Dla tagów „historia”, „prehistoria” i „geografia” wpisać „hist” i sprawdzić, że lista zawiera dokładnie pierwsze dwa.
- [ ] KA-11 — Porównywać tekst z pominięciem wielkości liter i polskich znaków. Wpisać kolejno „lodz” i „LODZ”, a dla obu zapytań sprawdzić obecność etykiety „Łódź”.
- [ ] KA-12 — Po wyborze tagu wyczyścić pole nad listą. Wyszukać publikacje o ceramice, wybrać „Polska”, następnie wpisać „lodz” nad listą i wybrać „Łódź”. Sprawdzić puste pole nazw, oba zaznaczenia i zapytanie „ceramika”. Porównać listę z kompletem tagów pozostałych publikacji, w tym z tagiem o innej nazwie.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test search_view::tests` sprawdza liczniki tagów w zakresie kolekcji, w tym tag przypisany dwóm publikacjom, nazwę zawierającą przecinek, polskie znaki i pusty wynik po połączeniu zapytania z filtrem (część KA-01, KA-03, KA-06, KA-07, KA-11).

Do wspólnego odbioru pozostaje panel pod drzewem oraz scenariusze wyboru, czyszczenia i wpisywania filtra zgodnie z punktami KA-01–KA-12.

Test `clear_tags_shares_header_without_moving_search_or_first_row` klika tag oraz przycisk czyszczenia i porównuje położenie listy i pola wyszukiwania przy dwóch szerokościach panelu.

Test `card_tags_filter_and_remove_without_resizing_the_card` sprawdza górne wyszukiwanie, licznik po kliknięciu tagu, wymiary karty przy długim tytule, wysokość znaczników i usunięcie pojedynczego przypisania przez × wraz z historią.

KA-10 — Sprawdzić układ, filtrowanie i odczyt koloru po ponownym otwarciu. [ADR-0034](../../../../adr/0034-kolory-tagow.md).
Odbiór KA-10 — wide_sidebar_sorts_tags_and_persists_the_chosen_color sprawdził kolumny, pełny cykl sortowania i wybór koloru z ponownym otwarciem biblioteki.

KA-11 — Sprawdzić pozycje komórek, wybór koloru i cykl sortowania.
Odbiór KA-11 — test tabeli potwierdził odrębne wiersze, osobną liczbę, trzy kliknięcia i zapis koloru. Formatowanie poprawne.

KA-12 — Sprawdzić zapis i odczyt drzewa, odrzucenie cyklu i czwartego poziomu oraz filtrowanie i liczniki. [ADR-0035](../../../../adr/0035-hierarchia-tagow.md).

KA-13 — Sprawdzić kliknięcie liczby i odtworzenie ustawień po zapisie.
Odbiór KA-12/13 — test three_level_tags_persist_filter_and_count_each_record_once sprawdził drzewo, zabezpieczenia i liczenie. Test wide_sidebar_sorts_tags_and_persists_the_chosen_color sprawdził kliknięcie liczby i pustego miejsca, odznaczenie, kolejność i przeciąganie granicy nagłówka. Testy settings objęły odtworzenie preferencji. 104 testy offline przeszły.

KA-14 — Sprawdzić gest przeniesienia gałęzi na wiersz rodzica, zapis po ponownym odczycie, brak przełączenia filtra i odrzucenie niedozwolonego celu.
Odbiór KA-14 — Test wide_sidebar_sorts_tags_and_persists_the_chosen_color przeciągnął wolną część wiersza w tabeli egui ze zmienioną kolejnością kolumn. Sprawdził brak zapisu przed upuszczeniem, rodzica po odczycie bazy i liczbę wybranych filtrów. Test three_level_tags_persist_filter_and_count_each_record_once sprawdził dozwolone przeniesienie gałęzi oraz blokadę cyklu, czwartego poziomu i przeniesienia pod siebie. cargo fmt --check poprawne, 107 testów zaliczonych, 6 pominiętych.

KA-15 — W tabeli dłuższej od panelu przeciągnąć niższy wiersz do wyższego. Porównać położenie celu podczas ruchu i sprawdzić rodzica po upuszczeniu.
Test long_tag_table_stays_still_while_dragging_a_row odtworzył usterkę przed zmianą. Po wyłączeniu drag_to_scroll dla tabeli test potwierdził stałą pozycję celu, zapis rodzica i przewijanie kółkiem. cargo fmt --check poprawne, 108 testów zaliczonych, 6 pominiętych.

KA-16 — Sprawdzić oba kierunki rysowanej ikony, reakcję na kliknięcie i brak zmiany filtra przy zwijaniu.
Test branch_icon_toggles_children_and_keeps_filter sprawdził geometrię obu ikon, zwinięcie grupy Programowanie i stan filtra po kliknięciu. cargo fmt --check poprawne, 109 testów zaliczonych, 6 pominiętych.

KA-17 — Porównać położenie nazw grupy i liścia na tym samym poziomie przed i po zwinięciu grupy.
Test branch_icon_toggles_children_and_keeps_filter porównał pozycje nazw Programowanie i bibliografia przed i po kliknięciu strzałki. cargo fmt --check poprawne, 109 testów zaliczonych, 6 pominiętych.

KA-18 — Sprawdzić kolejność ciepłych i chłodnych próbek, sąsiedztwo zbliżonych barw oraz przypisanie oryginalnego identyfikatora po kliknięciu próbki.
Test hue_order_covers_every_stored_color_once sprawdził kompletność kolejności i sąsiedztwo Porcelany i Błękitu. Test wide_sidebar_sorts_tags_and_persists_the_chosen_color potwierdził zapis właściwej próbki po wyborze. cargo fmt --check poprawne, 110 testów zaliczonych, 6 pominiętych.

## Wydzielenie prawej karty publikacji

[ADR-0043](../../../../adr/0043-karta-publikacji.md)

- [x] KA-19 — kliknąć tag na karcie, sprawdzić wyniki tabeli i przejście z widoków problemów i duplikatów.

Odbiór 2026-12-06. Kliknięty tag zawęził tabelę z zachowaniem wcześniej wybranego tagu. W widokach problemów i duplikatów wcześniejsze filtry zostały wyczyszczone. Wynik otworzył się w bibliotece dla aktywnego opisu i w koszu dla usuniętego. Sprawdzono w `card_tags_filter_and_remove_without_resizing_the_card` i `card_tag_from_special_view_starts_a_filter_in_library_or_trash`.

W katalogu `prototypes/biblioteka` polecenie `cargo test --locked layout_tests::publication_card` potwierdziło działanie czterech testów okna. `cargo fmt --check` zakończyło się poprawnie. W pełnym przebiegu `cargo test --locked` przeszły 143 testy, a 8 oznaczonych `#[ignore]` pominięto.

## Odbiór poprawek użyteczności

- [x] KA-20 — Przy szerokości okna 840 punktów nagłówki „Nazwa”, „Kolor” i „Liczba” są czytelne, także po zmianie sortowania. Włączenie filtra usuwa z zaznaczenia opisy poza wynikami i opróżnia kartę, gdy filtr ukryje otwarty opis.

[Decyzja o dostępności Windows](../../../../adr/0044-dostepnosc-windows.md)

- [x] KA-21 — W bibliotece wzorcowej przewinąć krótki panel i wybrać tag z listy.

Test `narrow_sidebar_displays_full_tag_headers_and_preserves_saved_widths` sprawdził rozmiar 840 × 480, własną kolejność i proporcje kolumn oraz widoczność strzałki sortowania. `tag_filter_keeps_only_matching_members_of_a_selection` sprawdził przefiltrowanie grupy z zachowaniem pasującej karty. W oknie Windows przewinięto lewy panel kółkiem, kliknięto „bibliografia” i potwierdzono zmianę licznika z trzech publikacji na jedną. Powtarza to test `short_window_reaches_tag_rows_below_collections`.
