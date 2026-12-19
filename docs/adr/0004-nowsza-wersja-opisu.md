# ADR-0004 — Wybór nowszej wersji całego opisu

Status — zastąpiony przez [ADR-0063](0063-usuniecie-zotero.md) (retencja 5 wersji historii pozostała lokalnie)  
Data — 2026-12-03

## Kontekst i opcje

Przy edycjach tej samej publikacji na dysku i na koncie można scalać pola lub wybierać jeden kompletny opis. Użytkownik wybrał nowszy opis także wtedy, gdy zmiany dotyczą różnych pól.

## Decyzja i konsekwencje

Przy znanej kolejności edycji obowiązuje w całości późniejsza wersja opisu wraz z tagami. Kolejność wysyłania żądań nie przesądza o kolejności edycji. Oczekujący eksport starszej wersji musi ustąpić nowszej wersji na koncie. Program zachowuje bieżący opis oraz pięć ostatnich poprzednich wersji każdej publikacji. Sposób ustalania kolejności i obsługa remisu wymagają doprecyzowania.

[Odświeżanie](../features/F-001-biblioteka-zotero/cases/UC-003-odswiezanie/plan.md) · [Eksport](../features/F-001-biblioteka-zotero/cases/UC-004-eksport-zmian/plan.md) · [Historia](../features/F-001-biblioteka-zotero/cases/UC-005-historia-opisu/plan.md)
