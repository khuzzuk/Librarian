# ADR-0044 — Dostępność katalogu w Windows

Status — przyjęty na podstawie zgłoszenia i decyzji właściciela o usunięciu barier wykrytych w przeglądzie UI.

## Kontekst

Windows UI Automation widział jedynie ramę okna. Katalog korzysta z egui i sam rysuje część elementów, w tym wiersze.

## Rozważane opcje

Można udostępnić osobny interfejs natywny lub wykorzystać integrację AccessKit dostarczaną przez eframe. Osobny interfejs wymagałby utrzymania drugiego modelu nawigacji.

## Decyzja i konsekwencje

Włączamy AccessKit w eframe i nadajemy własnym kontrolkom nazwy oraz stany odpowiadające prezentowanym danym. Technologia asystująca i mysz pracują na tym samym zaznaczeniu. Odbiór obejmuje drzewo UI Automation rzeczywistego okna. [Plan funkcji](../features/F-001-biblioteka-zotero/plan.md) · [Plan przeglądania](../features/F-001-biblioteka-zotero/cases/UC-002-przegladanie/plan.md)
