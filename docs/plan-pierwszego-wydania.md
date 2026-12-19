# Plan pierwszego wydania na Windows 11

Celem pierwszej wersji jest praca z osobistą biblioteką Zotero i lokalnymi materiałami w jednej aplikacji napisanej w Rust. Etapy określają kolejność dostarczania funkcji. Szczegółowe kryteria odbioru są w [planie biblioteki](features/F-001-biblioteka-zotero/plan.md) i [planie czytnika](features/F-002-czytnik-pdf/plan.md).

## Przygotowanie pierwszego etapu

- [ ] Przygotować bibliotekę wzorcową na koncie testowym i jej oczekiwany obraz w aplikacji. Uwzględnić publikację w wielu kolekcjach, opis bez kolekcji i różne typy publikacji.
- [ ] Przed pierwszym kodem zapisać osobne ADR dla interfejsu na Windows, trwałego zapisu biblioteki oraz autoryzacji do Zotero i ochrony poświadczeń. Oprzeć wybory na próbach uruchomienia, ponownym otwarciu biblioteki offline i uprawnieniach do odczytu oraz zapisu na koncie testowym.
- [ ] Uzgodnić zapisy specyfikacji importu z późniejszymi ustaleniami o polach i ręcznym odświeżaniu. Dopisać zachowanie przy błędnym rekordzie i przerwaniu pobierania. Utworzyć projekt Cargo po przyjęciu decyzji potrzebnych do pierwszego przypadku.

## 1. Biblioteka na Windows 11

Próba techniczna — [uruchomienie szkicu i oczekiwany obraz biblioteki](../prototypes/biblioteka/README.md). Sprawdzono okno na Windows 11 i ponowne otwarcie SQLite. Przyjęto [ADR-0015](adr/0015-okno-windows.md) i [ADR-0016](adr/0016-lokalna-biblioteka.md). [ADR-0017](adr/0017-autoryzacja-zotero.md) przyjęto po próbie rzeczywistego odczytu i uzgodnieniu symulacji zapisu.

- [ ] Uruchomić pierwsze okno po polsku, otworzyć pustą bibliotekę bez sieci, następnie połączyć konto testowe i pobrać osobistą bibliotekę. Udostępnić drzewo, tabelę, szczegóły i ponowne otwarcie lokalnych danych.
- [ ] Odbiór na Windows 11. Odłączyć sieć po imporcie. Po ponownym uruchomieniu odnaleźć ten sam opis przez podkolekcję i przez „Cała biblioteka”, porównać pola i tagi ze wzorcem. Start offline z F-001/UC-024 sprawdzić tu po raz pierwszy, a pełny przypadek odebrać w etapie 3.

F-001 — [UC-001](features/F-001-biblioteka-zotero/cases/UC-001-import/plan.md), [UC-002](features/F-001-biblioteka-zotero/cases/UC-002-przegladanie/plan.md), [UC-012](features/F-001-biblioteka-zotero/cases/UC-012-bez-kolekcji/plan.md), [UC-013](features/F-001-biblioteka-zotero/cases/UC-013-kolumny-tabeli/plan.md), [UC-014](features/F-001-biblioteka-zotero/cases/UC-014-sortowanie/plan.md).

## 2. Pliki i numery katalogowe

- [x] Wskazać płaski katalog materiałów. Powiązać pliki i katalogi według numeru, wprowadzić listę zasobów i widok błędów.
- [ ] Odbiór na Windows 11. Rozpoznać numer 0001 z zerami wiodącymi, sprawdzić pierwszeństwo pola archiwum, warianty plików i otwarcie katalogu w systemie. Pokazać brakujący materiał i konflikt numerów. Otwarcie PDF w czytniku odebrać w etapie 5.

F-002 — [UC-002](features/F-002-czytnik-pdf/cases/UC-002-dopasowanie/plan.md), [UC-003](features/F-002-czytnik-pdf/cases/UC-003-otwarcie-systemowe/plan.md), [UC-004](features/F-002-czytnik-pdf/cases/UC-004-wybor-materialu/plan.md), [UC-005](features/F-002-czytnik-pdf/cases/UC-005-do-poprawienia/plan.md).

## 3. Edycja, historia i synchronizacja

- [ ] Połączyć edycję i tworzenie opisów z historią, eksportem oraz odświeżaniem. Domknąć start offline, ponowienie przerwanych operacji i obsługę konfliktów numeracji.
- [ ] Odbiór na Windows 11. Utworzyć opis bez internetu, połączyć konto i sprawdzić pojedynczą pozycję po eksporcie. Zmienić opis w obu kierunkach, sprawdzić wybór nowszej wersji, pięć poprzednich wersji i wznowienie po przerwaniu sieci.

