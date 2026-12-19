# ADR-0062 — Zestaw widocznych pól w ustawieniach dla każdego typu dokumentu

Status — przyjęty na podstawie prośby właściciela.  
Data — 2026-12-18

## Kontekst

Karta publikacji w prawym panelu wyświetlała dotychczas stały zestaw wszystkich natywnych pól schematu Zotero dla bieżącego typu dokumentu oraz niepuste pola dodatkowe. Użytkownik chce na stałe dopasowywać zestaw widocznych pól osobno dla każdego typu dokumentu: przypinać nowo dodane pola z listy „Dodaj pole…” oraz ukrywać nieużywane pola domyślne.

## Rozważane opcje

1. Przechowywanie listy widocznych pól w bazie SQLite biblioteki — mieszałoby preferencje interfejsu z danymi bibliograficznymi synchronizowanymi z Zotero i utrudniałoby ręczny wgląd lub przenoszenie ustawień między bibliotekami.
2. Przechowywanie tylko różnic (`added` / `removed`) względem schematu Zotero — utrudniałoby bezpośredni odczyt i edycję pełnego zestawu widocznych pól w `settings.json`.
3. Przechowywanie w `settings.json` mapy `visible_fields: BTreeMap<String, BTreeSet<String>>` odwzorowującej każdy bibliograficzny `itemType` Zotero na jego zestaw przypiętych pól, inicjalizowanej domyślnie obecnym zestawem pól danego typu.

## Decyzja i uzasadnienie

Przyjmujemy opcję 3. Pole `visible_fields` w strukturze `Settings` ([ADR-0025](0025-ustawienia-ukladu.md)) przechowuje dla każdego typu bibliograficznego Zotero zestaw kluczy pól wyświetlanych przy każdym dokumencie tego typu (domyślnie wszystkie pola schematu danego typu poza polem tytułu oraz `dateAdded` i `dateModified`).

Przy odczycie `settings.json` brakujące typy otrzymują zestaw domyślny, a w zapisanych typach zachowywane są wyłącznie rozpoznane klucze pól (w tym pusty zbiór, jeśli użytkownik odpiął wszystkie pola danego typu). Niepuste pola bibliograficzne konkretnego rekordu pozostają widoczne na jego karcie z otwartą kłódką, dzięki czemu dane rekordu nigdy nie znikają bez wiedzy użytkownika, a pola dodane jednorazowo można przypiąć później jednym kliknięciem. Odpięte pola puste oraz odpięte znaczniki czasu (`dateAdded`, `dateModified`) znikają z karty i stają się dostępne do ponownego dodania z listy „Dodaj pole…”.

## Konsekwencje i powiązania

Preferencje widoczności pól przetrwają restart aplikacji i obowiązują niezależnie dla każdego typu dokumentu, bez wpływu na rekordy Zotero i ich historię ([ADR-0031](0031-pola-dodatkowe.md)). Powiązany plan: [UC-016 Edycja metadanych](../features/F-001-biblioteka-zotero/cases/UC-016-edycja-metadanych/plan.md).
