# ADR-0016 — Lokalna biblioteka w SQLite

Status — przyjęty  
Data — 2026-12-03

## Kontekst i opcje

Biblioteka ma zachować opisy i wielokrotne przypisania po zamknięciu programu. Rozważamy plik JSON wymieniany w całości oraz SQLite z transakcjami i unikalnymi kluczami.

## Decyzja i uzasadnienie

Wybieramy SQLite z rusqlite. W teście po ponownym otwarciu pliku odczytano trzy publikacje, pustą podkolekcję, podwójne przypisanie i tagi. Utworzenie schematu oraz opcjonalnego zestawu wzorcowego odbywa się w jednej transakcji. Ten sam mechanizm pozwoli zapisać partię importu razem z postępem.

## Konsekwencje i powiązania

Plik bazy wymaga wersjonowania schematu przy jego zmianach. [Etap 1](../plan-pierwszego-wydania.md) · [Import](../features/F-001-biblioteka-zotero/cases/UC-001-import/plan.md)
