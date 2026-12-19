# ADR-0019 — Zapamiętanie katalogu materiałów

Status — przyjęty

## Kontekst i opcje

Biblioteka ma pracować offline z płaskim katalogiem użytkownika. Można utrzymywać kopię indeksu plików w SQLite lub odczytywać bezpośrednią zawartość katalogu do pamięci.

## Decyzja i uzasadnienie

SQLite przechowuje ścieżkę katalogu dla danej biblioteki. Aplikacja odczytuje nazwy przy otwarciu biblioteki, wskazaniu katalogu i na żądanie „Odśwież”. Indeks w pamięci grupuje ścieżki według numeru. Pozwala to odróżnić błąd odczytu katalogu od pomyślnego odczytu pustego katalogu. Ścieżki materiałów pozostają lokalne.

## Konsekwencje

Zestaw widoczny między odświeżeniami jest stabilny. Ponowne otwarcie pliku wymaga sprawdzenia jego dostępności. [Plan dopasowania](../features/F-002-czytnik-pdf/cases/UC-002-dopasowanie/plan.md) · [Plan wydania](../plan-pierwszego-wydania.md)
