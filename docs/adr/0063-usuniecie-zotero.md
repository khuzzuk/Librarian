# ADR-0063 — Usunięcie integracji z Zotero

Status — przyjęty na podstawie polecenia właściciela  
Data — 2026-12-19

## Kontekst

Librarian prowadzi kompletną, autonomiczną bibliotekę w lokalnym pliku SQLite (`Data/biblioteka.sqlite3`) z obsługą Google Drive oraz aplikacji mobilnej. Synchronizacja z Zotero była już wstrzymana w kodzie, a utrzymywanie klienta API Zotero, kolejki eksportu (`outbox`, `collection_outbox`, `remote_delete`), konfliktów synchronizacji, poświadczeń Zotero (`keyring` oraz `zotero-*.dpapi`) oraz panelu połączenia komplikuje kod i interfejs.

## Rozważane opcje

1. Pozostawić wstrzymany kod synchronizacji Zotero i ukryć go w interfejsie — zachowuje zbędne zależności (`keyring`), martwe kolejki zapisu i ryzyko niespójności.
2. Usunąć całkowicie tabelę `zotero_record` oraz format schematu pól — złamałoby istniejące bazy użytkowników i format `bibliografia.json` używany przez aplikację Android.
3. Usunąć w całości integrację sieciową z Zotero, kolejki synchronizacji, obsługę konfliktów Zotero, poświadczenia Zotero oraz powiązany interfejs, zachowując lokalną bazę SQLite (w tym dane rekordów w `zotero_record`), wbudowany schemat typów i polskich etykiet (`schema-pl.json`) oraz wszystkie lokalne funkcje biblioteki (historia wersji, kosz, scalanie, kolekcje, tagi, materiały).

## Decyzja i uzasadnienie

Przyjmujemy opcję 3 na polecenie właściciela projektu. Usuwamy moduły synchronizacji, importu, push i symulatora Zotero (`sync.rs`, `import_panel.rs`, `collision.rs`, `zotero/push.rs`, `zotero/simulator.rs`, `zotero/tests.rs`), zależność `keyring` oraz zapis/odczyt klucza Zotero (`zotero-*.dpapi`), pozostawiając pomocnik Windows DPAPI dla Google Drive. Lokalny moduł rekordów zachowuje `schema-pl.json` oraz zapis/odczyt danych w istniejących tabelach SQLite bez migracji niszczącej dane użytkownika. Edycja, usuwanie, przywracanie i zarządzanie kolekcjami działają wyłącznie lokalnie bez wpisów do kolejek `outbox`, `collection_outbox`, `remote_delete` i `conflict`.

## Konsekwencje i powiązania

Program nie łączy się z `api.zotero.org`, nie przechowuje kluczy Zotero i nie pokazuje menu „Zotero” ani przycisku „Synchronizuj z Zotero”. Istniejące pliki `biblioteka.sqlite3` otwierają się bez utraty danych. Zastępuje [ADR-0002](0002-konto-zotero.md), [ADR-0003](0003-synchronizacja.md), [ADR-0004](0004-nowsza-wersja-opisu.md), [ADR-0008](0008-eksport-offline.md), [ADR-0017](0017-autoryzacja-zotero.md), [ADR-0020](0020-konflikt-kolejnosci.md) oraz [ADR-0022](0022-zapis-historii-i-kolejki.md) (w zakresie kolejki eksportu do Zotero; transakcyjny zapis lokalny i historia 5 wersji pozostają). Powiązany plan: [F-001](../features/F-001-biblioteka-zotero/plan.md).