F-001 — [UC-003](features/F-001-biblioteka-zotero/cases/UC-003-odswiezanie/plan.md), [UC-004](features/F-001-biblioteka-zotero/cases/UC-004-eksport-zmian/plan.md), [UC-005](features/F-001-biblioteka-zotero/cases/UC-005-historia-opisu/plan.md), [UC-006](features/F-001-biblioteka-zotero/cases/UC-006-przywracanie/plan.md), [UC-016](features/F-001-biblioteka-zotero/cases/UC-016-edycja-metadanych/plan.md), [UC-017](features/F-001-biblioteka-zotero/cases/UC-017-nowy-opis/plan.md), [UC-024](features/F-001-biblioteka-zotero/cases/UC-024-start-offline/plan.md), [UC-025](features/F-001-biblioteka-zotero/cases/UC-025-nowy-numer/plan.md), [UC-026](features/F-001-biblioteka-zotero/cases/UC-026-powiazanie-opisow/plan.md).

F-002 — [UC-006](features/F-002-czytnik-pdf/cases/UC-006-opis-dla-materialu/plan.md).

## 4. Organizacja kolekcji i kosz

- [x] Wdrożyć operacje na drzewie i przypisaniach, następnie usuwanie, przywracanie oraz rozstrzyganie konfliktu usunięcia z edycją.
- [ ] Odbiór na Windows 11. Przeciągnąć opis do drugiej kolekcji, sprawdzić oba przypisania po synchronizacji, a następnie przejść przez kosz i przywrócenie. Trwałe usuwanie z wariantami obsługi plików sprawdzić na danych testowych.

F-001 — [UC-007](features/F-001-biblioteka-zotero/cases/UC-007-tworzenie-kolekcji/plan.md), [UC-008](features/F-001-biblioteka-zotero/cases/UC-008-zmiana-nazwy-kolekcji/plan.md), [UC-009](features/F-001-biblioteka-zotero/cases/UC-009-przenoszenie-kolekcji/plan.md), [UC-010](features/F-001-biblioteka-zotero/cases/UC-010-przypisanie/plan.md), [UC-011](features/F-001-biblioteka-zotero/cases/UC-011-odpiecie/plan.md), [UC-018](features/F-001-biblioteka-zotero/cases/UC-018-kosz/plan.md), [UC-019](features/F-001-biblioteka-zotero/cases/UC-019-usuniecie-lokalne/plan.md), [UC-020](features/F-001-biblioteka-zotero/cases/UC-020-przywrocenie-z-kosza/plan.md), [UC-021](features/F-001-biblioteka-zotero/cases/UC-021-konflikt-usuniecia/plan.md), [UC-022](features/F-001-biblioteka-zotero/cases/UC-022-trwale-usuniecie/plan.md), [UC-023](features/F-001-biblioteka-zotero/cases/UC-023-zbiorcze-usuwanie/plan.md).

## 5. Wyszukiwanie i czytanie

- [x] Po dopasowaniu zasobów połączyć wyszukiwanie metadanych i tekstu PDF z otwarciem konkretnego trafienia w czytniku. Następnie wprowadzić filtrowanie i porządkowanie tagów.
- [ ] Odbiór na Windows 11. Bez sieci znaleźć frazę z lokalnego PDF, otworzyć właściwy fragment i wznowić ostatnią aktywną kartę po restarcie. Na wynikach sprawdzić filtr dwóch tagów i licznik publikacji.

F-001 — [UC-015](features/F-001-biblioteka-zotero/cases/UC-015-wyszukiwanie/plan.md), [UC-027](features/F-001-biblioteka-zotero/cases/UC-027-filtrowanie-tagow/plan.md), [UC-028](features/F-001-biblioteka-zotero/cases/UC-028-przypisywanie-tagow/plan.md), [UC-029](features/F-001-biblioteka-zotero/cases/UC-029-usuwanie-tagu/plan.md), [UC-030](features/F-001-biblioteka-zotero/cases/UC-030-ujednolicanie-tagow/plan.md).

F-002 — [UC-001](features/F-002-czytnik-pdf/cases/UC-001-otwarcie-trafienia/plan.md), [UC-007](features/F-002-czytnik-pdf/cases/UC-007-karty-i-wznawianie/plan.md), [UC-008](features/F-002-czytnik-pdf/cases/UC-008-kopiowanie-tekstu/plan.md).

## 6. Duplikaty, scalanie i cofanie

- [x] Najpierw udostępnić porównanie i wykluczenie pary, następnie scalenie z plikami, koszem i synchronizacją. Cofanie wdrożyć przed udostępnieniem scalania w wydaniu.
- [ ] Odbiór na Windows 11. Scalić parę z różnymi numerami, sprawdzić wynik na koncie i kolejny wolny wariant pliku. Cofnąć operację przed edycją. Na oddzielnej parze sprawdzić wygaśnięcie cofnięcia po poprawce.

