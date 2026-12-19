# Zasady pracy nad menedżerem bibliografii

Projekt ma pomagać w pracy z literaturą naukową. Program piszemy w Rust zgodnie z [ADR-0001](docs/adr/0001-rust.md). Te zasady obowiązują w całym projekcie.

## Gdzie zapisywać ustalenia

Nazwy domenowe, w tym „Katalog”, opisuje [słownik projektu](docs/slownik.md).

- Każda funkcja otrzymuje katalog `docs/features/F-NNN-nazwa/` i własne pliki `intent.md`, `spec.md` oraz `plan.md`. Funkcja opisuje zdolność produktu, np. prowadzenie biblioteki publikacji.
- Każdy przypadek użycia otrzymuje osobny komplet tych samych trzech plików w `cases/UC-NNN-nazwa/` pod funkcją nadrzędną. Przypadek opisuje jeden cel użytkownika, np. ręczne dodanie publikacji. Numer przypadku jest lokalny dla funkcji. Przy odwołaniu spoza funkcji użyj obu identyfikatorów.
- Zachowuj nadane identyfikatory. Do dokumentów powiązanych odsyłaj linkami względnymi. Każdy plan funkcji wskazuje przypadki objęte jego zakresem. Przypadek współdzielony przez kilka funkcji ma jeden katalog źródłowy.
- Każdą decyzję architektoniczną zapisz osobno w `docs/adr/NNNN-nazwa.md`. Dotyczy to m.in. granic modułów, interfejsów, modelu trwałych danych, zależności wyznaczających architekturę i obsługiwanych platform. Powiąż ADR z planami, na które wpływa.

## Od potrzeby do odbioru

1. **Intencja.** Zacznij od potrzeb użytkownika. W `intent.md` opisz aktora, problem, oczekiwany rezultat i granice zakresu. Na poziomie przypadku wskaż sytuację, która uruchamia działanie.
2. **Specyfikacja.** W `spec.md` funkcji zapisz wspólne reguły i mierzalne kryteria akceptacji. W specyfikacji przypadku opisz warunki początkowe, przebieg podstawowy, warianty, błędy i stan końcowy. Każdemu kryterium nadaj lokalny identyfikator, np. KA-01. Pytania wpływające na zachowanie rozstrzygnij przed implementacją danego zakresu.
3. **Decyzje.** Kiedy zakres wymaga wyboru architektonicznego, sporządź ADR według [wzoru](docs/templates/adr.md). Zapisz kontekst, realne opcje, rozstrzygnięcie, uzasadnienie i konsekwencje. Przed wdrożeniem decyzji oznacz ją jako przyjętą i podaj podstawę rozstrzygnięcia. Wycofaną propozycję oznacz jako odrzuconą. Przy zmianie przyjętej decyzji dodaj nowy ADR, oznacz poprzedni jako zastąpiony i połącz oba linkami.
4. **Plan.** W `plan.md` funkcji ustal kolejność przypadków i sposób sprawdzenia reguł wspólnych. W planie przypadku wypisz kroki implementacji, zależności i sposób weryfikacji każdego kryterium. Dołącz odpowiednie ADR. Punkty planu powinny dać się osobno odhaczyć.
5. **Implementacja.** Rozpocznij pracę nad przypadkiem, gdy istnieją kompletne dokumenty funkcji i przypadku, a konieczne decyzje mają przyjęte ADR. Ze zmianą wymagań aktualizuj specyfikację i plan w tej samej zmianie co kod.
6. **Odbiór.** Przejdź po kryteriach i w planie wpisz wynik każdego sprawdzenia oraz test lub kroki ręczne pozwalające go powtórzyć. Po powstaniu projektu Cargo sprawdzaj formatowanie (`cargo fmt --check`) i uruchamiaj testy (`cargo test`). Zamknij przypadek po spełnieniu jego kryteriów. Zamknij funkcję po odbiorze wszystkich przypadków w zakresie i sprawdzeniu jej kryteriów wspólnych.

Przy każdej poprawce, nawet najmniejszej, zaktualizuj w tej samej zmianie wszystkie trzy dokumenty właściwego przypadku użycia. W `intent.md` odnotuj potrzebę użytkownika, w `spec.md` oczekiwane zachowanie, a w `plan.md` sposób weryfikacji i jej faktyczny wynik. Dotyczy to również drobnych poprawek UI i regresji. Jeśli zmiana dotyczy reguły wspólnej funkcji, uaktualnij także jej dokumenty.

Punktem wyjścia dla obu poziomów są wzory [intencji](docs/templates/intent.md), [specyfikacji](docs/templates/spec.md) i [planu](docs/templates/plan.md). Zastąp podpowiedzi treścią właściwą dla danego zakresu.

## Budowanie i wdrażanie wersji Windows

Każdą nową wersję Librarian zbuduj w profilu `release` i wdróż do docelowego folderu instalacyjnego `A:\2\Librarian` jako `Librarian.exe`. Dołącz nowe lub zmienione zależności w `Runtime` i zachowaj dane użytkownika w `Data`. Przed zgłoszeniem gotowości porównaj sumy SHA-256 wdrożonego EXE i dołączonych plików z plikami wydania. Jeśli wdrożenie blokuje uruchomiony program lub niedostępny dysk, podaj przeszkodę i oznacz wdrożenie jako oczekujące.

## Zasady interfejsu

Przyciski akcji w jednej grupie mają wspólną, stałą szerokość dobraną do najdłuższej etykiety, użytego kroju pisma i wewnętrznych odstępów. Szerokość pozostaje taka sama po zmianie rozmiaru panelu i w wierszach z mniejszą liczbą akcji. Gdy grupa przestaje się mieścić, przenieś całe przyciski do następnego wiersza.

## Układ przycisków

Przyciski akcji mają kompaktową szerokość mieszczącą pełną etykietę. Powiązane akcje układaj w jednym wierszu, z zawijaniem przy braku miejsca. Nie rozciągaj przycisków do szerokości kolumny.
