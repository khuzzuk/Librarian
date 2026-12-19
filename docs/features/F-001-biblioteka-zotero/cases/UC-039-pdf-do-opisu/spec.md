# Specyfikacja — UC-039 Przypisanie PDF-u z folderu importowego do istniejącego opisu

[Intencja](intent.md)

## Zachowanie

Aktor: użytkownik biblioteki z wybranym Katalogiem i folderem importowym.

Warunki początkowe: w folderze importowym jest zwykły PDF, a w bibliotece aktywny opis poza koszem.

Przebieg podstawowy z importu:

1. W wierszu PDF-u użytkownik wybiera „Przypisz do opisu…”.
2. Wyszukiwarka opisów jest wstępnie wypełniona tytułem szkicu. Wyniki pokazują sygnaturę, tytuł, autora i rok aktywnych opisów pasujących do tytułu, autora lub numeru.
3. Po wyborze opisu pojawia się monit z nazwą PDF-u, tytułem opisu i jego dotychczasowymi PDF-ami.
4. Użytkownik wybiera jedną z decyzji: dodanie pliku pod wskazaną nazwą, podmianę jednego z istniejących PDF-ów albo anulowanie.
5. Po zatwierdzeniu importer przenosi plik, zamyka się i biblioteka zaznacza opis.

Przebieg podstawowy z biblioteki: przy zaznaczonym opisie menu Materiały zawiera „Dołącz PDF z folderu importowego…”. Formularz pokazuje PDF-y folderu importowego, a wybór pliku otwiera ten sam monit.

Reguły nazwy:

- Pierwszy PDF opisu otrzymuje nazwę `NNNN.pdf`, a kolejny pierwszą wolną nazwę `NNNNa.pdf`…`NNNNz.pdf` zgodnie z [ADR-0007](../../../../adr/0007-numer-katalogowy.md).
- Opis bez sygnatury otrzymuje kolejny wolny numer według [ADR-0009](../../../../adr/0009-przydzial-numerow.md) w tej samej transakcji co przeniesienie. Monit zapowiada nadanie numeru.
- Podmiana zachowuje nazwę wskazanego PDF-u. Dotychczasowy plik trafia do `bin` w Katalogu, a przy zajętej nazwie otrzymuje dopisek ` (2)`, ` (3)`…

## Warianty i błędy

- Opis współdzielący numer z innymi opisami: monit podaje liczbę pozostałych opisów korzystających z tych plików.
- PDF identyczny z podmienianym plikiem: podmiana jest niedostępna i komunikat wskazuje istniejący plik.
- Opis w koszu, z konfliktem wersji, z nieprawidłowym lub powtórzonym numerem: przypisanie jest niedostępne, a komunikat wskazuje przyczynę.
- Zmieniony PDF lub opis po otwarciu monitu: zapis jest odrzucany bez zmian w plikach i opisie.
- Zablokowany plik źródłowy lub podmieniany: opis i dziennik pozostają zapisane, a importer wznawia operację jak w [UC-038](../UC-038-folder-importowy/spec.md) KA-04 i KA-06. Wznowienie nie odkłada do `bin` nowego pliku.
- Anulowanie wyszukiwarki lub monitu pozostawia pliki i bibliotekę bez zmian.

## Kryteria akceptacji

- KA-01 — Opis z numerem i bez PDF-u: przypisanie z importu przenosi plik jako `NNNN.pdf`, usuwa go z folderu importowego i nie zmienia opisu.
- KA-02 — Opis z PDF-em: monit oferuje dodanie pliku pod pierwszą wolną nazwą z literą oraz podmianę każdego istniejącego PDF-u. Wybór dodania zachowuje dotychczasowe pliki.
- KA-03 — Wybór podmiany zapisuje nowy plik pod nazwą wskazanego PDF-u, a dotychczasowy przenosi do `bin` z zachowaniem treści. Zajęta nazwa w `bin` otrzymuje dopisek z numerem.
- KA-04 — Opis bez sygnatury otrzymuje kolejny wolny numer zapisany w polu archiwum lub abstrakcie, a plik nazwę `NNNN.pdf`. Historia opisu zawiera poprzednią wersję.
- KA-05 — Przy zablokowanym podmienianym pliku zapis zgłasza oczekującą operację. Po zwolnieniu blokady wznowienie kończy podmianę raz, bez odkładania nowego pliku do `bin`.
- KA-06 — Z menu Materiały dla zaznaczonego opisu można wybrać PDF z folderu importowego i przejść przez ten sam monit. Po zapisie karta opisu pokazuje nowy plik.
- KA-07 — Anulowanie wyszukiwarki lub monitu oraz próba podmiany identycznym PDF-em pozostawiają pliki i opis bez zmian.
- KA-08 — Przyciski decyzji monitu mają wspólną szerokość dobraną do najdłuższej etykiety i zawijają się całymi przyciskami.

## Otwarte pytania

Brak. Właściciel wybrał oba miejsca uruchomienia, odkładanie podmienianego pliku do `bin` i nadawanie numeru opisom bez sygnatury (2026-12-09).
