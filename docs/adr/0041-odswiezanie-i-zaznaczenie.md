# ADR-0041 — Odświeżanie biblioteki i zaznaczenie w oknie

Status — przyjęty 2026-12-06 na podstawie decyzji właściciela o wydzieleniu odświeżania i aktualizacji zaznaczenia z `Browser::show`.

## Kontekst

W jednym przebiegu okna kończą się zadania importu, zmieniają się dane biblioteki i rysują się panele. Wynik importu PDF zawiera identyfikator publikacji i wybraną kolekcję. Do pokazania nowego rekordu potrzebne są aktualne dane biblioteki.

## Rozważane opcje

Pozostawienie przeładowania w funkcji rysującej wymaga śledzenia tam również wszystkich zależnych widoków. Przeniesienie wyboru publikacji do `Library` powiązałoby odczyt bazy z zaznaczeniem wierszy, otwartą kartą i przewijaniem tabeli. Osobne metody okna pozwalają zachować kolejność operacji i wykorzystać istniejący stan tabeli.

## Decyzja i uzasadnienie

`browser_refresh` zawiera metody okna odpowiedzialne za ponowny odczyt biblioteki i przejście do wyniku importu. Najpierw okno uwzględnia zakończenie importu Zotero, lokalną zmianę lub zmianę listy „Bez kolekcji”. Po przeładowaniu odświeża zależne widoki. Wyszukiwanie w PDF-ach traci wyniki przy zmianie katalogu materiałów, listy plików lub ich przypisań. Następnie okno obsługuje zapisany PDF i żądanie otwarcia „Do poprawienia” z menu Zotero.

`catalog::Selection` przechowuje aktywną publikację karty oraz identyfikatory zaznaczonych wierszy. Tabela aktualizuje je przy kliknięciu i obsłudze klawiatury. Otwarcie samej karty zachowuje wybór grupowy. Zmiana przynależności aktywnego opisu do kosza czyści cały wybór.

## Konsekwencje i powiązania

Po imporcie z folderu okno usuwa stare filtry i odsłania publikację na podstawie powiązań w ponownie wczytanej bibliotece. Zachowanie można sprawdzić w klatkach egui z tymczasową bazą SQLite. Próby opisują [plan F-001/UC-002](../features/F-001-biblioteka-zotero/cases/UC-002-przegladanie/plan.md) i [plan F-001/UC-038](../features/F-001-biblioteka-zotero/cases/UC-038-folder-importowy/plan.md).
