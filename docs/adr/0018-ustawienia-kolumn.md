# ADR-0018 — Kolumny zapisane z biblioteką

Status — przyjęty

## Kontekst i opcje

Ustawienia mają obowiązywać w każdej kolekcji po restarcie i należeć do konkretnej biblioteki. Rozważono ustawienia okna egui i zapis w pliku SQLite danej biblioteki.

## Decyzja i uzasadnienie

Zgodnie z KA-03 wybieramy SQLite. Schemat 3 dodaje tabelę widoczności kolumn ze stabilnym kluczem tekstowym. Brak wpisu oznacza ustawienie domyślne. Jedno polecenie zapisu zmienia jedną kolumnę.

## Konsekwencje

Kopia biblioteki zachowuje konfigurację. Wzorzec ma własne ustawienia. [Plan UC-013](../features/F-001-biblioteka-zotero/cases/UC-013-kolumny-tabeli/plan.md)
