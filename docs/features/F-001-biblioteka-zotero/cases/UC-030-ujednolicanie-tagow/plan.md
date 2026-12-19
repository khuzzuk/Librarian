# UC-030 Plan ujednolicania tagów

[Specyfikacja](spec.md) · [Synchronizacja](../../../../adr/0003-synchronizacja.md) · [Reguły kosza](../../../../adr/0011-reguly-kosza.md)

- [ ] KA-01 — Połączyć wykrywanie wariantów z zakończeniem [importu](../UC-001-import/plan.md) i [odświeżenia](../UC-003-odswiezanie/plan.md). Zaimportować „Łódź” i „Lodz”, sprawdzić obie pisownie na liście, następnie dodać w Zotero „LODZ” i odświeżyć. Sprawdzić trzy warianty i pierwotne przypisania.
- [ ] KA-02 — Udostępnić podsumowanie z listy wariantów i z edycji opisu. Dla każdej ścieżki porównać liczbę ze zbiorem opisów do zmiany i anulować. Sprawdzić przypisania oraz brak nowych wersji po anulowaniu.
- [ ] KA-03 — Przetestować cztery opisy w różnych kolekcjach oraz poza kolekcjami. Przypisać im odpowiednio „Łódź”, „Lodz”, oba warianty oraz inny tag. Przenieść opis z oboma wariantami do kosza. Wybrać „Łódź”, sprawdzić licznik dwóch opisów i zatwierdzić. Sprawdzić pojedyncze przypisania, obecność zmienionego opisu w koszu, historię obu zmienionych opisów i efekt eksportu na koncie testowym.
- [ ] KA-04 — Powiązać komunikat z listą. Przy dwóch grupach sprawdzić licznik 2 i widoczność dotychczasowego widoku. Kliknąć „Przejrzyj” i porównać obie grupy z danymi. Powtórzyć po imporcie i odświeżeniu.
- [ ] KA-05 — Dodać oznaczanie pary jako celowo różnej. Oznaczyć jedyną parę „Łódź” i „Lodz”, ponownie otworzyć bibliotekę i odświeżyć. Sprawdzić zachowanie obu nazw i brak komunikatu. Wprowadzić drugą, niezależną parę i sprawdzić, że kolejne odświeżenie zgłasza jedną grupę.
- [ ] KA-06 — Cofnąć oznaczenie pary „Łódź” i „Lodz”, porównać przypisania i odświeżyć bibliotekę. Sprawdzić, że para znów widnieje w propozycjach.
- [ ] KA-07 — Dla rozróżnionej pary „Łódź” i „Lodz” zaimportować „LODZ”. Na tym samym zestawie początkowym sprawdzić trzy wybory. Po połączeniu sprawdzić zastąpienie „LODZ” wskazanym tagiem i zachowanie pierwotnej pary. Po zachowaniu osobno sprawdzić obecność wszystkich trzech nazw po odświeżeniu.
- [ ] KA-08 — Dodać listę par do menu panelu tagów. Oznaczyć jedyną parę jako celowo różną, odświeżyć bibliotekę i przy braku komunikatu otworzyć listę z menu. Sprawdzić obecność pary i dostępność cofnięcia oznaczenia.
- [ ] KA-09 — Przygotować opis A z „Łódź”, B z „Lodz” oraz C w koszu z obiema nazwami. Przypisać A do dwóch kolekcji. Na liście wariantów sprawdzić „Łódź (2)” i „Lodz (2)”.
- [ ] KA-10 — Dla tych trzech opisów wybrać „Łódź” i rozwinąć podsumowanie. Sprawdzić dwa tytuły, B i C, z oznaczeniem kosza przy C. Anulować i sprawdzić pierwotne przypisania.

## Wynik weryfikacji z 4 grudnia 2026

`cargo test tag_edit::tests` sprawdza globalny zakres zmiany, dokładny zbiór zmienianych opisów, przypisania w koszu, historię i kolejkę eksportu. Test trzeciego wariantu sprawdza ochronę celowo odmiennej pary, dołączenie nowej pisowni do jednej ze stron i cofnięcie oznaczenia (część KA-02, KA-03, KA-05–KA-07 i KA-10).

Do wspólnego odbioru pozostają obie ścieżki otwarcia podsumowania, widoczność komunikatu po odświeżeniu, menu, liczniki i rozwijana lista tytułów.

Sprawdzić zmianę nazwy, hierarchię, kolor i odrzucenie zajętej nazwy.
Odbiór — rename_preserves_assignments_color_and_children potwierdził zmianę nazwy, zachowanie przypisań, koloru i drzewa oraz odrzucenie kolizji. 106 testów offline przeszło.

KA-11 — Otworzyć edycję, wpisać nową nazwę bez kliknięcia w pole i nacisnąć Enter. Sprawdzić zapisaną wartość.
Test rename_by_typing_and_enter_without_clicking_field otworzył edycję tagu Łódź, wpisał Miasto bez kliknięcia i sprawdził zapis po Enterze. cargo fmt --check poprawne, 111 testów zaliczonych, 6 pominiętych.
