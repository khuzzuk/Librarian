# ADR-0040 — Wspólny moduł wyszukiwania wydań po ISBN

Status — przyjęty 2026-12-06 na podstawie decyzji właściciela o wydzieleniu wyszukiwania i zachowaniu działania obu ekranów.

## Kontekst

Propozycje rozdziałów i import PDF-ów z folderu korzystają z tych samych trzech katalogów. Zapytania HTTP i mapowanie odpowiedzi na pola Zotero były w module rozdziałów. Import z folderu zależał przez to od kodu innego przypadku użycia.

## Rozważane opcje

Pozostawienie adapterów w module rozdziałów zachowuje zależność importera od tego modułu. Wspólny moduł może obsługiwać pojedyncze źródło albo zarządzać całym wyszukiwaniem. Drugi wariant wymagałby obsługi obu strategii pobierania i raportowania postępu w jednym miejscu.

## Decyzja i uzasadnienie

Moduł `edition_lookup` udostępnia listę źródeł i funkcję `fetch(isbn, source)`. Funkcja odpytuje jeden katalog i zwraca opisy bibliograficzne, pustą listę lub błąd. Moduł odpowiada za żądania, parsowanie odpowiedzi oraz oznaczenie szkicu z powiązanego wydania K10plus. Reguły mapowania wynikają z [ADR-0027](0027-opisy-wydan-isbn.md) i [ADR-0032](0032-k10plus.md).

## Konsekwencje i powiązania

Zmiana formatu odpowiedzi katalogu wymaga poprawki w jednym miejscu. Ekran rozdziałów uruchamia zapytania równolegle i pokazuje częściowe wyniki. Importer pyta źródła kolejno do pierwszej listy bezpośrednich dopasowań. Każdy z tych modułów odpowiada za postęp i zatwierdzenie wyboru użytkownika. Próby odbiorowe opisują [plan F-001/UC-035](../features/F-001-biblioteka-zotero/cases/UC-035-rozdzialy-isbn/plan.md) i [plan F-001/UC-038](../features/F-001-biblioteka-zotero/cases/UC-038-folder-importowy/plan.md).