F-001 — [UC-031](features/F-001-biblioteka-zotero/cases/UC-031-mozliwe-duplikaty/plan.md), [UC-033](features/F-001-biblioteka-zotero/cases/UC-033-rozne-publikacje/plan.md), [UC-032](features/F-001-biblioteka-zotero/cases/UC-032-scalanie-opisow/plan.md), [UC-034](features/F-001-biblioteka-zotero/cases/UC-034-cofniecie-scalenia/plan.md).

## Decyzje przed kolejnymi etapami

- [ADR-0020](adr/0020-konflikt-kolejnosci.md) opisuje jawny wybór przy nierozstrzygalnej kolejności. Symulator pozwala odtworzyć utratę odpowiedzi zarówno dla publikacji, jak i dla kolekcji.
- [ADR-0021](adr/0021-silnik-pdf.md) opisuje wybór Popplera. Natywny wybór przeniesionego pliku i skojarzonej aplikacji pozostaje do wspólnego sprawdzenia na pulpicie.

- Dla 12 typów bez pola archiwum numer jest zapisywany na początku abstraktu. Odbiór objął pełny obieg zapisu z symulatorem i ponowne otwarcie bazy. [Tworzenie opisu](features/F-001-biblioteka-zotero/cases/UC-017-nowy-opis/plan.md).

## Odbiór wydania

Właściciel dopuścił lokalną symulację konta Zotero dla prób zapisu. Na symulatorze sprawdzamy żądania klienta, stan biblioteki po zapisie, konflikt i odzyskanie po przerwaniu. Rzeczywisty import biblioteki osobistej został wykonany. Wyniki testów symulatora raportujemy osobno od wywołań produkcyjnego API. Próby wymagające interakcji z pulpitem Windows planujemy wspólnie z właścicielem.

- [ ] Wykonać kryteria obu funkcji i wszystkich przypadków. Wyniki i kroki odtworzenia zapisać we właściwych planach. W projekcie Cargo wykonać `cargo fmt --check` i `cargo test`.
- [ ] Na Windows 11 sprawdzić polski interfejs i przejść od pierwszego uruchomienia przez import, edycję offline, wznowienie eksportu, wyszukanie fragmentu PDF i restart.
- [x] Zmierzono import i oba tryby wyszukiwania na 5000 opisów oraz 2500 plikach. Po eksporcie zmienionego tytułu porównano pola odebrane z symulatora z wysłanym opisem i sprawdzono zawartość wszystkich lokalnych plików bajt po bajcie.

Weryfikacja kompilacji Windows 11 z 4 grudnia 2026: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` oraz `cargo build --release` zakończone poprawnie. W zwykłym zestawie przeszło 50 testów. Dodatkowy test skali został wykonany osobno. Próby na pulpicie obejmą m.in. natywne okno wyboru pliku i aplikacji, wklejenie z czytnika do Notatnika oraz przewijanie i przeciąganie w otwartym oknie.

### Pomiar z 4 grudnia 2026

Windows 11 25H2, kompilacja 26200, profil testowy Cargo bez optymalizacji, Poppler 25.07.0. Symulator osobistej biblioteki działał pod adresem pętli zwrotnej. Dane syntetyczne obejmowały 125 jednostronicowych PDF-ów z warstwą tekstową i 2375 plików TXT. Każdy materiał należał do innego opisu.

| Operacja | Wynik jednego przebiegu | Sprawdzenie |
|---|---:|---|
| Pierwszy import do SQLite | 1,27 s | 5000 opisów z 50 stron API. Czas od identyfikacji konta do zatwierdzenia transakcji. |
| Wyszukiwanie podstawowe | 64 ms | Zapytanie „Monografia 4971” odnalazło jeden opis. |
| Pierwsze wyszukiwanie rozszerzone | 24,74 s | „spektrometr” odnalazł 125 publikacji za pośrednictwem PDF-ów. Czas obejmuje ekstrakcję tekstu i budowę indeksu. |
| Kolejne wyszukiwanie rozszerzone | 220 ms | Fraza „spektrometr fotonowy” odnalazła 125 publikacji w gotowym indeksie tej samej sesji. |

W pierwszym przebiegu budowa indeksu i zapytanie trwały 49,71 s. Indeksator odczytywał wtedy dla każdego pliku również obrót stron. Po pozostawieniu tej czynności w czytniku czas tego samego scenariusza wyniósł 24,74 s. Indeksator nadal przetwarza po jednym PDF-ie na raz.

Próbę można powtórzyć bez uruchamiania okna. W katalogu `prototypes/biblioteka` wykonać `cargo test release_scale -- --ignored --nocapture`. Test wymaga programów Poppler w `PATH` i sam tworzy tymczasową bibliotekę oraz pliki. Czasy dotyczą tego zestawu i lokalnego serwera. [Kod próby](../prototypes/biblioteka/src/release_tests.rs)
