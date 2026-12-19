# ADR-0014 — Dostępność cofnięcia po scaleniu

Status — przyjęty  
Data — 2026-12-03

## Kontekst

[ADR-0013](0013-odwracalne-scalenie.md) przewidywał cofnięcie również po edycji zachowanego opisu. Użytkownik dopuścił wygaśnięcie tej możliwości po zapisaniu poprawki.

## Rozważane opcje

Porównanie pól z późniejszą wersją wymagałoby rozstrzygania, które poprawki przenieść do każdego z przywracanych opisów. Zakończenie dostępności cofnięcia przy pierwszej rzeczywistej edycji zachowuje późniejszą pracę.

## Decyzja i uzasadnienie

Zgodnie z wyborem użytkownika pierwsza późniejsza zmiana treści zachowanego opisu kończy możliwość cofnięcia. Dotyczy to również przyjętej zmiany z Zotero. Samo potwierdzenie eksportu scalenia lub restart zachowuje dostępność polecenia. Nadal obowiązuje warunek obecności drugiego opisu w koszu.

## Konsekwencje i powiązania

Trwały zapis scalenia obejmuje oba klucze, dane do odtworzenia, mapę nazw plików i postęp operacji. Po wygaśnięciu cofnięcia program może zwolnić dane służące wyłącznie do odtworzenia. Zachowuje oznaczenie w koszu i informacje potrzebne do dokończenia synchronizacji.

[Plan scalenia](../features/F-001-biblioteka-zotero/cases/UC-032-scalanie-opisow/plan.md) · [Plan cofnięcia](../features/F-001-biblioteka-zotero/cases/UC-034-cofniecie-scalenia/plan.md)
