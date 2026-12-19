# ADR-0002 — Konto Zotero jako źródło importu

Status — zastąpiony przez [ADR-0063](0063-usuniecie-zotero.md)  
Data — 2026-12-03

## Kontekst i opcje

Opisy bibliograficzne można pobierać z konta Zotero, importować z wyeksportowanego pliku lub odczytywać z lokalnej biblioteki Zotero.

## Decyzja i uzasadnienie

Program pobiera opisy przez połączenie z kontem Zotero. Użytkownik wybrał ten sposób rozpoczęcia importu w wywiadzie produktowym.

## Konsekwencje

Import wymaga dostępu do usługi Zotero i uprawnień do odczytu biblioteki. Sposób autoryzacji i zachowanie programu po pierwszym imporcie pozostają do ustalenia.

[Plan funkcji](../features/F-001-biblioteka-zotero/plan.md) · [Plan importu](../features/F-001-biblioteka-zotero/cases/UC-001-import/plan.md)
