# ADR-0020 — Konflikt zmian bez ustalonej kolejności

Status — zastąpiony przez [ADR-0063](0063-usuniecie-zotero.md)

## Kontekst i opcje

Gdy obie strony zmieniły ten sam opis, a ich kolejności nie da się ustalić, automatyczny wybór kopii lokalnej lub zdalnej może utracić poprawkę.

## Decyzja i konsekwencje

Program zachowuje oba pełne opisy, wstrzymuje eksport spornej pozycji i umożliwia wybór w „Do poprawienia”. Pozostałe pozycje mogą się synchronizować. Przy rozstrzygalnej kolejności nadal obowiązuje [ADR-0004](0004-nowsza-wersja-opisu.md).

[Odświeżanie](../features/F-001-biblioteka-zotero/cases/UC-003-odswiezanie/plan.md) · [Eksport](../features/F-001-biblioteka-zotero/cases/UC-004-eksport-zmian/plan.md)
