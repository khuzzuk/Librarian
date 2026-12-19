# ADR-0043 — Prawa karta publikacji w osobnym module widoku

Status — przyjęty 2026-12-06 na podstawie decyzji właściciela o wydzieleniu prawej karty z `Browser::show`.

## Kontekst

Pusta i wypełniona karta mają zajmować ten sam obszar. Karta pokazuje aktywną publikację, a edytor potrzebuje także listy zaznaczonych wierszy do operacji grupowych. Obie informacje pochodzą ze wspólnego zaznaczenia opisanego w [ADR-0041](0041-odswiezanie-i-zaznaczenie.md).

## Rozważane opcje

Można wydzielić samą zawartość wypełnionej karty i pozostawić pusty widok oraz rozmiar panelu w oknie. Można też przenieść cały prawy panel do jednego modułu i przekazać mu istniejące widoki materiałów, rozdziałów i edytora.

## Decyzja i uzasadnienie

Moduł `publication_card` odpowiada za obie postacie panelu, jego szerokość, przewijanie i przyciski. Wyznacza publikację według aktywnego identyfikatora i przekazuje ją edytorowi wraz z całym zaznaczeniem. W ten sposób edytor nadal rozróżnia operacje dotyczące otwartej publikacji i operacje grupowe.

## Konsekwencje i powiązania

Okno otrzymuje informację o zapisie i kliknięciu ×. Obsługuje odświeżenie, synchronizację, zmianę zaznaczenia i akcje tagów wpływające na tabelę lub otwierające formularz. Panel korzysta z istniejących ustawień szerokości i identyfikatorów egui.

Weryfikację opisują [plan przeglądania](../features/F-001-biblioteka-zotero/cases/UC-002-przegladanie/plan.md), [plan filtrowania tagów](../features/F-001-biblioteka-zotero/cases/UC-027-filtrowanie-tagow/plan.md) i [plan usuwania publikacji](../features/F-001-biblioteka-zotero/cases/UC-019-usuniecie-lokalne/plan.md).
