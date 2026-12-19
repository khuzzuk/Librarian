# ADR-0061 — Przypisanie i podmiana PDF-u istniejącego opisu przez dziennik importu

Status — przyjęty na podstawie decyzji właściciela, 2026-12-09. Uzupełnia [ADR-0038](0038-przenoszenie-importu.md) i [ADR-0039](0039-weryfikacja-przeniesienia.md).

## Kontekst

Użytkownik chce przypisać PDF z folderu importowego do istniejącego opisu jako pierwszy lub kolejny plik albo podmienić nim dotychczasowy PDF. Przeniesienie pliku, ewentualne nadanie numeru opisowi i odłożenie podmienianego pliku muszą dać się wznowić po blokadzie lub przerwie, podobnie jak import nowego opisu.

## Rozważane opcje

1. Osobne zlecenie w `file_job` ([ADR-0023](0023-dziennik-operacji-na-materialach.md)). Dziennik obsługuje tylko zmiany nazw w obrębie Katalogu i nie zna kopii roboczej między woluminami.
2. Rozszerzenie wpisu `inbox_move` o opcjonalny opis podmienianego pliku. Zachowuje przenoszenie zależne od woluminu, SHA-256 i wznawianie przy skanie importu.
3. Podmiana przez nadpisanie pliku. Nie pozwala odzyskać poprzedniej wersji i narusza zasadę przenoszenia bez zastępowania celu.

Dla podmienianego pliku rozważano też systemowy Kosz Windows i zachowanie go jako kolejnego wariantu z literą.

## Decyzja i uzasadnienie

Wybieramy opcję 2. Wpis `inbox_move` otrzymuje opcjonalne pole `replaced` z sygnaturą systemową i SHA-256 dotychczasowego pliku. Wcześniejsze wpisy bez tego pola zachowują dotychczasowy przebieg. Przed umieszczeniem nowego pliku program odkłada do `bin` w Katalogu plik docelowy tylko wtedy, gdy zgadza się jego sygnatura systemowa albo rozmiar i SHA-256. Podmiana identycznym PDF-em jest odrzucana, dlatego wznowienie nie pomyli nowego pliku z poprzednim. Folder `bin` jest już używany przy trwałym usuwaniu ([ADR-0012](0012-trwale-usuniecie.md)), więc właściciel wybrał go jako miejsce odkładania.

Opis bez sygnatury otrzymuje kolejny wolny numer w tej samej transakcji co wpis dziennika. Opis z numerem pozostaje bez zmian.

## Konsekwencje i powiązania

- Ponowienie oczekującej podmiany odbywa się przy kolejnym otwarciu importu, tak jak przy imporcie nowego opisu.
- Przy zajętej nazwie w `bin` plik otrzymuje dopisek ` (2)`, ` (3)`…, wyznaczany w chwili odkładania.
- Podmiana pliku współdzielonego przez kilka opisów dotyczy ich wszystkich. Monit podaje ich liczbę.

[Plan UC-039](../features/F-001-biblioteka-zotero/cases/UC-039-pdf-do-opisu/plan.md) · [Plan UC-038](../features/F-001-biblioteka-zotero/cases/UC-038-folder-importowy/plan.md)
