# ADR-0049 — Kolejność kolumn w bibliotece

Status — przyjęty na podstawie decyzji użytkownika o ręcznym układaniu kolumn i reguły wspólnego układu kolekcji z [ADR-0018](0018-ustawienia-kolumn.md).

Schemat 13 SQLite dodaje tabelę `column_order` z kluczem pola i pozycją. Osobna tabela pozwala zmieniać kolejność niezależnie od ustawienia widoczności. Zapis całej kolejności następuje w jednej transakcji po upuszczeniu. Zapisujemy także pola ukryte. Nowe klucze trafiają na koniec w kolejności domyślnej. Starsza biblioteka bez zapisanej kolejności zaczyna od układu domyślnego. [Plan UC-013](../features/F-001-biblioteka-zotero/cases/UC-013-kolumny-tabeli/plan.md)
