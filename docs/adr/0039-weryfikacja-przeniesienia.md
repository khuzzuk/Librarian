# ADR-0039 — Weryfikacja przeniesionego PDF-u

Status — przyjęty 2026-12-06. Uzupełnia [ADR-0038](0038-przenoszenie-importu.md).

Na woluminie exFAT użytkownika plik po zmianie katalogu otrzymuje inny identyfikator systemowy. Sam rozmiar i czas modyfikacji nie rozstrzygają, czy cel zawiera zaakceptowaną treść. Dziennik nowych operacji przechowuje SHA-256 źródła odczytanego przy zatwierdzeniu. Program sprawdza cel przez otwarty uchwyt. Dla wcześniejszych operacji zachowuje sprawdzenie sygnatury systemowej lub porównuje zawartość ze zweryfikowanym, nadal dostępnym źródłem. Wpis historyczny bez wystarczających danych pozostaje oczekujący.

[Plan importu](../features/F-001-biblioteka-zotero/cases/UC-038-folder-importowy/plan.md)
