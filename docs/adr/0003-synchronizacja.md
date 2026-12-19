# ADR-0003 — Dwukierunkowa wymiana danych z kontem Zotero

Status — zastąpiony przez [ADR-0063](0063-usuniecie-zotero.md)  
Data — 2026-12-03

## Kontekst i opcje

[ADR-0002](0002-konto-zotero.md) określa źródło importu. Jednorazowy import oraz okresowe pobieranie umożliwiają odczyt danych. Użytkownik chce również zapisywać na koncie zmiany wprowadzane w programie.

## Decyzja

Jedynym punktem integracji z Zotero jest konto online. Program utrzymuje własne dane na dysku. Polecenie „Odśwież” pobiera nowe pozycje i stosuje nowsze zmiany z konta. Każda zapisana przez użytkownika zmiana danych bibliotecznych w programie podlega eksportowi na konto.

## Konsekwencje

Program potrzebuje dostępu do odczytu i zapisu oraz sposobu ustalenia kolejności zmian. Szczegóły porównywania wersji i wznawiania eksportu pozostają do ustalenia.

[Plan odświeżania](../features/F-001-biblioteka-zotero/cases/UC-003-odswiezanie/plan.md) · [Plan eksportu](../features/F-001-biblioteka-zotero/cases/UC-004-eksport-zmian/plan.md)
