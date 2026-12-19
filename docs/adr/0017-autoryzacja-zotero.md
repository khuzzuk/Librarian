# ADR-0017 — Poświadczenia osobistej biblioteki Zotero

Status — zastąpiony przez [ADR-0063](0063-usuniecie-zotero.md)  
Data — 2026-12-03

## Kontekst i opcje

Rozważamy OAuth oraz osobny klucz API utworzony przez użytkownika. OAuth wymaga rejestracji klienta i obsługi powrotu z przeglądarki. Dedykowany klucz wymaga jednorazowego przekazania go aplikacji.

## Decyzja i podstawa rozstrzygnięcia

Przyjmujemy dedykowany klucz z odczytem i zapisem osobistej biblioteki, przechowywany w Menedżerze poświadczeń Windows. Klucz trafi do nagłówka żądania HTTPS. Odczyt sprawdzono przy imporcie rzeczywistej biblioteki. Właściciel wybrał symulator lokalnego konta do odbioru zapisu. [Dokumentacja Zotero](https://www.zotero.org/support/dev/web_api/v3/basics#authentication)

## Konsekwencje i powiązania

2026-12-04 — W szkicu rozpoczęto próbę dedykowanego klucza. Rozpoznanie konta i kontrola dostępu do biblioteki poprzedzają zapis klucza w Menedżerze poświadczeń. Procedura dla opcjonalnej próby na osobnym koncie pozostaje dostępna w [instrukcji](../konto-testowe-zotero.md).

Baza biblioteki i logi mają pozostać wolne od sekretów. [Etap 1](../plan-pierwszego-wydania.md) · [Import](../features/F-001-biblioteka-zotero/cases/UC-001-import/plan.md)
