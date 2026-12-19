# ADR-0042 — Drzewo kolekcji w osobnym module widoku

Status — przyjęty 2026-12-06 na podstawie decyzji właściciela o wydzieleniu drzewa z głównego okna z zachowaniem nawigacji klawiaturą i przypisywania publikacji.

## Kontekst

Drzewo rysuje kolekcje rekurencyjnie. Strzałki korzystają z kolejności widocznych wierszy oraz stanu rozwinięcia gałęzi w egui. Wiersze drzewa są też celami przeciągania z tabeli publikacji.

## Rozważane opcje

Przeniesienie samych typów wierszy i obsługi klawiszy pozostawiłoby w oknie inicjalizację drzewa oraz kolejność przetwarzania wejścia. Wydzielenie całego lewego panelu objęłoby również menu Zotero, widoki specjalne i filtry tagów. Drzewo ma własne wejścia i może samodzielnie obsłużyć oba gesty.

## Decyzja i uzasadnienie

Moduł `collection_tree` dostaje listę kolekcji, identyfikatory gałęzi rozwijanych na starcie oraz bieżący zakres widoku. Rysuje drzewo w dotychczasowym obszarze przewijania i stosuje klawisze do wiersza z fokusem. Kliknięcie lub nawigacja klawiaturą może zmienić zakres. Po upuszczeniu moduł zwraca identyfikator kolekcji i identyfikatory przeciąganych publikacji.

## Konsekwencje i powiązania

Okno przekazuje upuszczenie do `changes::membership`. Po udanym zapisie zleca odświeżenie biblioteki i budzi synchronizację, a w razie błędu pokazuje komunikat. Tabela nadal odpowiada za wybór publikacji i podgląd przeciąganego wiersza. Stan rozwinięcia i fokus korzystają z tych samych identyfikatorów egui. Weryfikację opisują [plan F-001/UC-002](../features/F-001-biblioteka-zotero/cases/UC-002-przegladanie/plan.md) i [plan F-001/UC-010](../features/F-001-biblioteka-zotero/cases/UC-010-przypisanie/plan.md).
