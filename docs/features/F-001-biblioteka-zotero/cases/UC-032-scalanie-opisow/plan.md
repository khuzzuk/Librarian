# UC-032 Scalanie opisów

[Specyfikacja](spec.md) · [Plan wykrywania par](../UC-031-mozliwe-duplikaty/plan.md)

- [ ] KA-01 — Na koncie testowym zanotować klucze obu pozycji, wybrać drugą jako docelową i po synchronizacji sprawdzić jej klucz.
- [ ] KA-02 — Przy różnych tytułach i latach wybrać tytuł z pierwszego i rok z drugiego. Anulować, porównać opisy, powtórzyć i zatwierdzić. Sprawdzić wybrane wartości.
- [ ] KA-03 — Przygotować po jednym wspólnym i po jednym odrębnym tagu oraz analogiczny zestaw kolekcji. Porównać trzy tagi i trzy kolekcje w programie oraz po eksporcie w Zotero.
- [ ] KA-04 — Po zapisie sprawdzić oznaczenie i odsyłacz w lokalnym koszu, a po eksporcie sprawdzić oba klucze i stan kosza na koncie testowym.
- [ ] KA-05 — Przygotować pliki z przykładu w specyfikacji. Anulować podgląd i sprawdzić nazwy. Powtórzyć, zatwierdzić i porównać nazwy, zawartość oraz listę zasobów zachowanego opisu.
- [ ] KA-06 — Przerwać proces po pierwszej zmianie nazwy oraz osobno po eksporcie pierwszej zmiany. Wznowić i sprawdzić liczbę plików, wpisów w historii i stan obu pozycji.
- [ ] KA-07 — Przygotować katalogi 0123/ i 0456/ oraz plik obok nich. Sprawdzić wskazanie obu ścieżek i brak zmian w plikach, opisach i koszu. Ręcznie przenieść materiały pod numer zachowanego opisu, usunąć pusty drugi katalog i ponowić próbę.

[ADR o odwracalnym scaleniu](../../../../adr/0014-wygasniecie-cofniecia-scalenia.md)

## Wynik weryfikacji z 4 grudnia 2026

`cargo test file_view::tests::merge_chooses_identity` zachowuje drugi klucz i numer katalogowy, tytuł z pierwszego opisu i oba odrębne tagi. Przed zatwierdzeniem podgląd nie planuje żadnego zadania, po zatwierdzeniu test odczytuje materiał pierwszego opisu pod kolejnym wolnym wariantem nazwy (część KA-01–KA-05).

Odbiór obejmuje weryfikację obu pozycji po synchronizacji, wariant nakładających się kolekcji, oba punkty przerwania i wskazanie obu kolidujących katalogów w oknie.
