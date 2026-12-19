# ADR-0023 — Wznawianie zmian nazw materiałów

Status — przyjęty

## Kontekst i opcje

SQLite i system plików mają osobne granice transakcji. Sama zmiana opisów przed przeniesieniem zasobów pozostawia niespójny kosz, gdy Windows blokuje plik.

## Decyzja i uzasadnienie

Przed przeniesieniem zapisujemy zlecenie, oczekiwane opisy, tożsamość każdego źródła i docelową ścieżkę. Windows przenosi wpis bez zastąpienia istniejącej ścieżki. Po przerwie porównujemy identyfikator pliku na woluminie, aby rozpoznać wykonany krok. Dopiero po wszystkich przeniesieniach jedna transakcja aktualizuje opisy, historię, rezerwacje i kolejkę eksportu. Operacje zbiorcze mogą ponawiać zlecenia osobno.

## Powiązania

[Kosz](../features/F-001-biblioteka-zotero/cases/UC-022-trwale-usuniecie/plan.md) · [Scalanie](../features/F-001-biblioteka-zotero/cases/UC-032-scalanie-opisow/plan.md) · [Cofnięcie](../features/F-001-biblioteka-zotero/cases/UC-034-cofniecie-scalenia/plan.md)
