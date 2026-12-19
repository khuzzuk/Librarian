# ADR-0022 — Transakcyjny zapis opisu, historii i eksportu

Status — częściowo zastąpiony przez [ADR-0063](0063-usuniecie-zotero.md) (usunięto kolejkę eksportu Zotero; zachowano lokalny zapis transakcyjny i historię)

## Kontekst i opcje

Praca offline wymaga trwałego zapisu oczekującej wysyłki. Samo wywołanie HTTP po zmianie formularza gubi informację o operacji przy zamknięciu procesu lub utracie odpowiedzi.

## Decyzja i uzasadnienie

SQLite zapisuje pełne dane pozycji w formacie Zotero, projekcję tabeli, poprzedni opis i wpis kolejki w jednej transakcji. Stabilny klucz pozycji jest nadawany przed pierwszą wysyłką. W kolejce zapamiętujemy wersję bazową, kolejny stan oraz token zapisu. Potwierdzenie z serwera dotyczy konkretnej operacji. Po konflikcie obie wersje pozostają dostępne do rozstrzygnięcia zgodnie z [ADR-0020](0020-konflikt-kolejnosci.md).

## Konsekwencje

Model wymaga migracji i prób ponowienia po utracie odpowiedzi. Interfejs pozostaje użyteczny bez sieci. [Plan eksportu](../features/F-001-biblioteka-zotero/cases/UC-004-eksport-zmian/plan.md) · [Historia](../features/F-001-biblioteka-zotero/cases/UC-005-historia-opisu/plan.md)
